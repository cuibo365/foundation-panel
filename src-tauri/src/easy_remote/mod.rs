//! easy-remote 的直连客户端逻辑：从 easy-remote-client 文件级复制（方案 A），只保留直连模式。
//! 组成：EasyTier RPC（core_rpc）、组网状态与心跳（client）、设备清单（devices）、
//! 对端发现（discovery）、Sunshine 配对（pairing）、串流窗口（moonwin/streaming）、
//! 实例基座（instance_base）。
//! 下面的 #[tauri::command] 不在这里注册——panel 的 main.rs 挑选需要的注册。
//! 注册表（远程注册表服务端）模式在源项目里已不存在，本模块天然只有直连路径。
//!
//! 历史备注：原 easy-remote-client 内嵌的「剪贴板 GUI 代理」host_clipboard 已随
//! client 壳子一并弃用（2026-12-23），剪贴板职责回到 panel 原生的 `clipboard.rs`。

pub mod client;
pub mod core_rpc;
pub mod devices;
pub mod discovery;
pub mod instance_base;
pub mod moonwin;
pub mod pairing;
pub mod runtime;
pub mod streaming;

use std::collections::HashMap;
use std::sync::Arc;

use easytier_proto::api::config::{
    ConfigPatchAction, InstanceConfigPatch, PatchConfigRequest, VpnPortalClientPatch,
};
use easytier_proto::api::instance::{
    GetVpnPortalInfoRequest, InstanceIdentifier, VpnPortalInfo, instance_identifier,
};
use easytier_proto::api::logger::SetLoggerConfigRequest;
use easytier_proto::api::manage::{
    CollectNetworkInfoRequest, CollectNetworkInfoResponse, ConfigSource,
    DeleteNetworkInstanceRequest, GetNetworkInstanceConfigRequest, ListNetworkInstanceMetaRequest,
    ListNetworkInstanceRequest, NetworkConfig, RunNetworkInstanceRequest, ValidateConfigRequest,
    ValidateConfigResponse,
};
use easytier_proto::rpc_types::controller::{BaseController, Controller as _};
use uuid::Uuid;

use tauri::{AppHandle, Emitter, Manager as _};

/// core 的版本号。
///
/// 新架构里 easytier 不再编进客户端，`easytier::VERSION` 这个常量也就没了。
/// 这个值要跟 `easy-remote-svc` 托管的 `easytier-core.exe` 对上（升级 core 时记得改），
/// 前端只用它做展示。
const EASYTIER_VERSION: &str = "2.7.1";

// ---------------------------------------------------------------------------
// 通用返回类型
//
// 这些结构原来是 easytier-core 的 management 层定义的（OperationOutcome /
// ManagementStatus / ListNetworkInstanceIdsJsonResp …）。新架构只走 core 的标准
// RPC，那套类型不存在了，这里按前端 TypeScript 的形状重新定义一份：
//   * 字段名用 snake_case（前端接口就是这么写的）
//   * 实例 id 一律用 uuid 字符串（proto 里的 UUID 是四个 u32，前端不认）
// ---------------------------------------------------------------------------

#[derive(serde::Serialize, Clone)]
pub(crate) struct OperationOutcome {
    pub(crate) runtime_applied: bool,
    pub(crate) persistence_warning: Option<String>,
    pub(crate) reconciliation_warning: Option<String>,
}

impl OperationOutcome {
    fn applied() -> Self {
        Self {
            runtime_applied: true,
            persistence_warning: None,
            reconciliation_warning: None,
        }
    }
}

#[derive(serde::Serialize)]
pub(crate) struct ManagementStatus {
    running_instances: Vec<String>,
    desired_enabled: Vec<String>,
    runtime_state_known: bool,
    last_outcome: OperationOutcome,
}

#[derive(serde::Serialize)]
pub(crate) struct ListNetworkInstanceIdResponse {
    /// 实例 id 在 proto 里是四个 u32（`common.UUID`），**前端 lib 正是按这个形状
    /// 解析的**（`Utils.UuidToStr` 读 part1..part4）。这里必须原样透传，转成字符串
    /// 会让前端拿到一串全零 uuid（`part1 ?? 0` 兜底），于是「网络调试」页认不出
    /// 任何实例、直连建网也会误判「实例不在跑」。
    running_inst_ids: Vec<easytier_proto::common::Uuid>,
    /// core 只有「在跑」和「没有」两种状态，没有「存在但禁用」。
    /// 这个字段留着是为了不破坏前端类型，恒为空数组。
    disabled_inst_ids: Vec<easytier_proto::common::Uuid>,
}

/// 网络元信息。字段按前端 `Api.NetworkMeta`（lib 的 modules/api.ts）来：
/// 只要 `network_name` + `config_permission`，实例 id 不进结构体（它是 map 的 key）。
#[derive(serde::Serialize)]
pub(crate) struct NetworkMeta {
    network_name: String,
    /// core 的 `ConfigFilePermission` 位标志，决定前端是否允许编辑/删除该实例。
    config_permission: u32,
}

#[derive(serde::Serialize)]
pub(crate) struct GetNetworkMetasResponse {
    /// key 是实例 id 的 uuid 字符串，前端按它做缓存索引。
    metas: HashMap<String, NetworkMeta>,
}

/// `load_configs` 的入参，形状对齐前端 `sendConfigs` 传的 `{config, source}`。
#[derive(serde::Deserialize)]
pub(crate) struct StoredConfig {
    config: NetworkConfig,
    #[serde(default)]
    source: Option<String>,
}

// ---------------------------------------------------------------------------
// RPC 小工具
// ---------------------------------------------------------------------------

async fn core_rpc() -> Result<Arc<core_rpc::CoreRpc>, String> {
    core_rpc::shared()
        .await
        .map_err(|e| format!("{e:#}"))
}

/// 默认 5 秒超时的 controller。core 是本机进程，正常都在毫秒级；
/// 只有 `run_network_instance` 这种要建 TUN 的操作需要放宽。
fn ctrl() -> BaseController {
    BaseController::default()
}

fn ctrl_timeout(ms: i32) -> BaseController {
    let mut c = BaseController::default();
    c.set_timeout_ms(ms);
    c
}

/// 停 / 删本机网络实例的超时。
///
/// core 是本机进程，正常删除是毫秒级（停 TUN + 删 toml）。原来统一给 10 秒，是照着
/// 「建 TUN 可能慢」留的余量，对删除属于过度保守：core 一旦假死（RPC 门户还占着端口
/// 但不再应答），退出登录要干等满 10 秒。3 秒足够覆盖冷启动后第一次删除，
/// 真出问题时也能快速失败，把决定权交回 UI。
const INSTANCE_STOP_TIMEOUT_MS: i32 = 3_000;

fn parse_instance_id(raw: &str) -> Result<Uuid, String> {
    raw.trim()
        .parse::<Uuid>()
        .map_err(|e| format!("实例 id 不是合法 uuid（{raw}）：{e}"))
}

fn instance_selector(id: Uuid) -> Option<InstanceIdentifier> {
    Some(InstanceIdentifier {
        selector: Some(instance_identifier::Selector::Id(id.into())),
    })
}

#[tauri::command]
pub(crate) fn easytier_version() -> Result<String, String> {
    Ok(EASYTIER_VERSION.to_string())
}

/// 本机主机名。登录页「设备名」留空时用它兜底，与下发给 core 的 hostname 一致。
#[tauri::command]
pub(crate) fn local_hostname() -> String {
    client::Client::device_name()
}

#[tauri::command]
pub(crate) fn set_dock_visibility(app: tauri::AppHandle, visible: bool) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        use tauri::ActivationPolicy;
        app.set_activation_policy(if visible {
            ActivationPolicy::Regular
        } else {
            ActivationPolicy::Accessory
        })
        .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (app, visible);
    Ok(())
}

/// 把 `NetworkConfig` 渲染成 TOML 文本（前端「高级设置」页的预览用）。
///
/// 借用 core 的 `ValidateConfig`：它的返回值里就带渲染好的 toml_config，
/// 客户端自己再写一份 TOML 生成器没有意义（字段上百个，必然两边漂移）。
#[tauri::command]
pub(crate) async fn parse_network_config(cfg: NetworkConfig) -> Result<String, String> {
    let rpc = core_rpc().await?;
    let resp = rpc
        .web_client()
        .validate_config(
            ctrl(),
            ValidateConfigRequest {
                config: Some(cfg),
            },
        )
        .await
        .map_err(|e| e.to_string())?;
    Ok(resp.toml_config)
}

/// 以前支持「粘贴 TOML 导入配置」，靠的是 easytier 库里的 TomlConfigLoader。
///
/// 现在客户端不链接 easytier，core 也没有「TOML → NetworkConfig」的 RPC
/// （`RunNetworkInstance` 只收结构化配置），所以这个能力做不了。
/// 保留命令是为了让前端拿到一句能看懂的报错，而不是「command not found」。
#[tauri::command]
pub(crate) fn generate_network_config(toml_config: String) -> Result<NetworkConfig, String> {
    // 参数必须叫 toml_config（Tauri 按名字从 JS 的 tomlConfig 取参数），
    // 但这里用不上，显式忽略以免 future 报 unused 警告。
    let _ = toml_config;
    Err("当前版本不支持从 TOML 导入配置，请用表单逐项填写".to_string())
}

