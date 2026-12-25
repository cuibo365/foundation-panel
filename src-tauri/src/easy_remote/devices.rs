//! 设备名册：把「见过的设备」落盘，冷启动时先铺一份离线列表。
//!
//! 前端名册（`remote_client.ts` 的 `directRoster`）只在进程内有效，关掉客户端
//! 就没了 —— 但设备本身没消失，只是暂时不在线。这里把名册落到
//! `<exe 同级>\data\devices.json`，语义与 Android 端 `DeviceRegistry` 对齐：
//!
//!  - 主键是**虚拟 IP**：登录时固定、跨重启不变；`peer_id` 每次加入都重算，不能当键；
//!  - 只记**数据面可通**的设备（p2p 直连，或允许中继的 relay 路由）——否则一个
//!    永远打不出画面的节点会被记成「见过」，冷启动后挂一排假的离线设备；
//!  - 记录**永不自动过期**，只有「删除设备」才移除：关机一个月的机器还是用户的设备；
//!  - 链路细节（延迟、路由形态、协议）**刻意不存**，那些只有本机路由表才知道，
//!    冷启动后等首轮轮询补齐。
//!
//! 落盘目录与 `data.json` 相同（安装脚本的升级路径保留整个 `data\`，见
//! `build/easy-remote-foundation.iss` 的 `UninstallSilent` 分支）。

use std::path::PathBuf;
use std::sync::Mutex;

/// 名册里的一台设备。字段与 Android 的 `CachedDevice` 一一对应（那边是短键
/// h/ip/v/t 塞进 SharedPreferences，这里是独立 JSON 文件，用可读的全名）。
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CachedDevice {
    pub hostname: String,
    pub virtual_ip: String,
    /// 对端 EasyTier 版本串，冷启动时用它还原设备平台（PC / 移动设备）。
    #[serde(default)]
    pub version: String,
    /// 最近一次看到它在线的时刻（ms since epoch）。纯记录，不参与任何判断，
    /// 也不用于排序 —— 列表顺序由前端按名字决定。
    #[serde(default)]
    pub last_seen_at: u64,
}

/// 名册的进程内副本 + 写锁。
///
/// 每 5 秒一次的路由表轮询都会进来比对，但**只有内容变化才落盘**，不会每轮
/// 都写磁盘；`last_seen_at` 单独按 [`REFRESH_SECS`] 节流刷新。
struct State {
    /// `None` = 还没读过盘（懒加载，避免启动时白读一次）。
    devices: Option<Vec<CachedDevice>>,
    /// 上次成功写盘的时刻，用于节流刷新 `last_seen_at`。
    written_at: Option<std::time::Instant>,
}

static ROSTER: Mutex<State> = Mutex::new(State {
    devices: None,
    written_at: None,
});

/// `last_seen_at` 的最长陈旧时间：成员没变化时，最多每 10 分钟刷一次盘。
const REFRESH_SECS: u64 = 600;

/// `data\devices.json` 的路径。拿不到 exe 路径时返回 `None`（读 → 空名册，
/// 写 → 静默跳过，不能因为写不了名册影响设备列表本身）。
fn path() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(|dir| dir.join("data").join("devices.json"))
}

fn read() -> Vec<CachedDevice> {
    let Some(path) = path() else {
        return Vec::new();
    };
    match std::fs::read_to_string(&path) {
        // 坏文件 / 半截 JSON 一律当空名册：名册是缓存，丢了只是列表空一轮，
        // 绝不能让它把界面拖崩。
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

fn write(devices: &[CachedDevice]) -> std::io::Result<()> {
    let Some(path) = path() else {
        return Ok(());
    };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_string_pretty(devices).map_err(std::io::Error::other)?;
    // 先写临时文件再改名：中途失败也不会留下半截 JSON（那会被 read 当成空名册，
    // 等于一次性丢掉整份列表）。
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, &path)
}

/// 内容指纹（不含 `last_seen_at`）：只有设备增删、改名、换版本才算「变了」。
///
/// 发现子系统（discover / 物理 IP 探测）的状态**不进名册** —— 那些是每轮
/// 重算的运行时状态，落盘只会带来「读到过期快照」的问题，见
/// `easy_remote::mod` 的调度器内存态。
fn fingerprint(devices: &[CachedDevice]) -> String {
    devices
        .iter()
        .map(|d| {
            format!(
                "{}|{}|{}",
                d.virtual_ip, d.hostname, d.version,
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// 该 peer 现在是否「数据面可通」，判据与前端 `isDeviceOnline` 同源：
/// p2p 直连恒可通；relay 路由要看沿途中继节点是否声明了 `avoid_relay_data`。
fn reachable(peer: &crate::easy_remote::ClientPeer) -> bool {
    peer.route == "p2p" || peer.relay_ok
}

/// 把本轮路由表里可通的设备并进名册（`client_peers` 每次成功返回时调用）。
///
/// 只做「新增 / 更新」，**不删**：本轮没出现的设备保留原条目，显示成离线即可。
pub fn record(peers: &[crate::easy_remote::ClientPeer]) {
    let now = now_ms();
    // 隔离被毒化的锁：名册坏了顶多不落盘，不能让设备轮询整个卡死。
    let mut guard = ROSTER.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let state = &mut *guard;

    // 先取一份 Copy 的写出时刻，下面 `devices` 的可变借用才不会和它打架。
    let written_at = state.written_at;
    let devices = state.devices.get_or_insert_with(read);

    let before = fingerprint(devices);
    for peer in peers {
        if !reachable(peer) || peer.virtual_ip.is_empty() {
            continue;
        }
        match devices
            .iter_mut()
            .find(|d| d.virtual_ip == peer.virtual_ip)
        {
            Some(slot) => {
                slot.hostname = peer.hostname.clone();
                slot.version = peer.version.clone();
                slot.last_seen_at = now;
            }
            None => devices.push(CachedDevice {
                hostname: peer.hostname.clone(),
                virtual_ip: peer.virtual_ip.clone(),
                version: peer.version.clone(),
                last_seen_at: now,
            }),
        }
    }

    let changed = fingerprint(devices) != before;
    let stale = written_at.is_none_or(|at| at.elapsed().as_secs() >= REFRESH_SECS);
    if !devices.is_empty() && (changed || stale) {
        if write(devices).is_ok() {
            state.written_at = Some(std::time::Instant::now());
        }
    }
}

/// 读整份名册。前端冷启动时调用一次，把里面的设备先铺成「离线」条目。
#[tauri::command]
pub fn load_device_roster() -> Vec<CachedDevice> {
    let mut guard = ROSTER.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.devices.get_or_insert_with(read).clone()
}

/// 删一台设备并落盘（前端「删除设备」时调用）。
///
/// 返回删除后的整份名册，前端可以直接替换列表。设备如果当前仍在线，下一轮
/// 轮询会把它重新加回来 —— 删除主要用来清理已经下线的残留条目。
#[tauri::command]
pub fn remove_device_roster(virtual_ip: String) -> Vec<CachedDevice> {
    let mut guard = ROSTER.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let state = &mut *guard;
    let devices = state.devices.get_or_insert_with(read);
    devices.retain(|d| d.virtual_ip != virtual_ip);
    let result = devices.clone();
    if write(devices).is_ok() {
        state.written_at = Some(std::time::Instant::now());
    }
    result
}
