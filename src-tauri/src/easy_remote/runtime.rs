//! 发现运行时状态：**进程内**的一台设备一份，key = 虚拟 IP。
//!
//! # 为什么全在内存
//!
//! 这些字段（端口状态、候选 IP、探测结果、探测节拍）都是**每轮重算**的
//! 运行时事实，不是需要跨重启保留的历史：
//!
//! - 落盘唯一的作用是「重启后不用重新发现」，但代价是读到过期快照——
//!   名册里的「Sunshine 未启动」可能是三天前的状态，比没有还糟；
//! - 重启代价本身可忽略：首轮 tick 立即 discover（亚秒级）+ 当轮探测，
//!   退避节拍从头爬（最多多探 7 次，探测本来就探不到时才发生）。
//!
//! 名册（`devices.json`）只保留设备身份与展示信息，不掺运行时状态。
//!
//! # 状态机
//!
//! ```text
//! 每 5s tick（路由表在线设备）：
//!   ① discover（无条件、无退避）
//!      200              → port_state = Ok
//!      503 not_running  → port_state = NotRunning（探测挂起）
//!      503 not_installed→ port_state = NotInstalled（探测挂起）
//!      超时/连接失败     → port_state = Unreachable（探测挂起）
//!   ② 探测（仅本轮 discover=Ok 且 now ≥ next_probe_at 且候选非空）
//!      成功 → physical_ip = 首个通的，probe_fails = 0，next_probe_at = 节拍开始+60s
//!      失败 → probe_fails += 1，next_probe_at = 节拍开始 + min(5×2^(fails-1), 600)
//!      （「节拍开始」= 本轮设备任务起点，不是结果写回时刻——探测要耗几百
//!      毫秒，按写回时刻起算会把下一次探测顶过下一个 tick，白等一拍。）
//! ```
//!
//! 转换规则（每轮比对上一轮状态）：
//! - `Ok → 非 Ok`：探测挂起（probe_due 只认 Ok），**`physical_ip` 与
//!   `probe_fails` 都保留**（2026-12-25 用户拍板：那是辛苦探测/积累出来的
//!   状态，svc 探活抖一次不该蒸发；动作路径在非 Ok 时本来就走不到）；
//! - `非 Ok → Ok`：`next_probe_at = now`（当轮立即补探一次），但
//!   **`probe_fails` 保留**——补探失败继续按原退避节奏爬，不从头 5s 再来；
//! - 候选（`lan_ips`）变了：`probe_fails = 0` + `next_probe_at = now`
//!   （当轮重探，退避从头爬——旧结果对新 IP 无效）。
//!
//! **候选不变时探测状态完全不动** —— 失败中的退避继续爬升不被打断，
//! 成功过的 60s 复核节奏不受扰。这是防止「discover 每 5s 清零一次
//! `probe_fails`，探测永远卡在 5s 一探」的关键。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::Notify;

/// 对端 Sunshine 的端口状态。
///
/// 「端口通不通」由**被控端 svc 自己说了算**（discover 的 200/503），
/// 控制端不做二次验证。
///
/// 注意：**没有** `InFlight` 变体——「discover 在途」是独立的标志位
/// （[`DeviceRuntime::in_flight`]），不占端口状态的位置：这样在途期间
/// 仍能保留上一轮终态，`ok → 非 ok` 的转换检测不会漏判。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PortState {
    /// discover 200：Sunshine 在跑，端口可用。
    ///
    /// 默认值仅满足 `DeviceRuntime::default()` 的 derive 要求，实际
    /// 不会被读到——条目只在 apply_discover_ok / apply_discover_unavailable
    /// 里创建并立刻写入真实终态。
    #[default]
    Ok,
    /// discover 503 `sunshine_not_running`：被控端装了 Sunshine 但没启动。
    NotRunning,
    /// discover 503 `sunshine_not_installed`：被控端没装 Sunshine。
    NotInstalled,
    /// discover 超时 / 连接失败：设备无响应。
    Unreachable,
}

impl PortState {
    /// 该状态下是否可以继续走后续动作（配对 / 串流）。
    pub fn is_usable(self) -> bool {
        matches!(self, PortState::Ok)
    }

