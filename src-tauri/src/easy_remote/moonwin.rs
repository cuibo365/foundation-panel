//! Moonlight 串流窗口的本机操作：激活到前台 / 关掉进程 / 查是否还活着。
//!
//! 串流窗口属于另一个进程（`Moonlight.exe`），Tauri 自己的窗口 API 管不到它，
//! 只能按 pid 回到 Win32。设备详情页在串流中把按钮换成「显示桌面 / 关闭桌面」，
//! 两者都落在这里。
//!
//! pid 由 `launch_moonlight` 返回：进了串流才会把 pid 交给前端，进程已经退出
//! 的失败路径一律不给 pid，避免前端拿着一个可能被系统复用的 id 去操作。

/// 非 Windows 平台的统一答复（Windows 构建下用不到，避免 dead_code 告警）。
#[cfg(not(windows))]
const NOT_SUPPORTED: &str = "只有 Windows 支持串流窗口的显示与关闭";

/// 把 `pid` 的主窗口从最小化/被遮挡状态恢复到前台。
pub(crate) fn focus(pid: u32) -> Result<(), String> {
    #[cfg(windows)]
    {
        imp::focus(pid)
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
        Err(NOT_SUPPORTED.to_string())
    }
}

/// 关掉 `pid`：先请它自己关窗口（Moonlight 会正常收尾），等不到退出再强杀。
pub(crate) async fn close(pid: u32) -> Result<(), String> {
    #[cfg(windows)]
    {
        imp::close(pid).await
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
        Err(NOT_SUPPORTED.to_string())
    }
}

/// 进程是否还活着。已退出、或 pid 不存在，都返回 false。
pub(crate) fn alive(pid: u32) -> bool {
    #[cfg(windows)]
    {
        imp::alive(pid)
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
        false
    }
}

