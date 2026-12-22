//! 基地版 Sunshine 的「剪贴板 GUI 代理」v1b：心跳 + 文本/图片双向 + REF 大内容。
//!
//! 背景：foundation-sunshine 把剪贴板/文件传输的数据端放在用户会话里的
//! GUI 代理进程（官方叫 sunshine-gui.exe）；核心服务（SYSTEM）自己不碰
//! 用户会话的剪贴板。我们的实现按用户决策**内嵌进 easy-remote-client**：
//! client 开机自启、跑在用户会话里，天然满足代理的运行条件；client 没启动
//! = 剪贴板功能不可用（接受的语义）。
//!
//! 接口契约（全部走 Web UI HTTPS + basic auth，自签证书照 pairing 的惯例
//! `danger_accept_invalid_certs(true)`，见 foundation-sunshine src/clipboard_http.cpp）：
//! - `POST /api/v1/clipboard/capability`：空 body 即心跳，核心据此置 `gui_alive`
//!   （`clipboard_bridge.cpp:notify_gui_alive`），RTSP 协商时用它决定要不要
//!   向客户端广播剪贴板能力（`stream.cpp`）。
//! - `POST /api/v1/clipboard/item`：body = 完整 0x5508 剪贴板帧字节，核心
//!   `enqueue_outbound` 转发给串流中的客户端。
//! - `GET /api/v1/clipboard/events`：SSE 长连，收到客户端发来的帧
//!   （`event: clipboard`，`data: base64(帧)`，`id: <sid>`）。
//! - `POST /api/v1/clipboard/blob`：**v1b 新增**，KIND_REF 的带外 blob 上行。
//!   body = 原始字节，必须带 `X-Clipboard-Mime` 头（核心侧严格 MIME 校验，
//!   拒绝参数如 `; charset=`），响应 ≤16KB JSON `{"id":"..."}`；容量上限
//!   核心侧 50 MiB（`clipboard_blob_store.h:kMaxBlobBytes`）。
//! - `GET /api/v1/clipboard/blob/<id>`：**v1b 新增**，按 id 取回 blob 字节
//!   （Content-Type = 存入时的 mime）。id 字符集 `[A-Za-z0-9_-]{1,128}`。
//!
//! 帧格式与核心 `file_transfer_pull.cpp:make_pull_frame` 一致：
//! `[version=1][kind][token u32][size u32 LE][body]`，共 10 字节头。
//! kind：1=文本（UTF-8）2=PNG 3=REF（blob 引用）4=文件清单 5=文件拉取
//! （对齐 vplus MoonBridge.LI_CLIPBOARD_KIND_* / moonlight-v clipboardsync.cpp）。
//! REF 的 body 是紧凑 JSON `{"id","mime","size"}`，实际字节走上面的 blob
//! 端点（moonlight-v 的 `uploadAndSendRef` / `fetchBlob` 同一套契约）。
//!
//! v1b 范围：文本 + PNG 图片双向；单帧塞不下（>65490 字节）的内容自动切
//! REF（上传 blob → 发引用帧）；下行 REF 按 mime 拉取后套用文本/图片路径。
//! 文件传输（KIND_FILE_OFFER/PULL）仍不在代理范围，收到即忽略。
//!
//! 回环抑制：代理自己写剪贴板（应用下行内容）和自己发的上行内容都会触发
//! 下一次轮询，按 kind 分别记录「刚发过的」「刚应用过的」指纹，轮询时跳过，
//! 避免 A→B→A 无限弹跳。REF 另有整 payload 比对（对齐 moonlight-v 的
//! m_LastOutboundRef 语义：同一次复制在服务端可能回声）。

use std::sync::Mutex;
use std::time::Duration;

use once_cell::sync::Lazy;

// ---- 剪贴板 wire 常量（见模块注释，与 moonlight-common / foundation-sunshine 对齐）----
const WIRE_VERSION: u8 = 1;
const KIND_TEXT: u8 = 1;
const KIND_PNG: u8 = 2;
const KIND_REF: u8 = 3;
const WIRE_HEADER_LEN: usize = 10;

/// 帧负载上限：与核心 `clipboard_bridge::kMaxPayloadBytes`（65500）一致。
const MAX_FRAME_BODY: usize = 65500;

/// blob 容量上限：核心 `clipboard_blob_store::kMaxBlobBytes`（50 MiB）。
/// moonlight-v 客户端侧写 64MB，但核心 50MiB 就拒（413），以核心为准。
const MAX_BLOB_BYTES: usize = 50 * 1024 * 1024;

const CAPABILITY_PATH: &str = "/api/v1/clipboard/capability";
const ITEM_PATH: &str = "/api/v1/clipboard/item";
const EVENTS_PATH: &str = "/api/v1/clipboard/events";
const BLOB_UPLOAD_PATH: &str = "/api/v1/clipboard/blob";

/// MIME 常量（核心严格校验：单段 type/subtype，token 字符，无参数）。
const MIME_TEXT: &str = "text/plain";
const MIME_PNG: &str = "image/png";