    /// 给前端看的状态串（`peer_runtime_state` 命令的 `state` 字段）。
    pub fn as_str(self) -> &'static str {
        match self {
            PortState::Ok => "ok",
            PortState::NotRunning => "not_running",
            PortState::NotInstalled => "not_installed",
            PortState::Unreachable => "unreachable",
        }
    }

    /// 不可用时给用户看的一句话（区别「未启动」和「未安装」）。
    pub fn user_hint(self) -> &'static str {
        match self {
            PortState::NotRunning => "被控端的 Sunshine 未启动（请在被控端启动 Sunshine 后重试）",
            PortState::NotInstalled => "被控端未安装 Sunshine（不支持远程控制）",
            PortState::Unreachable => "设备无响应，请稍后重试",
            PortState::Ok => "",
        }
    }
}

/// 物理 IP 探测的 TCP 超时（毫秒）。局域网 RTT 亚毫秒级，300ms 很宽裕。
pub const LAN_PROBE_TIMEOUT_MS: u64 = 300;
/// 探测成功后的复核周期（秒）：IP 没变也定期确认一次物理链路还通。
pub const PROBE_RECHECK_SECS: u64 = 60;
/// 探测失败的退避起点（秒）。
pub const PROBE_BACKOFF_BASE_SECS: u64 = 5;
/// 探测失败的退避封顶（秒）：5→10→20→…→600。
///
/// 封顶不设成 20 是因为「两端常年不同局域网」是**常态**而非异常，
/// 探测永不成功很正常。600s 封顶 = 稳态每 10 分钟探一次（2×300ms），
/// 相当于没有负载，同时保留「IP 不变但可达性无声变化」的自愈兜底。
pub const PROBE_BACKOFF_MAX_SECS: u64 = 600;

/// 第 `fails` 次连续失败后的退避秒数：5s 起步 ×2 增长，封顶
/// [`PROBE_BACKOFF_MAX_SECS`]。
fn probe_backoff_secs(fails: u32) -> u64 {
    let shift = fails.saturating_sub(1).min(31);
    PROBE_BACKOFF_BASE_SECS
        .checked_shl(shift)
        .unwrap_or(PROBE_BACKOFF_MAX_SECS)
        .min(PROBE_BACKOFF_MAX_SECS)
}

/// 一台设备的运行时状态。
#[derive(Debug, Default)]
pub struct DeviceRuntime {
    /// 对端当前用的隧道路径：`p2p`（直连）/ `relay`（中继）。
    ///
    /// 调度器每轮从路由表写入（路由变了就变）。动作路径据此告诉 Moonlight
    /// 走的是哪种路由（`--route` 参数）。物理直连时不看这个字段——那条路
    /// 根本不经隧道。
    pub route: String,    /// 对端 Sunshine 基口（discover 200 回填）。**配置值**，任何端口状态下
    /// 都不清——它只说明「Sunshine 装的时候用的是哪个口」。
    pub sunshine_port: Option<u16>,
    /// 对端局域网 IPv4 候选（discover 200 回填，顺序 = 物理直连优先级）。
    pub lan_ips: Vec<String>,
    /// **上一轮 discover 的终态**。在途期间保持不变（`in_flight` 是另一
    /// 个标志），这样 ok → 非 ok 的转换检测不会被在途标记吃掉。
    pub port_state: PortState,
    /// discover 在途标志。动作路径看到这个就等它回来。
    pub in_flight: bool,
    /// 探测出的物理直连地址（只有探测成功才有值）。
    pub physical_ip: Option<String>,
    /// 下次探测的时刻（ms since epoch）。
    pub next_probe_at: u64,
    /// 连续探测失败次数（决定退避间隔）。
    pub probe_fails: u32,
    /// discover 在途时的完成信号：动作路径等它拿端口状态。
    pub notify: Arc<Notify>,
}

impl DeviceRuntime {
    fn new() -> Self {
        Self {
            port_state: PortState::Unreachable,
            ..Default::default()
        }
    }
}

/// 调度器的进程内状态：虚拟 IP → 运行时状态。
#[derive(Default)]
pub struct RuntimeStore {
    devices: HashMap<String, DeviceRuntime>,
}

static STORE: std::sync::LazyLock<Mutex<RuntimeStore>> =
    std::sync::LazyLock::new(|| Mutex::new(RuntimeStore::default()));

/// 锁的隔离：运行时状态坏了顶多丢一次探测，不能让设备轮询卡死。
fn with_store<T>(f: impl FnOnce(&mut RuntimeStore) -> T) -> T {
    let mut guard = STORE.lock().unwrap_or_else(|p| p.into_inner());
    f(&mut guard)
}