#[cfg(windows)]
mod imp {
    // windows 0.62 把 BOOL 放进了 windows::core（Foundation 里已经没有了）。
    use windows::core::BOOL;
    use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, WPARAM};
    use windows::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
        TerminateProcess,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, EnumWindows, GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic,
        IsWindowVisible, PostMessageW, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
        WM_CLOSE,
    };

    /// 一次 EnumWindows 的收集状态。
    ///
    /// 候选分三档，按「越像串流主窗口越优先」：
    /// 标题里带 Moonlight 的（SDL 建窗时用的就是应用名）→ 任意有标题的 →
    /// 任意可见窗口（全屏无边框窗口可能没有标题，兜底用）。
    struct Finder {
        pid: u32,
        named: Option<HWND>,
        titled: Option<HWND>,
        first: Option<HWND>,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        // SAFETY: lparam 是 main_window() 里传进来的 &mut Finder，
        // 指向栈上变量，EnumWindows 同步返回前一直有效。
        let finder = unsafe { &mut *(lparam.0 as *mut Finder) };

        let mut pid = 0u32;
        // SAFETY: hwnd 由系统在回调里给出；进程 id 是出参。
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        if pid != finder.pid {
            return BOOL(1);
        }
        // SAFETY: hwnd 有效，下面几个查询都是只读。
        if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
            return BOOL(1);
        }

        // SAFETY: 同上。
        let title_len = unsafe { GetWindowTextLengthW(hwnd) };
        if title_len > 0 {
            let mut buf = vec![0u16; title_len as usize + 1];
            // SAFETY: 缓冲区长度按 GetWindowTextLengthW 的返回值分配，够放下标题。
            let copied = unsafe {
                windows::Win32::UI::WindowsAndMessaging::GetWindowTextW(hwnd, &mut buf)
            };
            let title = String::from_utf16_lossy(&buf[..copied.max(0) as usize]);
            if title.to_ascii_lowercase().contains("moonlight") {
                finder.named.get_or_insert(hwnd);
                return BOOL(1);
            }
            finder.titled.get_or_insert(hwnd);
        }
        else {
            finder.first.get_or_insert(hwnd);
        }
        BOOL(1)
    }

    /// 找 pid 的主窗口。找不到（进程已退出 / 还没有窗口）返回 None。
    fn main_window(pid: u32) -> Option<HWND> {
        let mut finder = Finder {
            pid,
            named: None,
            titled: None,
            first: None,
        };
        // SAFETY: 回调只在本次调用期间被系统调用，lparam 指向栈上的 finder。
        // 返回值忽略：即使中途出错，已经收集到的候选仍然可用。
        let _ = unsafe {
            EnumWindows(Some(enum_proc), LPARAM(&mut finder as *mut Finder as isize))
        };
        finder.named.or(finder.titled).or(finder.first)
    }

    pub(super) fn focus(pid: u32) -> Result<(), String> {
        let hwnd = main_window(pid).ok_or_else(|| "没找到串流窗口（可能已经关闭）".to_string())?;
        // SAFETY: hwnd 来自 EnumWindows，是本机顶层窗口。
        // 最小化的窗口必须先 RESTORE，否则 ShowWindow(SW_SHOW) 不会展开它。
        // SetForegroundWindow 在调用方是前台进程时才会成功——用户是点我们的
        // 按钮触发的，本进程就是前台，所以这里不需要 AttachThreadInput。
        unsafe {
            let show = if IsIconic(hwnd).as_bool() { SW_RESTORE } else { SW_SHOW };
            let _ = ShowWindow(hwnd, show);
            let _ = BringWindowToTop(hwnd);
            let _ = SetForegroundWindow(hwnd);
        }
        Ok(())
    }

    /// 请窗口自己关（WM_CLOSE → Moonlight 走正常退出流程）。
    fn request_close(pid: u32) -> bool {
        match main_window(pid) {
            // SAFETY: hwnd 是本机顶层窗口；WM_CLOSE 只是投递消息，不阻塞。
            Some(hwnd) => unsafe {
                PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok()
            },
            None => false,
        }
    }

    fn kill(pid: u32) -> Result<(), String> {
        // SAFETY: OpenProcess 失败会返回 Err（进程已退出 / 权限不足）；
        // 拿到句柄后必须 CloseHandle。
        unsafe {
            let handle = OpenProcess(PROCESS_TERMINATE, false, pid)
                .map_err(|e| format!("打开 Moonlight 进程失败：{e}"))?;
            let result = TerminateProcess(handle, 1)
                .map_err(|e| format!("结束 Moonlight 进程失败：{e}"));
            let _ = CloseHandle(handle);
            result
        }
    }

    pub(super) async fn close(pid: u32) -> Result<(), String> {
        if !alive(pid) {
            // 已经退出了：当作关闭成功，前端只需把按钮状态收回去。
            return Ok(());
        }

        // 有窗口就请它自己关，给它 2 秒正常退出（保存配置、清解码器）。
        // 找不到窗口（还在建窗 / 只有消息循环）就没得商量，直接强杀。
        if request_close(pid) {
            for _ in 0..20 {
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                if !alive(pid) {
                    return Ok(());
                }
            }
        }
        kill(pid)?;

        // 强杀后给系统一点时间回收句柄，避免前端紧接着轮询仍看到「活着」。
        for _ in 0..10 {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            if !alive(pid) {
                break;
            }
        }
        Ok(())
    }

    pub(super) fn alive(pid: u32) -> bool {
        // STILL_ACTIVE：GetExitCodeProcess 在进程还没退出时填的值。
        const STILL_ACTIVE: u32 = 259;
        // SAFETY: 句柄用 CloseHandle 释放；只读查询，不影响目标进程。
        unsafe {
            let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
                return false;
            };
            let mut code = 0u32;
            let ok = GetExitCodeProcess(handle, &mut code).is_ok();
            let _ = CloseHandle(handle);
            ok && code == STILL_ACTIVE
        }
    }
}