#[tauri::command]
pub(crate) async fn run_network_instance(cfg: NetworkConfig, save: bool) -> Result<OperationOutcome, String> {
    // core 在 run 时必定落盘（写 <config_dir>/<instance_id>.toml），
    // 所以 `save` 这个前端参数没有对应语义，保留只为兼容旧的调用形状。
    let _ = save;
    let rpc = core_rpc().await?;
    // 实例 id 由前端带上（它就是配置的一部分）；没带就现生成一个，
    // 否则 core 那边会和已有实例冲突。core 会把配置落到 --config-dir 下的
    // <instance_id>.toml，所以这个 id 必须稳定。
    let instance_id = match cfg.instance_id.as_deref() {
        Some(raw) if !raw.trim().is_empty() => parse_instance_id(raw)?,
        _ => Uuid::new_v4(),
    };

    rpc.web_client()
        .run_network_instance(
            // 建 TUN 网卡、起组网实例，给足时间。
            ctrl_timeout(30_000),
            RunNetworkInstanceRequest {
                inst_id: Some(instance_id.into()),
                config: Some(cfg),
                // 同 id 覆盖：前端「保存后重连」走的就是这条路。
                overwrite: true,
                source: ConfigSource::User as i32,
            },
        )
        .await
        .map_err(|e| e.to_string())?;
    Ok(OperationOutcome::applied())
}

#[tauri::command]
pub(crate) async fn get_management_status() -> Result<ManagementStatus, String> {
    let rpc = core_rpc().await?;
    let resp = rpc
        .web_client()
        .list_network_instance(ctrl(), ListNetworkInstanceRequest {})
        .await
        .map_err(|e| e.to_string())?;
    let ids: Vec<String> = resp
        .inst_ids
        .into_iter()
        .map(|id| Uuid::from(id).to_string())
        .collect();
    Ok(ManagementStatus {
        desired_enabled: ids.clone(),
        running_instances: ids,
        // 能连上 core 拉到列表，就说明运行态是确定的。
        runtime_state_known: true,
        last_outcome: OperationOutcome::applied(),
    })
}

#[tauri::command]
pub(crate) async fn collect_network_info(
    instance_id: String,
) -> Result<CollectNetworkInfoResponse, String> {
    let id = parse_instance_id(&instance_id)?;
    let rpc = core_rpc().await?;
    rpc.web_client()
        .collect_network_info(
            ctrl(),
            CollectNetworkInfoRequest {
                inst_ids: vec![id.into()],
            },
        )
        .await
        .map_err(|e| e.to_string())
}

/// 「我的设备」页判断某台设备「已连接」用的 peer 摘要。
///
/// 取**路由表**（`routes`）而不是直连 peer 列表（`peers`）：串流包可以走中继到对端，
/// 这时对端不在直连列表里，但照样能串；用 peers 会把这种情形误报成「未连接」。
///
/// 判据用虚拟 IP 而不是 hostname：设备名可能重复，虚拟 IP 由服务端独占分配。
#[derive(serde::Serialize)]
pub(crate) struct ClientPeer {
    virtual_ip: String,
    hostname: String,
    /// 与 easytier-cli 的 `cost_to_str` 同口径：`cost == 1` 是直连（p2p），
    /// 否则是 `relay(N)`。注意它只描述「几跳」，跟底层是 tcp 还是 udp 无关 ——
    /// TCP 打洞成功后同样是 p2p。
    route: String,
    /// 默认连接所用的隧道协议（tcp / udp / ws / quic …）。拿不到时给空串，
    /// 前端显示成 `-`，不要在这个位置瞎猜成 udp。
    protocol: String,
    /// 毫秒。直连取默认连接的 RTT，中继取路由的路径延迟（同 easytier-cli 的口径）。
    latency_ms: Option<f64>,
    /// 数据面是否可通：p2p 恒为 true；relay 路由时表示沿途的中继节点（按
    /// `next_hop` 查路由表里该节点的 feature_flag）没有声明 avoid_relay_data，
    /// 即「初始节点允许中继」。中继节点 disable_relay_data=true 时数据包会被
    /// 丢弃（见 easytier-core 的 AVOID_RELAY_COST 路由惩罚与 config_patch 测试），
    /// 这时 relay 路由只是 RPC 可达，不能算在线。
    relay_ok: bool,
    /// 对端声明的 EasyTier 版本（route.version ← RoutePeerInfo.easytier_version，
    /// 形如 "2.6.4-android" 或 "2.7.1-2834ca7d"）。前端据此划分平台：版本串里带
    /// 移动端 OS 标记（android / ios / harmony，见 MOBILE_VERSION_MARKS）视为移动
    /// 设备，其余视为 PC。
    version: String,
    /// 对端 peer id。设备详情页的「设备 ID」用它显示（直连模式 device_id 就是
    /// 虚拟 IP，不适合给人看）。
    peer_id: u32,
    /// 探测出的物理直连地址（局域网 IPv4）。探测成功才有值；没探到 = None。
    ///
    /// 2026-12-25：从 runtime 内存快照取，挂在这里让**物理 IP 跟着设备数据
    /// 一起走**——前端设备条目直接带它，详情页不用另建一份状态，也就不会出现
    /// 「上一台设备的 IP 显示在当前设备上」的串台（那是前端组件复用 + 裸 ref
    /// 不跟设备绑定造成的）。
    ///
    /// 取的是**上一轮探测**的结果：探测在本命令返回之后才异步发生（见
    /// `discovery_scheduler`），所以这轮拿到的值滞后一拍——但它始终是**这台
    /// 设备自己的**值，不会串到别台上。
    physical_ip: Option<String>,
    /// 上一轮 discover 的终态（`PortState::as_str()`：ok / not_running /
    /// not_installed / unreachable）。
    ///
    /// 2026-12-25 拍板：**PC 设备的「在线」= discover Ok**——被控端 Sunshine
    /// 在跑、可控制才算在线；NotRunning / NotInstalled / Unreachable 一律
    /// 离线（设备活着但控制不了，对用户等同离线）。移动端没有发现服务
    /// （discovery_scheduler 跳过它们），前端对移动端保持路由表判据，不读
    /// 这个字段。
    ///
    /// 条目不在 runtime 内存里（还没跑过 discover）按 Unreachable 处理，
    /// 语义即「未探测 = 未知 = 离线」。
    port_state: String,
}