/// 心跳间隔。核心的 gui_alive 窗口（kGuiAliveWindow）比这宽裕，
/// 10s 足够；SSE 订阅本身也隐式报活（handle_events 里 notify_gui_alive）。
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(10);

/// 剪贴板轮询间隔。Android 端用监听器 + 失焦补发，Windows 侧代理用轮询：
/// 不建消息窗口、不挂 AddClipboardFormatListener，代码量和出错面都小得多。
const POLL_INTERVAL: Duration = Duration::from_secs(2);

// ---- 回环指纹状态 ----

/// 按 kind 分开的回环指纹。u64 = FNV-1a(内容字节)；REF 用整 payload 比对
/// （moonlight-v 的 m_LastOutboundRef 语义：REF 帧体小而稳定）。
#[derive(Default)]
struct EchoState {
    last_sent_text: u64,
    last_applied_text: u64,
    last_sent_png: u64,
    last_applied_png: u64,
    last_sent_ref: Option<Vec<u8>>,
}

static ECHO_STATE: Lazy<Mutex<EchoState>> = Lazy::new(|| Mutex::new(EchoState::default()));

/// FNV-1a（64 位）字节指纹。
fn fingerprint(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// 非 0 随机 token（xorshift，种子取系统时钟纳秒）。token 只用于对端回环
/// 抑制，字节序与手机端解析不一致时最坏情况是回环抑制失效（无害）。
fn next_token(state: &mut u32) -> u32 {
    loop {
        *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let t = *state ^ (*state >> 16);
        if t != 0 {
            return t;
        }
    }
}

/// 组任意 kind 的一帧。size 按核心 make_pull_frame 的写法是小端；
/// token 同样取小端（见 next_token 注释）。
fn build_frame(kind: u8, token: u32, body: &[u8]) -> Option<Vec<u8>> {
    if body.is_empty() || body.len() > MAX_FRAME_BODY - WIRE_HEADER_LEN {
        return None;
    }
    let mut frame = Vec::with_capacity(WIRE_HEADER_LEN + body.len());
    frame.push(WIRE_VERSION);
    frame.push(kind);
    frame.extend_from_slice(&token.to_le_bytes());
    frame.extend_from_slice(&(body.len() as u32).to_le_bytes());
    frame.extend_from_slice(body);
    Some(frame)
}

/// 解析 SSE data 里的完整帧头，拷出 body（帧都小，拷贝换借用省心）。
/// 只收 1/2/3（文本/PNG/REF）；4/5 文件类不在代理范围。
struct InboundFrame {
    kind: u8,
    body: Vec<u8>,
}

fn parse_inbound_frame(frame: &[u8]) -> Option<InboundFrame> {
    if frame.len() < WIRE_HEADER_LEN || frame[0] != WIRE_VERSION {
        return None;
    }
    let kind = frame[1];
    if !matches!(kind, KIND_TEXT | KIND_PNG | KIND_REF) {
        return None;
    }
    let size = u32::from_le_bytes([frame[6], frame[7], frame[8], frame[9]]) as usize;
    let body = frame.get(WIRE_HEADER_LEN..WIRE_HEADER_LEN.saturating_add(size))?;
    if body.len() != size {
        return None;
    }
    Some(InboundFrame {
        kind,
        body: body.to_vec(),
    })
}

/// blob id 字符集校验（与核心路由正则 `[A-Za-z0-9_-]{1,128}` 一致）。
fn blob_id_ok(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

// ---------------------------------------------------------------------------
// Windows 剪贴板读写（winapi，同步阻塞，任何线程可用）
// ---------------------------------------------------------------------------

#[cfg(target_os = "windows")]
mod sys {
    use winapi::um::winbase::{GlobalAlloc, GlobalFree, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE};
    use winapi::um::winuser::{
        CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardOwner, GetClipboardSequenceNumber,
        GetWindowThreadProcessId, IsClipboardFormatAvailable, OpenClipboard, SetClipboardData, CF_DIB,
        CF_UNICODETEXT,
    };

    /// 读当前剪贴板的 CF_UNICODETEXT。打不开（别的进程占着）返回 None，
    /// 调用方下一轮再试。
    pub unsafe fn read_clipboard_text() -> Option<String> {
        unsafe {
        // NULL = 关联到当前任务；轮询场景没有窗口，传空即可。
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return None;
        }
        let mut result = None;
        if IsClipboardFormatAvailable(CF_UNICODETEXT) != 0 {
            let handle = GetClipboardData(CF_UNICODETEXT);
            if !handle.is_null() {
                let bytes = GlobalSize(handle as _);
                let ptr = GlobalLock(handle as _) as *const u16;
                if !ptr.is_null() && bytes >= 2 {
                    let units = bytes / 2;
                    let slice = std::slice::from_raw_parts(ptr, units);
                    let len = slice.iter().position(|&c| c == 0).unwrap_or(units);
                    result = Some(String::from_utf16_lossy(&slice[..len]));
                }
                if !ptr.is_null() {
                    GlobalUnlock(handle as _);
                }
            }
        }
        CloseClipboard();
        result
        }
    }

    /// 读当前剪贴板的 CF_DIB（图片）。返回 BITMAPINFOHEADER 起的完整 DIB
    /// 字节（含调色板与像素），交给 [`super::dib_to_png`] 转码。
    pub unsafe fn read_clipboard_dib() -> Option<Vec<u8>> {
        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 {
                return None;
            }
            let mut result = None;
            if IsClipboardFormatAvailable(CF_DIB) != 0 {
                let handle = GetClipboardData(CF_DIB);
                if !handle.is_null() {
                    let bytes = GlobalSize(handle as _);
                    let ptr = GlobalLock(handle as _) as *const u8;
                    if !ptr.is_null() && bytes > 0 {
                        result = Some(std::slice::from_raw_parts(ptr, bytes).to_vec());
                    }
                    if !ptr.is_null() {
                        GlobalUnlock(handle as _);
                    }
                }
            }
            CloseClipboard();
            result
        }
    }

    /// 系统剪贴板序号：每次真实剪贴板更新（任何人复制或写入）都会 +1。
    /// 用于区分「内容没变」和「用户重新复制了同样的内容」——后者序号也会变。
    pub unsafe fn clipboard_sequence() -> u32 {
        unsafe { GetClipboardSequenceNumber() }
    }

    /// 当前剪贴板所有者是否「归我们」。agent 自己写入剪贴板走
    /// OpenClipboard(null) + EmptyClipboard，owner 是 NULL；正常应用复制时
    /// owner 是对方窗口（pid != 本进程）。返回值三态：
    ///   Ours      —— owner 是本进程窗口（理论上不会出现，防御保留）
    ///   Anonymous —— owner 为 NULL（本进程写入的典型形态）
    ///   Foreign   —— 其他进程的真实窗口
    pub unsafe fn clipboard_owner_class() -> u8 {
        const OWNER_FOREIGN: u8 = 0;
        const OWNER_ANONYMOUS: u8 = 1;
        const OWNER_OURS: u8 = 2;
        unsafe {
            let owner = GetClipboardOwner();
            if owner.is_null() {
                return OWNER_ANONYMOUS;
            }
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(owner, &mut pid);
            if pid == winapi::um::processthreadsapi::GetCurrentProcessId() {
                OWNER_OURS
            } else {
                OWNER_FOREIGN
            }
        }
    }

    /// 把文本写进剪贴板（替换全部内容）。
    pub unsafe fn set_clipboard_text(text: &str) -> bool {        unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return false;
        }
        let ok = (|| {
            if EmptyClipboard() == 0 {
                return false;
            }
            // UTF-16 + 终结 NUL，按字节分配。
            let mut units: Vec<u16> = text.encode_utf16().collect();
            units.push(0);
            let bytes = units.len() * 2;
            let handle = GlobalAlloc(GMEM_MOVEABLE, bytes);
            if handle.is_null() {
                return false;
            }
            let ptr = GlobalLock(handle) as *mut u16;
            if ptr.is_null() {
                GlobalFree(handle);
                return false;
            }
            std::ptr::copy_nonoverlapping(units.as_ptr(), ptr, units.len());
            GlobalUnlock(handle);
            // SetClipboardData 成功后所有权移交系统，失败要自己释放。
            if SetClipboardData(CF_UNICODETEXT, handle as _).is_null() {
                GlobalFree(handle);
                return false;
            }
            true
        })();
        CloseClipboard();
        ok
        }
    }

    /// 把 32bpp DIB 写进剪贴板（替换全部内容）。字节布局见
    /// [`super::png_to_dib`]；EmptyClipboard 会清掉文本等其他格式——
    /// 与文本路径一致，也是 moonlight-v 下行图片的同样语义。
    pub unsafe fn set_clipboard_dib(dib: &[u8]) -> bool {
        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 {
                return false;
            }
            let ok = (|| {
                if EmptyClipboard() == 0 {
                    return false;
                }
                let handle = GlobalAlloc(GMEM_MOVEABLE, dib.len());
                if handle.is_null() {
                    return false;
                }
                let ptr = GlobalLock(handle) as *mut u8;
                if ptr.is_null() {
                    GlobalFree(handle);
                    return false;
                }
                std::ptr::copy_nonoverlapping(dib.as_ptr(), ptr, dib.len());
                GlobalUnlock(handle);
                if SetClipboardData(CF_DIB, handle as _).is_null() {
                    GlobalFree(handle);
                    return false;
                }
                true
            })();
            CloseClipboard();
            ok
        }
    }
}