pub(crate) fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// 取一台设备的运行时状态快照（不含 notify 句柄）。
#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub sunshine_port: Option<u16>,
    pub lan_ips: Vec<String>,
    /// 上一轮 discover 的终态。
    pub port_state: PortState,
    /// 本轮 discover 是否还在途。
    pub in_flight: bool,
    pub physical_ip: Option<String>,
    /// 对端当前用的隧道路径（`p2p` / `relay`）。
    pub route: String,
}

/// 读某台设备的运行时快照。设备不在内存里 → `None`（动作路径据此报
/// 「设备状态未知」，等下一轮 5s 轮询自然补上）。
pub fn snapshot(virtual_ip: &str) -> Option<DeviceSnapshot> {
    with_store(|store| {
        store.devices.get(virtual_ip).map(|d| DeviceSnapshot {
            sunshine_port: d.sunshine_port,
            lan_ips: d.lan_ips.clone(),
            port_state: d.port_state,
            in_flight: d.in_flight,
            physical_ip: d.physical_ip.clone(),
            route: d.route.clone(),
        })
    })
}

/// 取某台设备的「在途完成信号」句柄。设备还没进内存 → `None`。
pub fn notify_handle(virtual_ip: &str) -> Option<Arc<Notify>> {
    with_store(|store| store.devices.get(virtual_ip).map(|d| d.notify.clone()))
}

/// 标记「discover 已发出、结果未回」。
///
/// **不动 `port_state`**：在途期间保留上一轮终态，`ok → 非 ok` 的转换
/// 检测才不会因为中间夹了一次在途而漏判。
///
/// 返回值是本设备的完成信号句柄，动作路径拿着它等结果。
pub fn mark_in_flight(virtual_ip: &str) -> Arc<Notify> {
    with_store(|store| {
        let slot = store
            .devices
            .entry(virtual_ip.to_string())
            .or_insert_with(DeviceRuntime::new);
        slot.in_flight = true;
        slot.notify.clone()
    })
}

/// 记录一台设备当前走的隧道路径（`p2p` / `relay`）。
///
/// 调度器每轮从路由表拿到后写一次。动作路径据此决定给 Moonlight 传
/// `--route p2p` 还是 `--route relay`（物理直连时传 `lan`，不经隧道）。
pub fn apply_route(virtual_ip: &str, route: &str) {
    with_store(|store| {
        if let Some(slot) = store.devices.get_mut(virtual_ip) {
            slot.route = route.to_string();
        }
    });
}

/// discover 结果回来了：写端口状态 + 候选，并按转换规则调整探测节拍。
///
/// `lan_ips` 是本轮 discover 下发的候选；与上一轮不同则清零退避、当轮重探
/// （旧候选对新的 IP 没有参考意义）。
pub fn apply_discover_ok(virtual_ip: &str, port: u16, lan_ips: &[String]) {
    let now = now_ms();
    with_store(|store| {
        let slot = store
            .devices
            .entry(virtual_ip.to_string())
            .or_insert_with(DeviceRuntime::new);
        let was_ok = slot.port_state == PortState::Ok;
        slot.port_state = PortState::Ok;
        slot.in_flight = false;
        slot.sunshine_port = Some(port);
        let candidates_changed = slot.lan_ips != lan_ips;
        slot.lan_ips = lan_ips.to_vec();
        if candidates_changed {
            // 候选变了：旧探测结果对新 IP 无效，当轮就重探，退避从头爬。
            slot.probe_fails = 0;
            slot.next_probe_at = now;
        } else if !was_ok {
            // 非 ok → ok（svc 探活抖动恢复）：当轮立即补探一次，但
            // **probe_fails 保留**（2026-12-25 用户拍板：立即探一次可以，
            // 没说退避从头来——这次补探再失败就接着按原节奏爬）。
            slot.next_probe_at = now;
        }
    });
}

/// discover 返回了非 ok 的状态（not_running / not_installed / 无响应）。
///
/// 三种状态的调度处理相同（探测挂起、退避继续爬），只有文案有别。
pub fn apply_discover_unavailable(virtual_ip: &str, state: PortState) {
    with_store(|store| {
        let slot = store
            .devices
            .entry(virtual_ip.to_string())
            .or_insert_with(DeviceRuntime::new);
        slot.port_state = state;
        slot.in_flight = false;
        // ok → 非 ok：只挂起探测（probe_due 只认 Ok），**不清 physical_ip**。
        // 2026-12-25 用户拍板：物理 IP 是辛苦探测出来的结果，svc 探活抖一次
        // （比如瞬时 not_running）不该把它蒸发掉；下一次探测自然会刷新它。
        // 之前在这里置 None 的后果：discover 闪断一次，设备详情页的物理 IP
        // 就消失，动作路径也退回虚拟 IP 走隧道。
    });
}