/// 当前实例路由表里可达的对端。
///
/// 未登录、没套用配置、RPC 还没连上时后端会直接报错，前端按「谁都连不上」处理即可，
/// 不用为这些状态单独造一份返回值。
///
/// `app` 由 Tauri 注入（前端不传），供发现调度器在后台发起 discover。
#[tauri::command]
pub(crate) async fn client_peers(
    app: tauri::AppHandle,
    instance_id: String,
) -> Result<Vec<ClientPeer>, String> {
    let id = parse_instance_id(&instance_id)?;
    let rpc = core_rpc().await?;
    let resp = rpc
        .web_client()
        .collect_network_info(
            ctrl(),
            CollectNetworkInfoRequest {
                inst_ids: vec![id.into()],
            },
        )
        .await
        .map_err(|e| e.to_string())?;

    // 只跑一个实例，map 里通常就一条；用 running 过滤是为了实例刚创建、还没真正跑起来时
    // 返回空集合，而不是把半初始化的路由表当成「已连接」。
    let Some(info) = resp.info.and_then(|m| m.map.into_values().find(|i| i.running)) else {
        return Ok(Vec::new());
    };

    // 协议和真实 RTT 只在 peer 侧（`PeerInfo.conns`），路由表里没有；`peer_route_pairs`
    // 已经把两者配好对，按 peer_id 建索引后与 routes 合并。
    let mut conn_by_peer: HashMap<u32, (String, Option<f64>)> = HashMap::new();
    for pair in info.peer_route_pairs.iter() {
        let Some(peer) = pair.peer.as_ref() else {
            continue;
        };
        let default_id = peer.default_conn_id.as_ref().map(|id| id.to_string());
        let conn = default_id
            .as_deref()
            .and_then(|id| peer.conns.iter().find(|c| c.conn_id == id))
            .or_else(|| peer.conns.first());
        let protocol = conn
            .and_then(|c| c.tunnel.as_ref())
            .map(|t| t.tunnel_type.clone())
            .unwrap_or_default();
        conn_by_peer.insert(peer.peer_id, (protocol, pair.get_latency_ms()));
    }

    // 每个节点自己声明的 avoid_relay_data（route entry 的 feature_flag 是该节点
    // 自己的 flag，随路由同步传播）。初始节点（PublicServer / 共享节点）禁了
    // 数据转发时它为 true —— 经它中继的路由只剩 RPC 可达，数据包会被丢掉。
    // 查不到的节点按「允许中继」处理：普通 EasyTier 节点默认就是转发数据的，
    // 只有显式 disable_relay_data=true 的节点才会置位。
    let avoid_relay: HashMap<u32, bool> = info
        .routes
        .iter()
        .map(|r| {
            (
                r.peer_id,
                r.feature_flag
                    .as_ref()
                    .map(|f| f.avoid_relay_data)
                    .unwrap_or(false),
            )
        })
        .collect();

    // 本机的身份（peer_id + 虚拟 IP）。路由快照里不该出现自己，但启动期会收到
    // 自己的路由信息经中继绕回来的「回声」——同虚拟 IP 的 relay(N) 条目
    // （network.vue 节点信息表里能看到同 IP 出现「本机」和 relay 两行）。
    // 前端按虚拟 IP 合成设备列表，回声会变成一台假的本机设备，还可能把
    // 真条目的路由详情顶掉。这里按 peer_id 和虚拟 IP 双重过滤。
    let my_peer_id = info.my_node_info.as_ref().map(|n| n.peer_id);
    let my_ipv4 = info
        .my_node_info
        .as_ref()
        .and_then(|n| n.virtual_ipv4.as_ref())
        .and_then(|ip| ip.address.as_ref().map(|a| a.to_string()));

    let peers: Vec<ClientPeer> = info
        .routes
        .into_iter()
        .filter_map(|route| {
            if my_peer_id == Some(route.peer_id) {
                return None;
            }
            // `ipv4_addr` 是 Option，`address` 又是一个 Option，两次都要 `as_ref()`：
            // 直接写 `?.address?` 会从共享引用里 move，prost 生成的结构不是 Copy。
            let virtual_ip = route.ipv4_addr.as_ref()?.address.as_ref()?.to_string();
            if my_ipv4.as_deref() == Some(virtual_ip.as_str()) {
                return None;
            }
            let conn = conn_by_peer.get(&route.peer_id);
            // 直连才用连接的 RTT；中继时 peer 侧的 conn 是「到下一跳」的，
            // 用它会把三跳路径报成单跳延迟，所以改看路由自带的 path_latency。
            let latency_ms = if route.cost == 1 {
                conn.and_then(|(_, latency)| *latency)
            } else {
                Some(f64::from(route.path_latency))
            };
            let relay_ok = route.cost == 1
                || !avoid_relay
                    .get(&route.next_hop_peer_id)
                    .copied()
                    .unwrap_or(false);
            // route.version 就是该节点上报的 easytier 版本字符串；peer_id 取自
            // 同一条路由条目（协议里的 Route.peer_id）。两者都随路由表同步过来。
            let version = route.version.clone();
            let peer_id = route.peer_id;
            // runtime 内存快照：key 与调度器写入时**同源**（都是 peer.virtual_ip
            // 原值，裸 IP），所以这里直接查即可。必须在构造结构体**之前**读：
            // 字段构造会把 virtual_ip move 走，之后再借就 E0382。
            let snapshot = crate::easy_remote::runtime::snapshot(&virtual_ip);
            // port_state 是 Copy，先用 as_ref() 取走不影响后面 move physical_ip。
            let port_state = snapshot
                .as_ref()
                .map(|s| s.port_state.as_str().to_string())
                .unwrap_or_else(|| crate::easy_remote::runtime::PortState::Unreachable.as_str().to_string());
            let physical_ip = snapshot.and_then(|snapshot| snapshot.physical_ip);
            Some(ClientPeer {
                virtual_ip,
                hostname: route.hostname,
                version,
                peer_id,
                route: if route.cost == 1 {
                    "p2p".to_string()
                } else {
                    format!("relay({})", route.cost)
                },
                protocol: conn.map(|(protocol, _)| protocol.clone()).unwrap_or_default(),
                latency_ms,
                relay_ok,
                physical_ip,
                port_state,
            })
        })
        .collect();

    // 顺手把「数据面可通的设备」并进本地名册（`data\devices.json`）：前端
    // 冷启动时靠它先铺一份离线列表，否则关掉客户端再打开，暂时不在线的设备
    // 会从界面上彻底消失（名册在进程内，重启就空了）。
    // 这里只有写盘才碰磁盘，且仅在成员/名字/版本变化时发生，正常情况下就是
    // 一次内存比对，不会拖慢这轮轮询。
    devices::record(&peers);
    // 发现调度器：为可通设备补齐 Sunshine 端口 + 局域网 IP 缓存（discover
    // 不阻塞本轮轮询，后台执行）。详见 `discovery_scheduler`。
    discovery_scheduler(&app, &peers);
    Ok(peers)
}

// ---------------------------------------------------------------------------
// 发现调度器：discover 轮询 + 物理 IP 探测
//
// 设计（2026-12-24 用户拍板）：
// - **discover 每 5s 无条件调用**，无快慢通道、无退避表。503 / 超时都只是
//   「本轮这个端口状态不好」，下一轮照发——路由表说它在线，就得持续确认。
// - **物理 IP 探测**挂在同一个 5s 循环上（不另起任务），按设备自己的
//   `next_probe_at` 节拍走，失败按 5→10→…→600s 指数退避。
// - 全部状态在**进程内存**里（`runtime` 模块），不落盘：这些是每轮重算的
//   运行时事实，落盘只会读到过期快照。
// ---------------------------------------------------------------------------

/// 版本串里是否带移动端 OS 标记（与前端 `isMobileVersion` 同口径）。
///
/// 移动端构建把 OS 拼在版本号尾部（`2.6.4-android`），按非字母数字切
/// 开后任一 token 以 android / ios / harmony 开头即视为移动端。移动端
/// 只是虚拟网成员，**没有 easy-remote-svc 宿主**（发现服务），契约里
/// 就不存在 discover——调度器据此跳过，免得每 5s 一轮注定失败的请求
/// 和恒 Unreachable 的误导状态。版本串取不到时按 PC 参与发现（与前端
/// `platformFromVersion` 的兜底口径一致）。
fn is_mobile_version(version: &str) -> bool {
    const MARKS: [&str; 3] = ["android", "ios", "harmony"];
    version
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
        .any(|token| MARKS.iter().any(|m| token.starts_with(m)))
}

/// 每轮 `client_peers` 成功返回时调用：对可通设备发起 discover，必要时
/// 顺带做一次物理 IP 探测。
///
/// **每台设备一个独立后台任务**（2026-12-25 拍板，多台并行），互不阻塞，
/// 也**绝不阻塞** 5s 轮询本身。
fn discovery_scheduler(app: &tauri::AppHandle, peers: &[ClientPeer]) {
    let mut targets: Vec<String> = Vec::new();
    for peer in peers {
        // 判据与 devices::record 的 reachable 同源：p2p 直连或 relay 可通。
        if !(peer.route == "p2p" || peer.relay_ok) || peer.virtual_ip.is_empty() {
            continue;
        }
        // 移动端没有发现服务，跳过（内存态不清，见 runtime::retain_only）。
        if is_mobile_version(&peer.version) {
            continue;
        }
        targets.push(peer.virtual_ip.clone());
        // 路由类型记进运行时状态：动作路径（配对 / 进入桌面）要据此告诉
        // Moonlight 走的是 p2p 直连还是中继。
        runtime::apply_route(&peer.virtual_ip, &peer.route);
    }
    // 下线只是隧道状态，不在 targets 的设备内存态原样保留（2026-12-25
    // 拍板）：本调用已是空操作，保留调用点只为节奏稳定、合并友好。
    runtime::retain_only(&targets);
    if targets.is_empty() {
        return;
    }

    let app = app.clone();
    // 2026-12-25 拍板：**每台设备一个独立任务**，多台并行。原来的单任务串行
    // 循环里，一台无响应设备要吃满 3s discover 超时才能轮到下一台，设备一多
    // 一轮就超出 5s tick，后一轮的任务跟前一轮叠在同一条队里。
    // 各设备状态写回都是独立的内存槽，并行互不干扰；设备级去重不做——
    // 5s 一轮的节奏下重叠窗口很小，真正防重靠的是动作路径等的 Notify 语义。
    for ip in targets {
        let app = app.clone();
        let ip = ip.clone();
        tokio::spawn(async move {
            // 标在途：动作路径（配对 / 进入桌面）看到内存态 in_flight 时，
            // 等这个信号拿最终状态，而不是干等下一轮 5s 轮询。
            runtime::mark_in_flight(&ip);
            // 计时起点：discover 接口（fetch_peer_sunshine_hit 整体）的日志
            // 不论成败都带耗时——排查「设备为什么离线 / 为什么这么慢」看这一条。
            let started = std::time::Instant::now();
            // 本次节拍的开始时间（epoch 毫秒）：探测的 next_probe_at 从这里
            // 起算，不从结果写回时刻起算——否则探测耗时会把下一拍顶过一个
            // tick，白白浪费一个节拍（2026-12-25 拍板）。
            let tick_started_ms = runtime::now_ms();
            match crate::easy_remote::discovery::fetch_peer_sunshine_hit(&app, &ip).await {
                Ok(Some(info)) => {
                    let port = info.base_port().unwrap_or(0);
                    let lan_ips = info.lan_ips.clone();
                    log::debug!(
                        "[discover] {ip} ok（{}ms）：base_port={port}，候选 [{}]",
                        started.elapsed().as_millis(),
                        lan_ips.join(", ")
                    );
                    runtime::apply_discover_ok(&ip, port, &lan_ips);
                    // 到点了才探（本轮刚恢复 / 候选刚变的设备 next_probe_at
                    // 已被置为 now → 当轮就探）。
                    if runtime::probe_due(&ip) {
                        if let Some(hit) = runtime::probe_candidates(port, &lan_ips).await {
                            log::debug!(
                                "[probe] {ip} 物理直连命中 {hit}:{port}（候选 {} 个）",
                                lan_ips.len()
                            );
                            runtime::apply_probe_result(&ip, Some(hit), tick_started_ms);
                        } else {
                            log::warn!(
                                "[probe] {ip} 物理直连探测失败：{} 个候选均无响应（port={port}），按退避重试",
                                lan_ips.len()
                            );
                            runtime::apply_probe_result(&ip, None, tick_started_ms);
                        }
                    }
                }
                // 503 not_installed：被控端没装 Sunshine。
                Err(text) if text.contains(crate::easy_remote::discovery::MARK_NOT_INSTALLED) => {
                    log::warn!(
                        "[discover] {ip} not_installed（{}ms）：被控端没装 Sunshine",
                        started.elapsed().as_millis()
                    );
                    runtime::apply_discover_unavailable(&ip, runtime::PortState::NotInstalled);
                }
                // 503 not_running：被控端装了但没启动。
                Err(text) if text.contains(crate::easy_remote::discovery::MARK_NOT_RUNNING) => {
                    log::warn!(
                        "[discover] {ip} not_running（{}ms）：被控端 Sunshine 未启动",
                        started.elapsed().as_millis()
                    );
                    runtime::apply_discover_unavailable(&ip, runtime::PortState::NotRunning);
                }
                // 其余 Err（解析失败等）按「无响应」处理。
                // Ok(None)：网络不通 / 鉴权失败 / 响应异常 → 无响应。
                Err(_) | Ok(None) => {
                    log::warn!(
                        "[discover] {ip} 无响应（{}ms）",
                        started.elapsed().as_millis()
                    );
                    runtime::apply_discover_unavailable(&ip, runtime::PortState::Unreachable);
                }
            }
            // 唤醒在途等待者：动作路径据此拿到刚写好的端口状态。
            if let Some(notify) = runtime::notify_handle(&ip) {
                notify.notify_waiters();
            }
        });
    }
}