/// DIB（CF_DIB，BITMAPINFOHEADER 起）→ PNG。做法：补一个 14 字节
/// BITMAPFILEHEADER 拼成完整 BMP，交给 image 的 BMP 解码器，再编 PNG。
/// 只支持常见无压缩/位域掩码格式（BI_RGB / BI_BITFIELDS，8/24/32bpp）；
/// RLE 等罕见压缩返回 None（调用方记日志跳过）。负高度（自顶向下）原样
/// 传给解码器，它认。
#[cfg(target_os = "windows")]
fn dib_to_png(dib: &[u8]) -> Option<Vec<u8>> {
    let le32 = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    if dib.len() < 40 {
        return None;
    }
    let bi_size = le32(&dib[0..4]) as usize;
    if bi_size < 40 || dib.len() < bi_size {
        return None;
    }
    let bit_count = u16::from_le_bytes([dib[14], dib[15]]);
    let compression = le32(&dib[16..20]);
    if !(compression == 0 || compression == 3) {
        return None;
    }
    if bit_count != 8 && bit_count != 24 && bit_count != 32 {
        return None;
    }
    let clr_used = le32(&dib[32..36]) as usize;
    let palette_entries = if bit_count <= 8 {
        if clr_used == 0 {
            1usize << bit_count
        } else {
            clr_used
        }
    } else {
        0
    };
    let pixel_offset = 14 + bi_size + palette_entries * 4;
    if dib.len() < pixel_offset {
        return None;
    }
    let file_size = pixel_offset + (dib.len() - bi_size);
    let mut bmp = Vec::with_capacity(file_size);
    bmp.extend_from_slice(b"BM");
    bmp.extend_from_slice(&(file_size as u32).to_le_bytes());
    bmp.extend_from_slice(&0u16.to_le_bytes()); // 保留
    bmp.extend_from_slice(&0u16.to_le_bytes()); // 保留
    bmp.extend_from_slice(&(pixel_offset as u32).to_le_bytes());
    bmp.extend_from_slice(dib);
    let img = image::load_from_memory(&bmp).ok()?;
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

/// PNG → 32bpp DIB（BITMAPINFOHEADER + 自底向上 BGRX 行）。解码失败或
/// 尺寸异常返回 None。alpha 丢弃（BI_RGB 的 alpha 语义各家不一，粘贴到
/// 求稳的场景本来也大多忽略透明度）。
#[cfg(target_os = "windows")]
fn png_to_dib(png: &[u8]) -> Option<Vec<u8>> {
    let img = image::load_from_memory(png).ok()?.to_rgba8();
    let (w, h) = (img.width() as usize, img.height() as usize);
    if w == 0 || h == 0 || w.checked_mul(4)?.checked_mul(h)? > usize::MAX / 2 {
        return None;
    }
    let rgba = img.into_raw();
    let mut dib = Vec::with_capacity(40 + rgba.len());
    dib.extend_from_slice(&40u32.to_le_bytes()); // biSize
    dib.extend_from_slice(&(w as u32).to_le_bytes()); // biWidth
    dib.extend_from_slice(&(h as u32).to_le_bytes()); // biHeight（正 = 自底向上）
    dib.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
    dib.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
    dib.extend_from_slice(&0u32.to_le_bytes()); // biCompression = BI_RGB
    dib.extend_from_slice(&((w * 4 * h) as u32).to_le_bytes()); // biSizeImage
    dib.extend_from_slice(&0u32.to_le_bytes()); // biXPelsPerMeter
    dib.extend_from_slice(&0u32.to_le_bytes()); // biYPelsPerMeter
    dib.extend_from_slice(&0u32.to_le_bytes()); // biClrUsed
    dib.extend_from_slice(&0u32.to_le_bytes()); // biClrImportant
    for y in (0..h).rev() {
        let row = &rgba[y * w * 4..(y + 1) * w * 4];
        for px in row.chunks_exact(4) {
            dib.push(px[2]);
            dib.push(px[1]);
            dib.push(px[0]);
            dib.push(0xFF);
        }
    }
    Some(dib)
}

// ---------------------------------------------------------------------------
// 代理任务
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct AgentConfig {
    base_url: String,
    /// 本机 Sunshine 的 local-auth.token 文件路径（`{exe同级}\sunshine\config\`）。
    ///
    /// 基地版 Sunshine 支持本机面板 token 认证：从 127.0.0.1 发起 +
    /// `X-Sunshine-Local-Token` 匹配即过 `has_local_panel_credential`
    /// （auth.cpp:472），先于 Basic 且不受登录限流影响。**不再用 data.json
    /// 的账密**（2026-12-18 改版后不再有默认账密）。Sunshine 会话身份变化时
    /// 会轮换 token，所以**每请求重读文件**。
    token_path: String,
}

/// 读当前 token；读不到（Sunshine 还没首启 / 轮换瞬间）返回空，调用方跳过本次。
fn read_token(cfg: &AgentConfig) -> String {
    std::fs::read_to_string(&cfg.token_path)
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// 组装 reqwest 客户端：自签证书直接放行（与 pairing 一致），token 头
/// 每次请求现读（Sunshine 的 confighttp authenticate 按 local panel token 校验）。
fn build_client() -> anyhow::Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .build()?)
}