/// 记录一次探测结果。返回 `true` = 探测成功。
///
/// `tick_started_ms` 是**本次节拍的开始时间**（设备任务起点的 epoch 毫秒）。
/// `next_probe_at` 从它起算，**不是从结果写回时刻**——探测本身要耗几百毫秒，
/// 按 now 起算会把下一次探测推过下一个 tick 的门口，白白多等一个节拍
/// （2026-12-25 拍板）。
pub fn apply_probe_result(virtual_ip: &str, hit: Option<String>, tick_started_ms: u64) -> bool {
    with_store(|store| {
        let slot = store
            .devices
            .entry(virtual_ip.to_string())
            .or_insert_with(DeviceRuntime::new);
        match hit {
            Some(ip) => {
                slot.physical_ip = Some(ip);
                slot.probe_fails = 0;
                slot.next_probe_at = tick_started_ms + PROBE_RECHECK_SECS * 1000;
                true
            }
            None => {
                slot.physical_ip = None;
                slot.probe_fails = slot.probe_fails.saturating_add(1);
                let delay = probe_backoff_secs(slot.probe_fails) * 1000;
                slot.next_probe_at = tick_started_ms + delay;
                false
            }
        }
    })
}

/// 该设备现在是否轮到探测（discover=ok、候选非空、且到点）。
///
/// 只读判定，不改状态——真正的探测在后台任务里做。
pub fn probe_due(virtual_ip: &str) -> bool {
    let now = now_ms();
    with_store(|store| {
        let Some(slot) = store.devices.get(virtual_ip) else {
            return false;
        };
        slot.port_state == PortState::Ok
            && !slot.lan_ips.is_empty()
            && now >= slot.next_probe_at
    })
}

/// 让这台设备的探测**立刻到期**（不等 60 秒复核）。
///
/// 用途（2026-12-25 用户拍板）：动作路径（配对 / 进入桌面）遇到网络失败时
/// 调用——用户不该干等一整个复核周期才知道物理链路是不是真的断了。
///
/// **只提前探测时间，不动 `physical_ip`**：物理 IP 的存废只由探测结果决定，
/// 动作失败不直接判它死刑（可能是端口失效、Sunshine 没起等别的原因）。
/// 下一轮调度器（≤5s）会重新探一次，结果照常写回。
pub fn trigger_probe_now(virtual_ip: &str) {
    let now = now_ms();
    with_store(|store| {
        if let Some(slot) = store.devices.get_mut(virtual_ip) {
            slot.next_probe_at = now;
        }
    });
}

/// 每轮调度器都会调用（维持调用点不增不减），但**不再清理任何东西**。
///
/// 2026-12-25 拍板：设备下线只是隧道状态，运行时状态一个字段都不清——
/// `physical_ip` / `lan_ips` / `sunshine_port` 是设备属性，下线不会变，
/// 重新上线直接可用；动作按钮（配对/进入桌面）在前端由在线状态 disable，
/// 下线设备根本走不到动作路径，旧状态没有消费方。原实现按单轮路由表采样
/// `retain` 掉不在 targets 的设备，路由抖一轮就把攒出来的探测结果蒸发
/// （正是「物理 IP 消失一会又出现」的后端根因）。
///
/// 全清时机只有两个：客户端重启（内存态天然清）；重新编辑并保存网络
/// （`set_direct_config` 里 `session_active=true` 时调 [`clear_all`]）。
pub fn retain_only(_online: &[String]) {}

/// 清空整个运行时状态（重新编辑并保存网络时调用：网络名/密钥/网段可能
/// 全变，旧网络里的端口、候选、探测结果对新网络没有意义）。
pub fn clear_all() {
    with_store(|store| store.devices.clear());
}

/// 逐个 TCP 探测候选 IP 的 `port`，返回**第一个探得通的**。
///
/// 顺序 = svc 下发的顺序 = 物理直连优先级（按网卡跃点数升序）。
pub async fn probe_candidates(port: u16, candidates: &[String]) -> Option<String> {
    if candidates.is_empty() {
        return None;
    }
    let timeout = Duration::from_millis(LAN_PROBE_TIMEOUT_MS);
    for ip in candidates {
        let addr = format!("{ip}:{port}");
        let ok = tokio::time::timeout(timeout, tokio::net::TcpStream::connect(&addr))
            .await
            .map(|r| r.is_ok())
            .unwrap_or(false);
        if ok {
            return Some(ip.clone());
        }
    }
    None
}