#[tauri::command]
pub(crate) async fn get_vpn_portal_info(instance_id: String) -> Result<Option<VpnPortalInfo>, String> {
    let id = parse_instance_id(&instance_id)?;
    let rpc = core_rpc().await?;
    let response = rpc
        .vpn_portal()
        .get_vpn_portal_info(
            ctrl(),
            GetVpnPortalInfoRequest {
                instance: instance_selector(id),
            },
        )
        .await
        .map_err(|e| e.to_string())?;
    Ok(response.vpn_portal_info)
}

#[tauri::command]
pub(crate) async fn patch_vpn_portal_clients(
    instance_id: String,
    action: String,
    name: Option<String>,
    virtual_ip: Option<String>,
    groups: Option<Vec<String>>,
) -> Result<(), String> {
    let id = parse_instance_id(&instance_id)?;
    let action = match action.as_str() {
        "add" => ConfigPatchAction::Add,
        "remove" => ConfigPatchAction::Remove,
        "clear" => ConfigPatchAction::Clear,
        other => return Err(format!("invalid vpn portal client patch action: {other}")),
    };
    // clear 不带 client：core 那边 Clear 会忽略 client 内容。
    let client = if action == ConfigPatchAction::Clear {
        None
    } else {
        Some(easytier_proto::api::manage::VpnPortalClientConfig {
            name: name.unwrap_or_default(),
            virtual_ip: virtual_ip.unwrap_or_default(),
            groups: groups.unwrap_or_default(),
        })
    };

    let rpc = core_rpc().await?;
    rpc.config()
        .patch_config(
            ctrl(),
            PatchConfigRequest {
                patch: Some(InstanceConfigPatch {
                    vpn_portal_clients: vec![VpnPortalClientPatch {
                        action: action as i32,
                        client,
                    }],
                    ..Default::default()
                }),
                instance: instance_selector(id),
            },
        )
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// 改 core 的日志级别。客户端自己不再写 easytier 日志，日志全在 core 侧。
#[tauri::command]
pub(crate) async fn set_logging_level(level: String) -> Result<(), String> {
    // proto 的 LogLevel：DISABLED=0 ERROR=1 WARNING=2 INFO=3 DEBUG=4 TRACE=5
    let level = match level.trim().to_ascii_lowercase().as_str() {
        "off" | "disabled" | "none" => 0,
        "error" => 1,
        "warn" | "warning" => 2,
        "info" => 3,
        "debug" => 4,
        "trace" => 5,
        other => return Err(format!("未知日志级别: {other}")),
    };
    let rpc = core_rpc().await?;
    rpc.logger()
        .set_logger_config(ctrl(), SetLoggerConfigRequest { level })
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub(crate) async fn list_network_instance_ids() -> Result<ListNetworkInstanceIdResponse, String> {
    let rpc = core_rpc().await?;
    let resp = rpc
        .web_client()
        .list_network_instance(ctrl(), ListNetworkInstanceRequest {})
        .await
        .map_err(|e| e.to_string())?;
    Ok(ListNetworkInstanceIdResponse {
        running_inst_ids: resp.inst_ids,
        disabled_inst_ids: Vec::new(),
    })
}

/// 停掉一个网络实例。core 的 DeleteNetworkInstance 同时删掉实例和它落盘的配置。
///
/// 幂等：传不存在的 id 不会报错，所以调用方不必先查列表。
pub(crate) async fn stop_network_instance(
    _app: &AppHandle,
    instance_id: Uuid,
) -> Result<OperationOutcome, String> {
    let rpc = core_rpc().await?;
    rpc.web_client()
        .delete_network_instance(
            ctrl_timeout(INSTANCE_STOP_TIMEOUT_MS),
            DeleteNetworkInstanceRequest {
                inst_ids: vec![instance_id.into()],
            },
        )
        .await
        .map_err(|e| e.to_string())?;
    Ok(OperationOutcome::applied())
}

/// 收集本机网络凭据（**只取 data.json `direct` 里那个实例**，2026-12-25 拍板）。
///
/// 锚点是 `direct.instance_id`——用户当前登录的网络实例（单网络设计）。
/// core 里即使残留了别的实例（反复登录可能攒下多个 `<instance_id>.toml`），
/// 也与凭据无关：不遍历、不逐套尝试。这同时把 discover 的超时上界钉死在
/// 3s——不存在「401 换下一套」把 3s × 凭据数拖过 5s tick 的可能。
///
/// 当前只有发现服务（`discovery`）用它做 HTTP Basic 认证的凭据：被控端校验
/// 对端请求、控制端构造对端请求，两侧统一从 core 取，不引入第二套口令。
///
/// RPC 没连上 / 查询失败 / 未登录（instance_id 缺失或非法）都返回空集合——
/// 调用方把它当成「没有凭据」，不放大成错误。
pub(crate) async fn collect_network_credentials(_app: &AppHandle) -> Vec<(String, String)> {
    // 锚点：data.json 的 direct.instance_id（登录成功时写入的稳定实例 id）。
    let direct = crate::easy_remote::client::get_direct_config();
    let Ok(id) = parse_instance_id(&direct.instance_id) else {
        return Vec::new();
    };
    let Ok(rpc) = core_rpc::shared().await else {
        return Vec::new();
    };
    let Ok(resp) = rpc
        .web_client()
        .get_network_instance_config(
            ctrl(),
            GetNetworkInstanceConfigRequest {
                inst_id: Some(id.into()),
            },
        )
        .await
    else {
        return Vec::new();
    };
    let Some(cfg) = resp.config else {
        return Vec::new();
    };
    // 任一字段为空都没法构成 Basic 凭据（比如配置还没套用完整），按无凭据。
    let name = cfg.network_name.unwrap_or_default().trim().to_string();
    let secret = cfg.network_secret.unwrap_or_default().trim().to_string();
    if name.is_empty() || secret.is_empty() {
        return Vec::new();
    }
    vec![(name, secret)]
}

#[tauri::command]
pub(crate) async fn remove_network_instance(instance_id: String) -> Result<OperationOutcome, String> {
    let id = parse_instance_id(&instance_id)?;
    let rpc = core_rpc().await?;
    rpc.web_client()
        .delete_network_instance(
            ctrl_timeout(INSTANCE_STOP_TIMEOUT_MS),
            DeleteNetworkInstanceRequest {
                inst_ids: vec![id.into()],
            },
        )
        .await
        .map_err(|e| e.to_string())?;
    Ok(OperationOutcome::applied())
}

/// 启用 / 禁用某个配置。
///
/// core 的模型里只有「实例在跑」和「实例不存在」，没有「存在但禁用」这个中间态，
/// 所以「禁用」= 删实例（连带它落盘的 toml）。配置本体仍存在前端 localStorage 里，
/// 重新启用时前端会用保存的配置再跑一次 `run_network_instance`。
#[tauri::command]
pub(crate) async fn update_network_config_state(
    instance_id: String,
    disabled: bool,
) -> Result<OperationOutcome, String> {
    if !disabled {
        // 启用由前端发起 run_network_instance，这里不用做事。
        return Ok(OperationOutcome::applied());
    }
    let id = parse_instance_id(&instance_id)?;
    let rpc = core_rpc().await?;
    rpc.web_client()
        .delete_network_instance(
            ctrl_timeout(INSTANCE_STOP_TIMEOUT_MS),
            DeleteNetworkInstanceRequest {
                inst_ids: vec![id.into()],
            },
        )
        .await
        .map_err(|e| e.to_string())?;
    Ok(OperationOutcome::applied())
}

/// 保存配置但不启动。
///
/// core 只在 `RunNetworkInstance` 时把配置写进 `--config-dir`，没有单独的
/// 「只存不跑」接口；配置的权威副本本来就在前端 localStorage。
/// 这个命令保留为空操作，等前端瘦身时再决定要不要删。
#[tauri::command]
pub(crate) fn save_network_config(cfg: NetworkConfig) -> Result<(), String> {
    // 参数名必须和前端传的 `cfg` 对上，不能加下划线前缀。
    let _ = cfg;
    Ok(())
}

#[tauri::command]
pub(crate) async fn validate_config(cfg: NetworkConfig) -> Result<ValidateConfigResponse, String> {
    let rpc = core_rpc().await?;
    rpc.web_client()
        .validate_config(
            ctrl(),
            ValidateConfigRequest {
                config: Some(cfg),
            },
        )
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub(crate) async fn get_config(instance_id: String) -> Result<NetworkConfig, String> {
    let id = parse_instance_id(&instance_id)?;
    let rpc = core_rpc().await?;
    let resp = rpc
        .web_client()
        .get_network_instance_config(
            ctrl(),
            GetNetworkInstanceConfigRequest {
                inst_id: Some(id.into()),
            },
        )
        .await
        .map_err(|e| e.to_string())?;
    resp.config
        .ok_or_else(|| format!("core 里没有 {instance_id} 的配置"))
}

/// 启动时把「该启用的」配置批量套用一遍。
///
/// 前端把配置存在 localStorage，每次启动用 `enabled_networks`（实例 id 列表）
/// 说明哪些该跑。这里只按 id 跑，不认 source：core 的配置文件是唯一真相源，
/// 客户端不再维护第二份「期望状态」。
#[tauri::command]
pub(crate) async fn load_configs(
    configs: Vec<StoredConfig>,
    enabled_networks: Vec<String>,
) -> Result<(), String> {
    let enabled: std::collections::HashSet<String> = enabled_networks
        .into_iter()
        .map(|id| id.trim().to_lowercase())
        .collect();
    if enabled.is_empty() {
        return Ok(());
    }

    let rpc = core_rpc().await?;
    for entry in configs {
        let Some(raw_id) = entry.config.instance_id.clone() else {
            continue;
        };
        if !enabled.contains(&raw_id.trim().to_lowercase()) {
            continue;
        }
        let id = parse_instance_id(&raw_id)?;
        // 单条失败不阻断其余配置：比如某台机器上 TUN 被占，别的实例照跑。
        let _ = rpc
            .web_client()
            .run_network_instance(
                ctrl_timeout(30_000),
                RunNetworkInstanceRequest {
                    inst_id: Some(id.into()),
                    config: Some(entry.config),
                    overwrite: true,
                    source: ConfigSource::User as i32,
                },
            )
            .await;
        let _ = entry.source;
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn get_network_metas(instance_ids: Vec<Uuid>) -> Result<GetNetworkMetasResponse, String> {
    let rpc = core_rpc().await?;
    let resp = rpc
        .web_client()
        .list_network_instance_meta(
            ctrl(),
            ListNetworkInstanceMetaRequest {
                inst_ids: instance_ids.iter().map(|id| (*id).into()).collect(),
            },
        )
        .await
        .map_err(|e| e.to_string())?;
    let metas = resp
        .metas
        .into_iter()
        .filter_map(|meta| {
            // key 必须是 uuid 字符串：前端 `networkMetaCache[instanceId]` 直接索引。
            let id = meta.inst_id.map(|id| Uuid::from(id).to_string())?;
            Some((
                id,
                NetworkMeta {
                    network_name: meta.network_name,
                    config_permission: meta.config_permission,
                },
            ))
        })
        .collect();
    Ok(GetNetworkMetasResponse { metas })
}

// ---------------------------------------------------------------------------
// 服务 / 连接状态
//
// 新架构里「服务」是安装器装的 easy-remote-svc（托管 sunshine + easytier-core），
// 客户端进程不再自己装服务、也不再内嵌 core。所以这几个命令只做状态映射，
// 不再真的去装/启停服务。
// ---------------------------------------------------------------------------

#[tauri::command]
pub(crate) async fn get_service_status() -> Result<&'static str, String> {
    Ok(match core_rpc::shared().await {
        Ok(rpc) if rpc.is_alive() => "Running",
        _ => "Stopped",
    })
}

#[tauri::command]
pub(crate) fn set_service_status(enable: bool) -> Result<(), String> {
    let _ = enable;
    // 服务由安装器托管（easy-remote-svc）。客户端只负责连 RPC，
    // 需要启停请用 services.msc 或 `net start easyRemoteSunshine`。
    Ok(())
}

#[tauri::command]
pub(crate) fn init_service(opts: Option<serde_json::Value>) -> Result<(), String> {
    let _ = opts;
    Ok(())
}

/// 前端的「确保有连接」入口。
///
/// 参数是旧架构留下的（normal/service 模式、rpc portal 地址），新架构一律连本机
/// core 的固定端口，所以参数忽略。
#[tauri::command]
pub(crate) async fn init_rpc_connection(
    is_normal_mode: Option<bool>,
    url: Option<String>,
) -> Result<(), String> {
    // 参数名不能用下划线开头：Tauri 是按名字（camelCase → snake_case）取参数的。
    let _ = (is_normal_mode, url);
    core_rpc().await.map(|_| ())
}

#[tauri::command]
pub(crate) async fn is_client_running() -> Result<bool, String> {
    // 「客户端在跑」= core 的 RPC 连得上。
    match core_rpc::shared().await {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}

/// 配置服务器（easytier-web）模式已移除，保留命令做空实现。
#[tauri::command]
pub(crate) async fn init_web_client(url: Option<String>) -> Result<(), String> {
    let _ = url;
    Ok(())
}

#[tauri::command]
pub(crate) async fn is_web_client_connected() -> Result<bool, String> {
    Ok(false)
}

// 获取日志目录的辅助函数
fn get_log_dir(app: &tauri::AppHandle) -> Result<std::path::PathBuf, tauri::Error> {
    if cfg!(target_os = "android") {
        // Android: cache_dir + logs 子目录
        app.path().cache_dir().map(|p| p.join("logs"))
    } else {
        // 其他平台: 默认日志目录
        app.path().app_log_dir()
    }
}

#[tauri::command]
pub(crate) async fn get_log_dir_path(app: tauri::AppHandle) -> Result<String, String> {
    match get_log_dir(&app) {
        Ok(log_dir) => {
            std::fs::create_dir_all(&log_dir).ok();
            Ok(log_dir.to_string_lossy().to_string())
        }
        Err(e) => Err(format!("Failed to get log directory: {}", e)),
    }
}

/// core 的日志目录（排障真正要看的那份）。
///
/// `get_log_dir_path` 返回的是客户端自己的 `app_log_dir`（`%LOCALAPPDATA%\<id>\logs`），
/// 而 core 的日志由 easy-remote-svc 用 `--file-log-dir` 指定，落在 `{app}\logs\easytier`。
/// 两者不是同一个目录，界面上「打开日志目录」必须指向后者。
///
/// 安装态 exe 就在 `{app}` 下，直接拼；开发态 exe 在 `target\debug`，日志由
/// `build\easytier\start-core.bat` 写到 `build\easytier\logs`，所以向上找三层。
#[tauri::command]
pub(crate) fn get_core_log_dir_path() -> Result<String, String> {
    let exe_dir = std::env::current_exe()
        .map_err(|e| format!("无法定位程序路径: {e}"))?
        .parent()
        .ok_or_else(|| "无法定位程序目录".to_string())?
        .to_path_buf();

    let installed = exe_dir.join("logs").join("easytier");
    if installed.is_dir() {
        return Ok(installed.to_string_lossy().to_string());
    }

    let mut probe = exe_dir.as_path();
    for _ in 0..3 {
        let Some(parent) = probe.parent() else {
            break;
        };
        let dev = parent.join("build").join("easytier").join("logs");
        if dev.is_dir() {
            return Ok(dev.to_string_lossy().to_string());
        }
        probe = parent;
    }

    // 都没找到（服务还没写过日志）：把安装态目录建出来，让「打开目录」不至于报错，
    // 用户能看到它是空的、从而知道 core 还没起。
    std::fs::create_dir_all(&installed).ok();
    Ok(installed.to_string_lossy().to_string())
}

#[cfg(not(target_os = "android"))]
fn toggle_window_visibility(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let visible = window.is_visible().unwrap_or_default();
        let minimized = window.is_minimized().unwrap_or_default();
        let focused = window.is_focused().unwrap_or_default();

        let should_show = !visible || minimized || !focused;
        if should_show {
            if !visible {
                let _ = window.show();
            }
            if minimized {
                let _ = window.unminimize();
            }
            if !focused {
                let _ = window.set_focus();
            }
            let _ = set_dock_visibility(app.clone(), true);
        } else {
            let _ = window.hide();
            let _ = set_dock_visibility(app.clone(), false);
        }
    }
}

/// 当前可执行文件路径。原来只给 `check_sudo` 提权重启用，现在只剩 linux 的
/// `linux_tray` 需要它（APPIMAGE 场景下 `current_exe()` 指向挂载目录里的副本，
/// 必须用 `$APPIMAGE` 才能重拉同一个 AppImage），所以只在该平台编译。
#[cfg(target_os = "linux")]
fn get_exe_path() -> String {
    if let Ok(appimage_path) = std::env::var("APPIMAGE")
        && !appimage_path.is_empty()
    {
        return appimage_path;
    }
    std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// 串流冒烟测试：拉起外置 Moonlight
// ---------------------------------------------------------------------------

// Moonlight 路径的唯一来源是「控制端设置」页配置的 `data/data.json`，
// 解析逻辑在 `streaming::resolve_moonlight_path`（环境变量 / 硬编码候选 /
// exe 相对布局 / PATH 搜索等旧兜底已全部移除）。

// Sunshine 端口的唯一来源是对端发现服务（discovery 模块）：被控端不单独
// 配端口，发现服务直接下发其 `sunshine.conf` 的 GameStream 基口（`port`，
// 默认 48989；旧版对端下发 Web UI 地址由 `PeerSunshine::base_port` 兼容
// 反推）。

/// 给主机地址补上 Sunshine 端口。
///
/// Moonlight 的 `addNewHostManually()` 走 `QUrl::fromUserInput("moonlight://<host>:<port>")`，
/// 端口会被解析进 `NvAddress`；`ComputerSeeker::matchComputer()` 再拿
/// `NvAddress::toString()`（固定 `ip:port` 形式）和传入串比对。所以「带端口的 host」
/// 是它原生支持的写法，不需要改 Moonlight 源码。
///
/// 端口一律由对端发现服务下发，host 上显式写的端口后缀会被剥离、不生效。
/// 发现服务下发的是被控端 `sunshine.conf` 的 **GameStream 基口**（默认
/// 48989；2026-12-20 起不再下发 Web UI 地址让控制端 −1 反推，旧对端由
/// `PeerSunshine::base_port` 兼容）。Sunshine 其余端口全部由这个基数
/// 派生（HTTPS −5、Web UI +1、视频 +9、控制 +10、音频 +11、RTSP +21），
/// 两边只要有一处对不上，表现就是「ping 得通但 Moonlight 连不上」。查不到
/// 发现服务 = 对端未启动客户端，直接报错，不拿默认端口盲连。
/// 端口来源优先级（2026-12-24 用户拍板，状态全在内存）：
/// 1. **运行时内存态**（`runtime` 模块的调度器内存）——设备在线时每 5s 刷新
///    一次，最新值最多差 5 秒；在途时等它回来（≤4s）；
/// 2. 内存里没有（刚启动几秒 / 手输陌生 host）→ 退化现查一次发现服务，
///    查不到 = 对端未启动客户端，直接报错，不拿默认端口盲连。
///
/// 现查时顺便把结果写回内存，后续动作就都走快速路径了。
///
/// 返回值两元组：**(要连的地址, 用的哪种路由)**。
///
/// 2026-12-25 拍板：有物理直连地址就优先直连物理地址（绕过隧道），
/// 地址形态与隧道路径完全一样（`IP:端口`），只是 IP 换成本机所在局域网
/// 里的那个。没有物理地址才用虚拟 IP 走隧道。
async fn with_sunshine_port(
    app: &AppHandle,
    host: &str,
) -> Result<(String, RouteKind), String> {
    let ip = crate::easy_remote::discovery::split_host(host);
    let access = resolve_peer_state(app, &ip).await?;
    let kind = access.route_kind;
    let target = access.physical_ip.unwrap_or(ip);
    Ok((format!("{target}:{}", access.port), kind))
}

/// 动作路径（配对 / 进入桌面）解析对端状态：**端口 + 物理 IP + 凭据**。
/// 动作路径（配对 / 进入桌面）解析对端状态：**端口 + 物理 IP + 凭据**。
///
/// 只读**运行时内存态**（`runtime` 模块），不做现查兜底：
/// 1. **内存态已是终态** → 直接用（零等待）；
/// 2. **内存态是在途**（设备刚上线，首轮 discover 还没回，≤3s）→ 等在途
///    discover 的完成信号再读一次；等待上限 4s（兜底，防止信号丢失）；
/// 3. **内存里没这台设备** → 直接报错。设备要么不在线（路由表没它，调度器
///    不会为它 discover），要么刚启动几秒还没轮到——后者下一轮 5s 轮询
///    自然补上，不值得为它加现查路径。
///
/// 凭据（2026-12-25 拍板）：统一取本机唯一那套网络配置。**不做任何双路
/// 区分**——凭据不一致则组网都不可能成功，路由表在线 = 同网已证，配对
/// 路径不需要操心凭据验证。
///
/// 返回 `Err` 时文案就是给用户看的原因（未启动 / 未安装 / 无响应）。
pub(crate) async fn resolve_peer_state(
    app: &AppHandle,
    raw_host: &str,
) -> Result<PeerAccess, String> {
    let ip = crate::easy_remote::discovery::split_host(raw_host);
    if ip.is_empty() {
        return Err("主机地址为空".to_string());
    }

    // 在途就等它回来（轮询 + 唤醒双保险，避免「读完快照、还没注册等待者，
    // discover 就回来了」这种丢信号竞态）。
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(4);
    let snapshot = loop {
        match crate::easy_remote::runtime::snapshot(&ip) {
            Some(s) if s.in_flight => {
                if std::time::Instant::now() >= deadline {
                    return Err("设备状态未知，请稍后重试".to_string());
                }
                if let Some(notify) = crate::easy_remote::runtime::notify_handle(&ip) {
                    tokio::select! {
                        _ = notify.notified() => {}
                        // 兜底轮询：信号可能已经错过（notify_waiters 只唤醒
                        // 已注册的等待者）。
                        _ = tokio::time::sleep(std::time::Duration::from_millis(100)) => {}
                    }
                } else {
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                }
            }
            Some(s) => break s,
            None => {
                return Err("设备状态未知（尚未完成首轮探测），请稍后重试".to_string());
            }
        }
    };

    let (port, physical_ip, route_kind) = finish_state(snapshot)?;
    let creds = single_credentials(app).await.ok_or_else(|| {
        "本机没有可用的网络凭据，无法与被控端通信".to_string()
    })?;
    Ok(PeerAccess {
        port,
        physical_ip,
        creds,
        route_kind,
    })
}

/// 动作路径拿到的对端访问信息。
pub(crate) struct PeerAccess {
    /// 对端 Sunshine GameStream 基口。
    pub port: u16,
    /// 探测出的物理直连地址（探测成功才有）。
    pub physical_ip: Option<String>,
    /// Basic 认证凭据 `(网络名, 网络密钥)`——本机唯一那套网络配置。
    pub creds: (String, String),
    /// 本次实际使用的连接方式（有物理 IP 就是 Lan，否则按路由表 p2p/relay）。
    pub route_kind: RouteKind,
}

/// 动作路径实际使用的连接方式。
///
/// 2026-12-25 拍板：有物理直连地址就**优先直连物理地址**（绕过隧道），
/// 没有才走虚拟 IP 的隧道。物理 IP 由 TCP 探测确认可达（探测的是
/// Sunshine 基口），局域网内按应用放行的防火墙规则覆盖整个进程的端口。
///
/// 配对状态与地址**无关**：Moonlight 按服务端 UUID 索引主机记录与证书
/// （`computermanager.cpp:870` 的 `m_KnownHosts.value(uuid)`），用物理 IP
/// 连过去拿到的 serverinfo 里 uuid 不变，已配对设备不会因此变未配对。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RouteKind {
    /// 直连物理地址（局域网）。
    Lan,
    /// 走虚拟 IP 的 p2p 直连隧道。
    P2p,
    /// 走虚拟 IP 的中继隧道。
    Relay,
}

impl RouteKind {
    /// 给 Moonlight 的 `--route` 参数用的标识串。
    pub fn as_str(self) -> &'static str {
        match self {
            RouteKind::Lan => "lan",
            RouteKind::P2p => "p2p",
            RouteKind::Relay => "relay",
        }
    }
}

/// 取本机唯一的网络凭据。产品是单网络设计（被控端 `data.json` 的 `direct`
/// 只有一套网络名/密钥），所以恒为一套；0 套或 >1 套（理论不该发生）都
/// 返回 `None`，由调用方报错。
async fn single_credentials(app: &AppHandle) -> Option<(String, String)> {
    let creds = crate::easy_remote::collect_network_credentials(app).await;
    match creds.as_slice() {
        [(name, secret)] => Some((name.clone(), secret.clone())),
        _ => None,
    }
}

/// 把内存快照翻成动作路径要的结果：端口 + 物理 IP（探测结果）+ 路由类型。
fn finish_state(
    snapshot: crate::easy_remote::runtime::DeviceSnapshot,
) -> Result<(u16, Option<String>, RouteKind), String> {
    if !snapshot.port_state.is_usable() {
        return Err(snapshot.port_state.user_hint().to_string());
    }
    let port = snapshot.sunshine_port.ok_or_else(|| {
        "尚未获取到对端的 Sunshine 端口，正在确认设备状态…".to_string()
    })?;
    // 有物理直连地址 → 走 lan；没有 → 按路由表记的 p2p / relay。
    // 路由表里没记（设备刚出现、调度器还没写）时按 p2p 处理：虚拟 IP 直连
    // 是最常见的情形，而 relay 传错了 Moonlight 也只是少个提示信息。
    let route_kind = if snapshot.physical_ip.is_some() {
        RouteKind::Lan
    } else if snapshot.route.starts_with("relay") {
        RouteKind::Relay
    } else {
        RouteKind::P2p
    };
    Ok((port, snapshot.physical_ip.clone(), route_kind))
}

/// 拉起 Moonlight 的结果。
///
/// `ok=false` 有两种含义，靠 `reason` 区分：
/// - `spawn_failed`：进程根本没起来（路径不对、权限不足）；
/// - 其余：进程起来了，但在启动阶段就退出了（未配对 / 连不上 / 找不到应用）。
///
/// 不用 `Err` 传这些，是因为它们都不是「调用失败」，而是「串流没成」——
/// 前端要根据 `reason` 决定把按钮退回「配对」，还是只弹个提示。
#[derive(serde::Serialize)]
pub struct LaunchReport {
    /// 观察期内进程还活着（或已确认握手完成）= true，表示已经进入串流。
    pub ok: bool,
    /// `ok` / `not_paired` / `connect_timeout` / `app_not_found` /
    /// `quit_failed` / `init_failed` / `unknown`（启动失败但没给出分类）/
    /// `exited`（提前退出，但不是 Moonlight 报的启动失败，比如崩溃）。
    pub reason: String,
    /// 可直接展示给用户的原因（Moonlight 的原话，已本地化）。
    pub message: String,
    /// 实际执行的命令行，便于在提示里显示用的是哪个 Moonlight。
    pub command: String,
    /// 进程在观察期内退出时的退出码。
    pub exit_code: Option<i32>,
    /// 进入串流时 Moonlight 进程的 pid；只有 `ok=true` 才给。
    ///
    /// 前端拿它做两件事：把串流窗口激活到前台（`focus_moonlight`）、
    /// 关掉这次串流（`close_moonlight`），以及轮询进程是否还在
    /// （`moonlight_alive`）。已经退出的失败路径一律为 None——那种 pid
    /// 可能马上被系统复用，拿它去操作会打到别的进程。
    pub pid: Option<u32>,
}

/// 从 Moonlight 的 stderr 里取失败原因。
///
/// Moonlight 是 `/SUBSYSTEM:WINDOWS`，Qt/SDL 日志全部改道到文件，唯一能
/// 出来的就是它在 `headlessstream.cpp` 里显式写的那一行：
/// `STREAM_FAIL reason=<标签> text=<本地化原因>`。
fn parse_stream_fail(lines: &[String]) -> Option<(String, String)> {
    lines.iter().rev().find_map(|line| {
        let rest = line.trim().strip_prefix("STREAM_FAIL ")?;
        let reason = rest
            .split_whitespace()
            .find_map(|token| token.strip_prefix("reason="))
            .unwrap_or("unknown")
            .to_string();
        let text = rest
            .split("text=")
            .nth(1)
            .unwrap_or_default()
            .trim()
            .to_string();
        Some((reason, text))
    })
}

/// 这个失败原因是不是「网络连不上」这一类。
///
/// 只有这类失败才值得立刻重探物理链路（用户不该干等 60 秒复核周期）。
/// 其余失败（未配对、找不到应用、初始化失败、进程崩溃…）跟物理链路无关，
/// 重探没有意义。
///
/// 判定依据是 Moonlight 写的失败标签（`headlessstream.cpp` 的
/// `failureReasonTag`）：`connect_timeout` = 连不上主机。
fn is_network_failure(reason: &str) -> bool {
    matches!(reason, "connect_timeout")
}

/// 拉起 Moonlight 串流指定主机，用来验证隧道是否真的能串流。
///
/// 走 moonlight-qt 的 CLI：`moonlight stream <host> "<app>"`，并按控制端设置页
/// 的配置追加参数（只走命令行，不写 Moonlight 的配置文件）：
///
/// - 显示模式：恒传 `-display-mode fullscreen|borderless|windowed`
/// - 分辨率：恒传 `-resolution <宽>x<高>`（默认 1920x1080）
/// - 帧率：恒传 `-fps <值>`（默认 60，moonlight-qt 支持 10-480）
/// - 码率：>0 时传 `-bitrate <Kbps>`（moonlight-qt 支持 500-500000）；
///   为 0 时不传，Moonlight 会按分辨率与帧率自动计算默认码率
///   （`StreamingPreferences::getDefaultBitrate`，与前端展示的推荐值同源）
/// - HDR：`on` → `-hdr`；其余（含旧文件空串）→ `-no-hdr`
/// - 远程桌面鼠标：开 → `-absolute-mouse`；关 → `-no-absolute-mouse`
///
/// app 名必须是 Sunshine 里真实存在的应用名，缺省会一直等到 10 秒超时才失败。
///
/// 副作用提醒：目标地址若不在 Moonlight 已知的主机地址里，它会走
/// `addNewHostManually()`，把该主机的 `manualaddress` 改写成本次传入的地址
/// （配对关系按 UUID 合并，不会丢，但原来填的 DDNS 地址会被覆盖）。
#[tauri::command]
pub(crate) async fn launch_moonlight(
    handle: AppHandle,
    host: String,
    app: Option<String>,
) -> Result<LaunchReport, String> {
    let host = host.trim().to_string();
    if host.is_empty() {
        return Err("主机地址为空".to_string());
    }
    // 虚拟 IP（剥掉端口后缀）：runtime 的 key 用它。网络失败时要靠它触发
    // 立即重探，物理 IP 那边要换地址时也靠它回查内存态。
    let virtual_ip = crate::easy_remote::discovery::split_host(&host);
    // 被控端可能自定义了 Sunshine 端口：端口一律由对端发现服务下发
    // （Basic 认证凭据来自本机 core 的网络配置），查不到直接报错
    // （见 with_sunshine_port）。`handle` 是 Tauri 注入的 AppHandle，
    // 与调用方 invoke 传的 `app`（应用名）参数无关。
    //
    // `with_sunshine_port` 返回的地址已按「物理 IP 优先」选好：有物理直连
    // 地址就是局域网 IP（绕过隧道），否则是虚拟 IP。路由类型一并带回。
    let (host, route_kind) = with_sunshine_port(&handle, &host).await?;
    let app = app
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "Desktop".to_string());

    let cfg = streaming::load();
    let exe = streaming::resolve_moonlight_path()?;
    // 用 tokio 的 Command：下面要在等待期间 sleep 轮询，不能阻塞 runtime。
    // 注意不要设置 kill_on_drop —— 进入串流后本函数返回、Child 被 drop，
    // 进程必须继续活着。
    let mut command = tokio::process::Command::new(&exe);
    command.arg("stream").arg(&host).arg(&app);
    // 路由类型（2026-12-25 用户拍板）：恒传，告诉 Moonlight 这次走的是哪条路
    // （lan / p2p / relay）。moon 侧的参数解析由用户自己加。
    command.arg("--route").arg(route_kind.as_str());
    // 显示模式：控制端设置页配置，恒传让选项双向生效。
    command.arg("-display-mode").arg(match cfg.moonlight_display_mode.as_str() {
        "fullscreen" => "fullscreen",
        "borderless" => "borderless",
        _ => "windowed",
    });
    // 分辨率 / 帧率：控制端设置页配置，恒传（无空值态）。
    command.arg("-resolution").arg(cfg.moonlight_resolution.trim());
    command.arg("-fps").arg(cfg.moonlight_fps.to_string());
    // 码率（Kbps）：0 = 不传，Moonlight 按分辨率与帧率自动计算默认码率。
    if cfg.moonlight_bitrate > 0 {
        command.arg("-bitrate").arg(cfg.moonlight_bitrate.to_string());
    }
    // HDR：开关式（非 on 即 off），旧文件遗留的空串也按 off 处理。
    command.arg(if cfg.moonlight_hdr == "on" {
        "-hdr"
    } else {
        "-no-hdr"
    });
    // 远程桌面鼠标开关：控制端设置页配置，启动时作为 CLI 参数传入。
    command.arg(if cfg.moonlight_absolute_mouse {
        "-absolute-mouse"
    } else {
        "-no-absolute-mouse"
    });
    // 便携版（目录里有 portable.dat）把 cache/ 放 exe 同级目录，cwd 跟着 exe 走最稳。
    if let Some(dir) = exe.parent() {
        command.current_dir(dir);
    }
    let display = format!("{} stream {} \"{}\"", exe.display(), host, app);

    // stdout 丢掉：串流期间没人读，留着管道会写满把子进程卡住。
    // stderr 必须 piped：Moonlight 的失败原因只从这里出来（见 parse_stream_fail）。
    command
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped());

    let mut child = command
        .spawn()
        .map_err(|e| format!("启动 Moonlight 失败（{}）：{e}", exe.display()))?;

    // 串流期间前端要按 pid 把窗口拉到前台 / 关掉进程（见 moonwin.rs）。
    // 在这里取：Child 随后会被 drop，但 pid 一直是有效的。
    let child_pid = child.id();

    // 持续读 stderr：既防止管道写满，又把 STREAM_FAIL / STREAM_STARTING 行
    // 留下来给下面用。本函数返回后这个 task 继续跑到子进程退出或 stderr 关闭。
    let collected = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    // Moonlight 握手完成后会写 STREAM_STARTING，收到就不必再等满观察窗口。
    let started = Arc::new(std::sync::atomic::AtomicBool::new(false));
    if let Some(stderr) = child.stderr.take() {
        let sink = collected.clone();
        let started_flag = started.clone();
        // 进程退出时 stderr 管道 EOF，读循环自然结束 —— 这是「串流结束」最快的
        // 信号，直接推给前端（前端只靠轮询的话要等 2~10 秒）。payload 是 pid，
        // 前端拿它跟自己记的那个比对，避免误伤另一次串流。
        let exit_handle = handle.clone();
        let exit_pid = child_pid.unwrap_or(0);
        tokio::spawn(async move {
            use tokio::io::AsyncBufReadExt;
            let mut lines = tokio::io::BufReader::new(stderr).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if line.starts_with("STREAM_STARTING") {
                    started_flag.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                let mut guard = sink.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                // 只看开头几十行就够（失败原因一定在最前面），
                // 长期串流时也不会无限增长。
                if guard.len() < 64 {
                    guard.push(line);
                }
            }
            let _ = exit_handle.emit("moonlight://exited", exit_pid);
        });
    }

    // 观察窗口：Moonlight 的启动失败全都发生在开头（未配对约 0.3 秒、
    // 找不到应用 10 秒、连不上 3 秒）。这里等 6 秒 —— 三个数都在窗口内，
    // 所以失败能带着 STREAM_FAIL 的原因返回给前端，而不是「进程还活着就当成功」。
    // 正常串流不受影响：握手成功会写 STREAM_STARTING，下面一收到 started 就
    // break，实际 1~2 秒就返回。
    //
    // 「连不上 3 秒」是 moonlight 侧 CLI 的 COMPUTER_SEEK_TIMEOUT
    // （moonlight-v/app/cli/startstream.cpp）。它原来 30 秒，比这个窗口还长，
    // 结果端口填错时先被判定成功：按钮切成「显示桌面/关闭桌面」、屏幕上却
    // 一个窗口都没有（Session 还没创建，串流窗口自然没建），失败原因要等
    // 30 秒后才写进 stderr，那时本函数早已返回、没人再读。调窄窗口或调宽
    // 这个值之前，先看一眼两边的数字关系。
    const OBSERVE: std::time::Duration = std::time::Duration::from_secs(6);
    let deadline = tokio::time::Instant::now() + OBSERVE;
    let mut exit_status: Option<std::process::ExitStatus> = None;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                exit_status = Some(status);
                break;
            }
            Ok(None) => {}
            Err(e) => return Err(format!("等待 Moonlight 退出失败: {e}")),
        }
        if started.load(std::sync::atomic::Ordering::Relaxed) {
            // 握手已过，提前返回，不必等满观察窗口。
            break;
        }
        if tokio::time::Instant::now() >= deadline {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }

    let Some(status) = exit_status else {
        // 窗口内还活着：认为已经进入串流。Child 在这里 drop，tokio 不会 kill
        // 它（没设 kill_on_drop），进程继续跑。
        return Ok(LaunchReport {
            ok: true,
            reason: "ok".to_string(),
            message: String::new(),
            command: display,
            exit_code: None,
            pid: child_pid,
        });
    };

    let exit_code = status.code();
    let lines: Vec<String> = collected
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();

    if let Some((reason, text)) = parse_stream_fail(&lines) {
        // 网络类失败：让探测立刻到期重跑一次，别让用户干等 60 秒复核周期
        // 才知道物理链路是不是真的断了。**不动物理 IP 本身**——它的存废
        // 只由探测结果决定（可能是端口失效、Sunshine 没起等别的原因）。
        if is_network_failure(&reason) {
            crate::easy_remote::runtime::trigger_probe_now(&virtual_ip);
            log::warn!(
                "[launch] {virtual_ip} 串流失败（{reason}，路由={}）：已触发立即重探",
                route_kind.as_str()
            );
        }
        return Ok(LaunchReport {
            ok: false,
            reason,
            message: text,
            command: display,
            exit_code,
            pid: None,
        });
    }

    Ok(LaunchReport {
        ok: false,
        reason: "exited".to_string(),
        message: match exit_code {
            Some(code) => format!("Moonlight 在启动阶段退出（退出码 {code}），未给出原因"),
            None => "Moonlight 在启动阶段被终止，未给出原因".to_string(),
        },
        command: display,
        exit_code,
        pid: None,
    })
}