/// 诊断日志：托盘启动没有 stderr，写 `<exe同级>\data\clipboard-agent.log`。
/// 限制大小：超过 64KB 就截断重写，避免无限增长。
fn log(msg: &str) {
    let Some(path) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("data").join("clipboard-agent.log")))
    else {
        return;
    };
    let truncate = std::fs::metadata(&path).map(|m| m.len() > 64 * 1024).unwrap_or(false);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let open = if truncate {
        std::fs::File::create(&path)
    } else {
        std::fs::OpenOptions::new().create(true).append(true).open(&path)
    };
    if let Ok(mut f) = open {
        use std::io::Write;
        let _ = writeln!(f, "[{stamp}] {msg}");
    }
}

/// 从 sunshine.conf 读 GameStream 基口（`port = 48989`，第一真源：用户手改
/// 立即生效）。解析不了（文件缺失 / 无 port 键 / 值非法）回落默认 48989——
/// 与安装器 WriteSunshineConfig、svc discovery 的兜底同口径。
fn read_conf_base_port(conf: &std::path::Path) -> u16 {
    const DEFAULT_SUNSHINE_PORT: u16 = 48989;
    let Ok(text) = std::fs::read_to_string(conf) else {
        return DEFAULT_SUNSHINE_PORT;
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            if key.trim() == "port" {
                if let Ok(port) = value.trim().parse::<u16>() {
                    return port;
                }
            }
        }
    }
    DEFAULT_SUNSHINE_PORT
}