/// 把正在串流的 Moonlight 窗口激活到前台。
///
/// 设备详情页在串流中把「进入桌面」换成「显示桌面」：用户可能把远控窗口
/// 最小化了，或它被别的窗口盖住。窗口属于 `Moonlight.exe`，只能按 pid
/// 回到 Win32 找主窗口再 `ShowWindow` + `SetForegroundWindow`（见 moonwin.rs）。
#[tauri::command]
pub(crate) async fn focus_moonlight(pid: u32) -> Result<(), String> {
    moonwin::focus(pid)
}

/// 关掉这次串流：先 `WM_CLOSE` 让 Moonlight 自己收尾，2 秒还没退就强杀。
#[tauri::command]
pub(crate) async fn close_moonlight(pid: u32) -> Result<(), String> {
    moonwin::close(pid).await
}

/// Moonlight 进程是否还活着。
///
/// 前端每 2 秒轮询一次：用户直接在串流窗口里退出（或串流崩溃）时，
/// 页面上的「显示桌面 / 关闭桌面」要自动退回「进入桌面」。
#[tauri::command]
pub(crate) fn moonlight_alive(pid: u32) -> bool {
    moonwin::alive(pid)
}

/// 设备的运行时状态（供前端展示与动作路径提示）。
///
/// - `state`：端口状态，由调度器内存给出（每 5s 刷新）：`ok` / `not_running`
///   （装了没启动）/ `not_installed`（没装）/ `unreachable`（无响应）/
///   `in_flight`（首轮 discover 还没回来）。
/// - `physical_ip`：探测出的物理直连地址（设备详情页展示用）；没探到为 null。
///
/// 设备不在内存里（刚启动几秒 / 手输陌生 host）→ `state` 返回 `unknown`，
/// 等下一轮 5s 轮询自然补上。
#[derive(serde::Serialize)]
pub(crate) struct PeerRuntimeState {
    pub state: String,
    pub physical_ip: Option<String>,
}