/// 入口：lib.rs setup 里无条件调用（Windows only）。内部自判前置条件，
/// 不满足就静默退出——client 也装在纯控制端机器上，那里没有 Sunshine。
pub fn spawn() {
    let Some(exe_dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
    else {
        return;
    };
    let sun_dir = exe_dir.join("sunshine");
    // 本机没装 Sunshine → 不启（纯控制端机器）。
    if !sun_dir.join("sunshine.exe").is_file() {
        log("not started: no sunshine\\sunshine.exe (Sunshine not installed)");
        return;
    }
    // Web API 基址 = sunshine.conf 的 port + 1（GameStream 基口 → Web UI），
    // 恒 https（Sunshine 的 confighttp 自签证书，客户端已放行）。产品只剩
    // 基地版，剪贴板端点必然存在，不再有版本分支。
    let base_port = read_conf_base_port(&sun_dir.join("config").join("sunshine.conf"));
    let agent = AgentConfig {
        base_url: format!("https://127.0.0.1:{}", base_port + 1),
        token_path: sun_dir
            .join("config")
            .join("local-auth.token")
            .display()
            .to_string(),
    };
    log(&format!("agent starting (v1b), base = {}", agent.base_url));

    // 心跳 + SSE 收下行：tokio 侧。
    tauri::async_runtime::spawn(run_async(agent.clone()));
    // 剪贴板轮询 + 上行：独立线程（阻塞 API，不占异步运行时）。
    std::thread::Builder::new()
        .name("clipboard-agent-poll".into())
        .spawn(move || run_poll(agent))
        .ok();
}

/// 心跳循环。失败不打断（Sunshine 可能还没起/在升级），下轮再试。
async fn heartbeat_loop(agent: AgentConfig) {
    let client = match build_client() {
        Ok(c) => c,
        Err(e) => {
            log(&format!("http client build failed: {e}"));
            return;
        }
    };
    loop {
        let token = read_token(&agent);
        if token.is_empty() {
            // Sunshine 首启前 token 文件不存在；下轮再试。
            tokio::time::sleep(HEARTBEAT_INTERVAL).await;
            continue;
        }
        match client
            .post(format!("{}{}", agent.base_url, CAPABILITY_PATH))
            .header("X-Sunshine-Local-Token", &token)
            .send()
            .await
        {
            Ok(resp) if !resp.status().is_success() => {
                log(&format!("capability {}", resp.status()));
            }
            Ok(_) => {}
            Err(e) => log(&format!("capability failed: {e}")),
        }
        tokio::time::sleep(HEARTBEAT_INTERVAL).await;
    }
}

/// SSE 订阅：收串流客户端发来的剪贴板帧并应用。断线后由外层循环重连。
async fn sse_loop(agent: AgentConfig) {
    let client = match build_client() {
        Ok(c) => c,
        Err(e) => {
            log(&format!("http client build failed (sse): {e}"));
            return;
        }
    };
    loop {
        let token = read_token(&agent);
        if token.is_empty() {
            tokio::time::sleep(HEARTBEAT_INTERVAL).await;
            continue;
        }
        let resp = client
            .get(format!("{}{}", agent.base_url, EVENTS_PATH))
            .header("X-Sunshine-Local-Token", &token)
            .send()
            .await;
        let mut resp = match resp {
            Ok(r) if r.status().is_success() => {
                log("events connected (SSE up)");
                r
            }
            Ok(r) => {
                log(&format!("events {}", r.status()));
                tokio::time::sleep(HEARTBEAT_INTERVAL).await;
                continue;
            }
            Err(e) => {
                log(&format!("events connect failed: {e}"));
                tokio::time::sleep(HEARTBEAT_INTERVAL).await;
                continue;
            }
        };

        // 手工解析 SSE：按空行分帧，取 data: 行。keepalive（": ..." 注释）
        // 自然被跳过。
        let mut buf: Vec<u8> = Vec::new();
        loop {
            match resp.chunk().await {
                Ok(Some(chunk)) => {
                    buf.extend_from_slice(&chunk);
                    while let Some(pos) = find_double_newline(&buf) {
                        let block: Vec<u8> = buf.drain(..pos + 2).collect();
                        if let Some(frame) = sse_frame_payload(&block) {
                            handle_inbound_frame(&agent, &frame).await;
                        }
                    }
                    // 防御：异常流把内存撑爆。
                    if buf.len() > 8 * 1024 * 1024 {
                        buf.clear();
                    }
                }
                Ok(None) => break, // 服务端关流
                Err(_) => break,   // 网络断开，外层重连
            }
        }
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

fn find_double_newline(buf: &[u8]) -> Option<usize> {
    buf.windows(2).position(|w| w == b"\n\n")
}

/// 从一个 SSE 块里取 `data:` 行的 base64 内容。
fn sse_frame_payload(block: &[u8]) -> Option<Vec<u8>> {
    use base64::Engine;
    let text = String::from_utf8_lossy(block);
    for line in text.lines() {
        if let Some(data) = line.strip_prefix("data: ") {
            return base64::engine::general_purpose::STANDARD.decode(data.trim()).ok();
        }
    }
    None
}

/// 下行分发：按 kind 走各自路径。
async fn handle_inbound_frame(agent: &AgentConfig, frame: &[u8]) {
    let Some(parsed) = parse_inbound_frame(frame) else {
        return;
    };
    log(&format!(
        "inbound frame kind={} size={}",
        parsed.kind,
        frame.len()
    ));
    match parsed.kind {
        KIND_TEXT => apply_text(parsed.body).await,
        KIND_PNG => apply_png(parsed.body).await,
        KIND_REF => apply_ref(agent, parsed.body).await,
        _ => {}
    }
}

/// 应用下行文本（回环指纹检查 + 写剪贴板）。
async fn apply_text(body: Vec<u8>) {
    let text = String::from_utf8_lossy(&body).into_owned();
    let fp = fingerprint(text.as_bytes());
    {
        let mut state = ECHO_STATE.lock().unwrap_or_else(|e| e.into_inner());
        // 刚发过的（轮询上行触发的系统剪贴板回声）不再应用。
        if state.last_applied_text == fp {
            return;
        }
        state.last_applied_text = fp;
    }
    let applied = tauri::async_runtime::spawn_blocking(move || unsafe {
        sys::set_clipboard_text(&text)
    })
    .await;
    if !matches!(applied, Ok(true)) {
        log("apply inbound text to clipboard failed");
    }
}

/// 应用下行 PNG：解码 → CF_DIB 写剪贴板。
async fn apply_png(png: Vec<u8>) {
    let fp = fingerprint(&png);
    {
        let mut state = ECHO_STATE.lock().unwrap_or_else(|e| e.into_inner());
        if state.last_applied_png == fp {
            return;
        }
        state.last_applied_png = fp;
    }
    let applied = tauri::async_runtime::spawn_blocking(move || unsafe {
        png_to_dib(&png).map_or(false, |dib| sys::set_clipboard_dib(&dib))
    })
    .await;
    if !matches!(applied, Ok(true)) {
        log("apply inbound png to clipboard failed (decode or SetClipboardData)");
    }
}

/// 应用下行 REF：帧体是 `{"id","mime","size"}`，按 mime 拉取 blob 后
/// 套用文本/图片路径。mime 白名单与 moonlight-v 一致；size 只做上限校验
/// （实际字节数以响应为准）。
async fn apply_ref(agent: &AgentConfig, body: Vec<u8>) {
    // 整 payload 比对：服务端可能把我们自己发的 REF 回声回来
    // （对齐 moonlight-v 的 m_LastOutboundRef）。
    {
        let state = ECHO_STATE.lock().unwrap_or_else(|e| e.into_inner());
        if state.last_sent_ref.as_deref() == Some(body.as_slice()) {
            return;
        }
    }
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&body) else {
        log("inbound REF: bad JSON, dropped");
        return;
    };
    let (Some(id), Some(mime)) = (
        value.get("id").and_then(|v| v.as_str()),
        value.get("mime").and_then(|v| v.as_str()),
    ) else {
        log("inbound REF: missing id/mime, dropped");
        return;
    };
    let size = value.get("size").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    if !blob_id_ok(id) {
        log("inbound REF: invalid blob id, dropped");
        return;
    }
    if size > MAX_BLOB_BYTES {
        log(&format!("inbound REF: size {size} over cap, dropped"));
        return;
    }
    let is_png = mime == MIME_PNG;
    let is_text = mime.starts_with("text/");
    if !is_png && !is_text {
        log(&format!("inbound REF: unsupported mime '{mime}', dropped"));
        return;
    }

    let token = read_token(agent);
    if token.is_empty() {
        log("blob get skipped: token file not readable yet");
        return;
    }
    let client = match build_client() {
        Ok(c) => c,
        Err(_) => return,
    };
    let url = format!("{}/api/v1/clipboard/blob/{id}", agent.base_url);
    let resp = client
        .get(&url)
        .header("X-Sunshine-Local-Token", &token)
        .send()
        .await;
    let resp = match resp {
        Ok(r) if r.status().is_success() => r,
        Ok(r) => {
            log(&format!("blob get {id} {}", r.status()));
            return;
        }
        Err(e) => {
            log(&format!("blob get failed: {e}"));
            return;
        }
    };
    let bytes = match resp.bytes().await {
        Ok(b) if b.len() <= MAX_BLOB_BYTES => b.to_vec(),
        Ok(b) => {
            log(&format!("blob get: {} bytes over cap", b.len()));
            return;
        }
        Err(e) => {
            log(&format!("blob get body failed: {e}"));
            return;
        }
    };
    log(&format!(
        "inbound REF fetched {id} ({} bytes, {mime})",
        bytes.len()
    ));
    if is_png {
        apply_png(bytes).await;
    } else {
        apply_text(bytes).await;
    }
}

// ---------------------------------------------------------------------------
// 上行
// ---------------------------------------------------------------------------

/// 上行内容：文本优先，无文本才取图片（与 v1a 相同的「一次变更发一种」，
/// 不做 moonlight-v 的同 token burst 拼帧——那种场景本代理极少见）。
enum OutboundContent {
    Text(String),
    Png(Vec<u8>),
}

impl OutboundContent {
    fn kind(&self) -> u8 {
        match self {
            Self::Text(_) => KIND_TEXT,
            Self::Png(_) => KIND_PNG,
        }
    }

    fn mime(&self) -> &'static str {
        match self {
            Self::Text(_) => MIME_TEXT,
            Self::Png(_) => MIME_PNG,
        }
    }

    fn body(&self) -> &[u8] {
        match self {
            Self::Text(t) => t.as_bytes(),
            Self::Png(p) => p,
        }
    }

    fn label(&self) -> &'static str {
        match self {
            Self::Text(_) => "text",
            Self::Png(_) => "png",
        }
    }
}