#[tauri::command]
pub(crate) fn peer_runtime_state(host: String) -> PeerRuntimeState {
    let ip = crate::easy_remote::discovery::split_host(&host);
    match crate::easy_remote::runtime::snapshot(&ip) {
        Some(snapshot) if snapshot.in_flight => PeerRuntimeState {
            state: "in_flight".to_string(),
            physical_ip: snapshot.physical_ip,
        },
        Some(snapshot) => PeerRuntimeState {
            state: snapshot.port_state.as_str().to_string(),
            physical_ip: snapshot.physical_ip,
        },
        None => PeerRuntimeState {
            state: "unknown".to_string(),
            physical_ip: None,
        },
    }
}

/// 本机在配对时上报给对端的名字。用主机名，便于在 B 的已配对列表里认出来。
fn local_client_name() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "easy-remote".to_string())
}

/// 自动配对到对端设备。
///
/// `host` 是隧道里的虚拟 IP；端口由对端发现服务下发（对端未启动客户端则
/// 直接报错）。Web UI 请求全部走对端发现端口的代理，认证 = 网络名 / 网络密钥
/// （查发现服务时命中的那套），**不再有 Sunshine 账密**。内部流程见
/// `pairing::pair_host`：清残留会话 → `moonlight pair --pin` →
/// 轮询 `/api/pin` → 提交 PIN → 收掉 Moonlight 进程。
///
/// 前端拿到的是结构化结果而不是 `Result<()>`：配对失败有十几种原因
/// （没开的客户端、不在同一个网络、已配对、握手超时），需要把原因显示出来。
#[tauri::command]
pub(crate) async fn pair_device(
    handle: AppHandle,
    host: String,
    force_handshake: Option<bool>,
) -> Result<pairing::PairReport, String> {
    // 强制自研握手：前端「静默配对」测试按钮用；失败不回退到 moonlight 流程。
    let force_handshake = force_handshake == Some(true);
    pairing::pair_host(&handle, &host, &local_client_name(), force_handshake)
        .await
        .map_err(|e| format!("{e:#}"))
}

/// 设备详情页的「配对状态」：探测对端认不认本机证书。
///
/// 只读操作，不拉起 Moonlight 进程；探测超时 / 连不上时 `certain=false`。
#[tauri::command]
pub(crate) async fn check_pair_status(handle: AppHandle, host: String) -> Result<pairing::PairStatusReport, String> {
    pairing::pair_status(&handle, &host).await
}

/// 设备详情页的「本地配对状态」：只读本机 `Moonlight.ini`，不联网、不探测对端。
///
/// 「进入桌面」按钮显不显示由它决定：没有本机身份、或这台主机名下没有真证书
/// （空壳不算）→ 显示「配对」。它的误差只有一种：对端单方面抹掉了配对——
/// 那种情况由串流启动结果兜底，`launch_moonlight` 会返回 `not_paired`，
/// 前端据此把按钮退回去。
#[tauri::command]
pub(crate) async fn check_local_pair(host: String) -> Result<pairing::LocalPairStatus, String> {
    let exe = streaming::resolve_moonlight_path()?;
    tokio::task::spawn_blocking(move || pairing::local_pair_status(&exe, &host))
        .await
        .map_err(|e| format!("读取 Moonlight.ini 失败: {e}"))
}

/// 「删除设备」的本机清理：删 Moonlight.ini 里该地址的 `[hosts]` 配对记录
/// （含对端服务端证书），下次连它需要重新配对。
///
/// 直连模式与标准模式通用，前端传设备虚拟 IP（允许带端口后缀，内部剥掉）。
/// Moonlight 未配置或没有匹配记录时返回 0，不算失败。
#[tauri::command]
pub(crate) async fn forget_device(host: String) -> Result<usize, String> {
    let exe = streaming::resolve_moonlight_path()?;
    let ip = discovery::split_host(&host);
    tokio::task::spawn_blocking(move || pairing::forget_host_records(&exe, &ip))
        .await
        .map_err(|e| format!("清理任务失败: {e}"))?
        .map_err(|e| format!("{e:#}"))
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum UserTrayUpdate {
    Menu { show: String, quit: String },
    RunState { running: bool },
    Tooltip { tooltip: String },
}

#[tauri::command]
pub(crate) fn update_user_tray(update: UserTrayUpdate) -> Result<(), String> {
    // the user-session tray of the original client (linux_tray) did not come along: the panel has its own tray
    let _ = update;
    Err("The tray is managed by this GUI process".to_string())
}

#[tauri::command]
pub(crate) fn uses_user_tray() -> bool {
    false
}