/// POST /item：帧的统一出口。成功返回 true。
async fn post_item(agent: &AgentConfig, frame: Vec<u8>) -> bool {
    let token = read_token(agent);
    if token.is_empty() {
        log("item skipped: token file not readable yet");
        return false;
    }
    let client = match build_client() {
        Ok(c) => c,
        Err(_) => return false,
    };
    match client
        .post(format!("{}{}", agent.base_url, ITEM_PATH))
        .header("X-Sunshine-Local-Token", &token)
        .header("Content-Type", "application/octet-stream")
        .body(frame)
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => true,
        Ok(resp) => {
            log(&format!("item {}", resp.status()));
            false
        }
        Err(e) => {
            log(&format!("item failed: {e}"));
            false
        }
    }
}

/// 上传 blob（KIND_REF 的带外通道），返回 blob id。
/// 契约：POST /api/v1/clipboard/blob，body = 原始字节，必须带
/// `X-Clipboard-Mime`；响应 JSON `{"id":"..."}`（≤16KB）。
async fn upload_blob(agent: &AgentConfig, bytes: Vec<u8>, mime: &str) -> Option<String> {
    let token = read_token(agent);
    if token.is_empty() {
        log("blob upload skipped: token file not readable yet");
        return None;
    }
    let client = match build_client() {
        Ok(c) => c,
        Err(_) => return None,
    };
    let resp = client
        .post(format!("{}{}", agent.base_url, BLOB_UPLOAD_PATH))
        .header("X-Sunshine-Local-Token", &token)
        .header("X-Clipboard-Mime", mime)
        .header("Content-Type", "application/octet-stream")
        .body(bytes)
        .send()
        .await;
    let resp = match resp {
        Ok(r) if r.status().is_success() => r,
        Ok(r) => {
            log(&format!("blob upload {}", r.status()));
            return None;
        }
        Err(e) => {
            log(&format!("blob upload failed: {e}"));
            return None;
        }
    };
    let body = match resp.bytes().await {
        Ok(b) if b.len() <= 16 * 1024 => b.to_vec(),
        Ok(_) => {
            log("blob upload: response over 16KB cap");
            return None;
        }
        Err(e) => {
            log(&format!("blob upload body failed: {e}"));
            return None;
        }
    };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&body) else {
        log("blob upload: response is not JSON");
        return None;
    };
    match value.get("id").and_then(|v| v.as_str()) {
        Some(id) if blob_id_ok(id) => Some(id.to_string()),
        _ => {
            log("blob upload: missing/invalid id in response");
            None
        }
    }
}

/// 上行发送：塞得下单帧就直发；塞不下自动切 REF（上传 blob → 发引用帧）。
/// 成功后记「刚发过」指纹供回环抑制。
async fn send_outbound(agent: AgentConfig, content: OutboundContent, fp: u64, token: u32) {
    let body = content.body();
    let kind = content.kind();
    let mut ref_payload: Option<Vec<u8>> = None;
    let frame = if body.len() <= MAX_FRAME_BODY - WIRE_HEADER_LEN {
        build_frame(kind, token, body)
    }
    else {
        // 超过单帧上限 → 上传 blob、组 REF 帧。
        let Some(id) = upload_blob(&agent, body.to_vec(), content.mime()).await else {
            return;
        };
        let Some(payload) = serde_json::to_vec(&serde_json::json!({
            "id": id,
            "mime": content.mime(),
            "size": body.len(),
        }))
        .ok()
        else {
            return;
        };
        ref_payload = Some(payload.clone());
        build_frame(KIND_REF, token, &payload)
    };
    let Some(frame) = frame else {
        return;
    };
    let label = content.label();
    if post_item(&agent, frame).await {
        log(&format!(
            "outbound {label} sent ({} bytes{} fp={fp})",
            body.len(),
            if ref_payload.is_some() { ", as REF" } else { "" },
        ));
        let mut state = ECHO_STATE.lock().unwrap_or_else(|e| e.into_inner());
        match kind {
            KIND_TEXT => state.last_sent_text = fp,
            KIND_PNG => state.last_sent_png = fp,
            _ => {}
        }
        if let Some(payload) = ref_payload {
            state.last_sent_ref = Some(payload);
        }
    }
}

/// 剪贴板轮询线程：序号变化检测 + 所有者归类判回声 → 上行。HTTP 发送丢给
/// 异步运行时，本线程永远只做阻塞的系统调用。
///
/// 回声判定（取代旧的「指纹相同即跳过」——那会把用户重复复制同一段文本
/// 也吞掉）：只有剪贴板序号变化（有真实更新）且内容指纹等于 last_applied
/// 且所有者不是别的进程真窗口时，才认定是我们写进去的回声。用户在任何
/// 应用里复制（哪怕内容和上次一模一样）序号会变、owner 是对方窗口，照发。
///
/// 内容选择：有文本发文本；无文本（纯图片复制，如截图/浏览器图片）才取
/// PNG。文本和图片同时存在时只发文本——moonlight-v 会做同 token burst
/// 拼帧，本代理 v1b 还没做，注释留作后续。
fn run_poll(agent: AgentConfig) {
    // token 序列种子。
    let mut token_state = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u32 ^ (d.as_secs() as u32))
        .unwrap_or(0x9E3779B9);
    // 上一次观察到的剪贴板序号；初值取当前值，避免把既有内容当新复制。
    let mut last_seq = unsafe { sys::clipboard_sequence() };
    loop {
        std::thread::sleep(POLL_INTERVAL);
        let seq = unsafe { sys::clipboard_sequence() };
        if seq == last_seq {
            continue; // 剪贴板没有任何更新（含内容相同的重复轮询）
        }
        last_seq = seq;

        let content = if let Some(t) = unsafe { sys::read_clipboard_text() } {
            if t.is_empty() {
                continue;
            }
            OutboundContent::Text(t)
        }
        else {
            // 无文本：尝试图片。CF_DIB 读不到（没有图片或剪贴板被占）→ 无事发生。
            // 注意：scrutinee 以块表达式结尾时必须加括号，
            // 否则 rustc 解析器报 "right curly brace before else" 歧义错误。
            let Some(dib) = (unsafe { sys::read_clipboard_dib() }) else {
                continue;
            };
            let Some(png) = dib_to_png(&dib) else {
                log("poll: DIB to PNG conversion failed (unsupported format?), skipped");
                continue;
            };
            if png.is_empty() {
                continue;
            }
            OutboundContent::Png(png)
        };

        let fp = fingerprint(content.body());
        let owner_class = unsafe { sys::clipboard_owner_class() };
        const OWNER_FOREIGN: u8 = 0;
        let skip = {
            let state = ECHO_STATE.lock().unwrap_or_else(|e| e.into_inner());
            let applied = match content.kind() {
                KIND_TEXT => state.last_applied_text,
                _ => state.last_applied_png,
            };
            owner_class != OWNER_FOREIGN && fp == applied
        };
        if skip {
            log("poll skipped echo (owner anonymous, fp == last applied)");
            continue;
        }
        let token = next_token(&mut token_state);
        let agent = agent.clone();
        tauri::async_runtime::spawn(async move {
            send_outbound(agent, content, fp, token).await;
        });
    }
}

/// 异步侧总入口：心跳 + SSE 两个循环并行。AgentConfig 小，直接 clone。
async fn run_async(agent: AgentConfig) {
    let hb = {
        let agent = agent.clone();
        tokio::spawn(heartbeat_loop(agent))
    };
    let sse = tokio::spawn(sse_loop(agent));
    let _ = tokio::join!(hb, sse);
}
