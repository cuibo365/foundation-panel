import { invoke } from '@tauri-apps/api/core'
import { Api, NetworkTypes } from 'easytier-frontend-lib'
import type { OperationOutcome, ManagementStatus } from './management_status'

type NetworkConfig = NetworkTypes.NetworkConfig
type ValidateConfigResponse = Api.ValidateConfigResponse
type ListNetworkInstanceIdResponse = Api.ListNetworkInstanceIdResponse
interface ServiceOptions {
  config_dir: string
  rpc_portal: string
  file_log_level: string
  file_log_dir: string
  config_server?: string
}

export type ServiceStatus = "Running" | "Stopped" | "NotInstalled"

export async function parseNetworkConfig(cfg: NetworkConfig) {
  return invoke<string>('parse_network_config', { cfg: NetworkTypes.toBackendNetworkConfig(cfg) })
}

export async function generateNetworkConfig(tomlConfig: string) {
  const config = await invoke<NetworkConfig>('generate_network_config', { tomlConfig })
  return NetworkTypes.normalizeNetworkConfig(config)
}

export async function runNetworkInstance(cfg: NetworkConfig, save: boolean) {
  const backendCfg = NetworkTypes.toBackendNetworkConfig(cfg)
  const outcome = await invoke<OperationOutcome>('run_network_instance', { cfg: backendCfg, save })
  // 顺手记一份「这次真正下发的完整配置」：登出会删实例，core 连
  // `data\easytier\<instance_id>.toml` 一起删掉，而重新登录只按 `data.json`
  // 那 7 个字段重建 —— 不存这一份，远程管理里设的子网代理（`proxy_cidrs`）、
  // listeners / mtu / 端口转发，下次登录就全被抹平。
  // 这是**唯一写入点**：登录、重连、远程管理里「保存并运行」都经过这里。
  try {
    await invoke('save_instance_base', {
      json: JSON.stringify({ version: 1, saved_at: Date.now(), config: backendCfg }),
    })
  }
  catch {
    // 快照只是缓存，写不了最坏退化成老行为（按表单重建），不能影响建网。
  }
  return outcome
}

/**
 * 读上次的配置快照（`data\instance-base.json`）。
 *
 * 没有 / 内容坏 / 后端还是老版本没有这条命令 → `null`，调用方按老行为重建。
 */
export async function loadInstanceBase(): Promise<NetworkConfig | null> {
  try {
    const raw = await invoke<string | null>('load_instance_base')
    if (!raw) {
      return null
    }
    const parsed = JSON.parse(raw) as { config?: unknown }
    if (!parsed || !parsed.config) {
      return null
    }
    return NetworkTypes.normalizeNetworkConfig(parsed.config as NetworkConfig)
  }
  catch {
    return null
  }
}

export async function getManagementStatus() {
  return invoke<ManagementStatus>('get_management_status')
}

export async function collectNetworkInfo(instanceId: string) {
  return await invoke<Api.CollectNetworkInfoResponse>('collect_network_info', { instanceId })
}

export async function getVpnPortalInfo(instanceId: string) {
  const info = await invoke<NetworkTypes.VpnPortalInfo | undefined>('get_vpn_portal_info', { instanceId })
  return info ? NetworkTypes.normalizeVpnPortalInfo(info) : undefined
}

export async function addVpnPortalClient(instanceId: string, client: { name: string, virtual_ip: string, groups: string[] }) {
  return invoke('patch_vpn_portal_clients', { instanceId, action: 'add', name: client.name, virtualIp: client.virtual_ip, groups: client.groups })
}

export async function removeVpnPortalClient(instanceId: string, name: string) {
  return invoke('patch_vpn_portal_clients', { instanceId, action: 'remove', name })
}

export async function clearVpnPortalClients(instanceId: string) {
  return invoke('patch_vpn_portal_clients', { instanceId, action: 'clear' })
}

export async function setLoggingLevel(level: string) {
  return await invoke('set_logging_level', { level })
}

/**
 * core 的日志目录（`{app}\logs\easytier`）。
 *
 * 注意不是 `get_log_dir_path`：那个返回客户端自己的 app_log_dir，两者不是同一个目录。
 */
export async function getCoreLogDirPath() {
  return await invoke<string>('get_core_log_dir_path')
}

export async function getEasytierVersion() {
  return await invoke<string>('easytier_version')
}

/** 本机主机名（COMPUTERNAME / HOSTNAME），登录页设备名留空时兜底。 */
export async function getLocalHostname() {
  return await invoke<string>('local_hostname')
}

export async function listNetworkInstanceIds() {
  return await invoke<ListNetworkInstanceIdResponse>('list_network_instance_ids')
}

export async function deleteNetworkInstance(instanceId: string) {
  return await invoke<OperationOutcome>('remove_network_instance', { instanceId })
}

export async function updateNetworkConfigState(instanceId: string, disabled: boolean) {
  return await invoke<OperationOutcome>('update_network_config_state', { instanceId, disabled })
}

export async function saveNetworkConfig(cfg: NetworkConfig) {
  return await invoke('save_network_config', { cfg: NetworkTypes.toBackendNetworkConfig(cfg) })
}

export async function validateConfig(cfg: NetworkConfig) {
  return await invoke<ValidateConfigResponse>('validate_config', { cfg: NetworkTypes.toBackendNetworkConfig(cfg) })
}

export async function getConfig(instanceId: string) {
  const config = await invoke<NetworkConfig>('get_config', { instanceId })
  return NetworkTypes.normalizeNetworkConfig(config)
}

export async function getNetworkMetas(instanceIds: string[]) {
  return await invoke<Api.GetNetworkMetasResponse>('get_network_metas', { instanceIds })
}

export async function initService(opts?: ServiceOptions) {
  return await invoke('init_service', { opts })
}

export async function setServiceStatus(enable: boolean) {
  return await invoke('set_service_status', { enable })
}

export async function getServiceStatus() {
  return await invoke<ServiceStatus>('get_service_status')
}

export async function initRpcConnection(isNormalMode: boolean, url?: string) {
  return await invoke('init_rpc_connection', { isNormalMode, url })
}

export async function isClientRunning() {
  return await invoke<boolean>('is_client_running')
}

export async function initWebClient(url?: string) {
  return await invoke('init_web_client', { url })
}

export async function isWebClientConnected() {
  return await invoke<boolean>('is_web_client_connected')
}

/** 拉起 Moonlight 的结果。 */
export interface LaunchReport {
  /** 观察期内进程还活着（或已确认握手完成）= 已进入串流。 */
  ok: boolean
  /**
   * `ok` / `not_paired` / `connect_timeout` / `app_not_found` / `quit_failed` /
   * `init_failed` / `unknown` / `exited`（提前退出但没给原因，比如崩溃）。
   * 前端据此决定把按钮退回「配对」，还是只弹提示。
   */
  reason: string
  /** 可直接展示给用户的原因（Moonlight 的原话，已本地化）。 */
  message: string
  /** 实际执行的命令行。 */
  command: string
  /** 进程在观察期内退出时的退出码。 */
  exit_code: number | null
  /**
   * 进入串流时 Moonlight 进程的 pid；只有 `ok=true` 才有值。
   *
   * 拿它调 `focusMoonlight` / `closeMoonlight` / `moonlightAlive`。
   * 失败路径恒为 `null`——已退出的 pid 可能被系统复用。
   */
  pid: number | null
}

/**
 * 拉起外置 Moonlight 串流某台主机（走 `moonlight stream <host> "<app>"`）。
 *
 * 后端会观察进程启动后的 6 秒：期间退出就带回失败原因（未配对约 0.3 秒
 * 就会返回），仍存活则认为是进入串流；Moonlight 握手完成后会立刻返回，
 * 不等满 6 秒。
 *
 * `app` 省略时后端用 `Desktop`——Sunshine 默认就带这个应用。
 * **这个函数不校验配对、也不会自动配对**，配对与否由调用方按按钮状态决定。
 */
export async function launchMoonlight(host: string, app?: string) {
  return await invoke<LaunchReport>('launch_moonlight', { host, app })
}

/**
 * 把正在串流的 Moonlight 窗口激活到前台（最小化的会还原）。
 *
 * 窗口属于 `Moonlight.exe`，只能由后端按 pid 找主窗口再 `SetForegroundWindow`。
 * 找不到窗口（比如用户刚刚关掉了）会抛错，调用方应顺手核对一次
 * `moonlightAlive` 再决定是提示还是把按钮退回「进入桌面」。
 */
export async function focusMoonlight(pid: number) {
  return await invoke<void>('focus_moonlight', { pid })
}

/**
 * 关掉这次串流：后端先让 Moonlight 自己关窗口，2 秒没退再强杀。
 * 进程本来就不在了也算成功（幂等），前端直接收回按钮状态即可。
 */
export async function closeMoonlight(pid: number) {
  return await invoke<void>('close_moonlight', { pid })
}

/** Moonlight 进程是否还活着（前端轮询用）。 */
export async function moonlightAlive(pid: number) {
  return await invoke<boolean>('moonlight_alive', { pid })
}

/** 本机 `Moonlight.ini` 里的配对记录（读文件得出，不联网）。 */
export interface LocalPairStatus {
  /** 本机身份 + 该主机有真证书。 */
  paired: boolean
  /** `[General]` 里有没有本机客户端证书/私钥。 */
  has_identity: boolean
  /** 这台主机的记录里有没有真证书（空壳不算）。 */
  host_cert: boolean
  /** 命中的 ini 路径；null = 本机还没有 Moonlight.ini。 */
  ini_path: string | null
}

/**
 * 读本机配对记录，毫秒级返回。
 *
 * 它是设备详情页按钮的唯一依据：`paired !== true` 就显示「配对」。
 * 盲区只有一个——对端单方面抹掉配对时本机仍认为已配对，那种情况由
 * `launchMoonlight` 返回 `reason === 'not_paired'` 兜底。
 */
export async function checkLocalPair(host: string) {
  return await invoke<LocalPairStatus>('check_local_pair', { host })
}

/**
 * 对端 Sunshine 的端口状态（后端调度器内存，每 5s 刷新一次）。
 *
 * - `ok`：Sunshine 在跑，端口可用；
 * - `not_running`：装了但没启动（被控端 svc 探活失败）；
 * - `not_installed`：没装 Sunshine；
 * - `unreachable`：设备无响应；
 * - `in_flight`：首轮 discover 还没回来（设备刚上线，≤3s）；
 * - `unknown`：后端内存里没这台设备（刚启动 / 手输陌生 host）。
 *
 * 前端在「配对 / 进入桌面」前用它给提示：`in_flight` 时显示「正在确认设备
 * 状态…」，其余非 ok 状态给出对应原因，避免用户干等。
 */
export type PeerPortState =
  | 'ok'
  | 'not_running'
  | 'not_installed'
  | 'unreachable'
  | 'in_flight'
  | 'unknown'

/**
 * `peer_runtime_state` 命令的返回：端口状态 + 探测出的物理直连地址。
 * `physical_ip` 只有探测成功才有值（设备详情页展示用）。
 */
export interface PeerRuntimeInfo {
  state: PeerPortState
  physical_ip: string | null
}

/** 端口状态 + 物理 IP 一起取（设备详情页展示轮询用）。 */
export async function peerRuntimeInfo(host: string): Promise<PeerRuntimeInfo> {
  try {
    return await invoke<PeerRuntimeInfo>('peer_runtime_state', { host })
  }
  catch {
    return { state: 'unknown', physical_ip: null }
  }
}

export async function peerPortState(host: string): Promise<PeerPortState> {
  return (await peerRuntimeInfo(host)).state
}

/**
 * 配对结果。失败时 `message` 已经是给人看的中文原因，直接展示即可；
 * `stage` 说明卡在哪一步（`check` / `pending` / `submit` / `auth`），便于排查。
 */
export interface PairReport {
  ok: boolean
  /** 本来就配过，后端没有拉起 Moonlight 进程。 */
  already_paired: boolean
  stage: string
  message: string
  /** 对端代理拒绝了网络凭据（401/403）＝两台设备不在同一个网络；前端只弹提示。 */
  creds_rejected: boolean
  pin: string
  pairing_id: string
  elapsed_ms: number
}

/**
 * 配对到对端设备（隧道虚拟 IP），成功后由调用方拉起 Moonlight 进入桌面。
 *
 * 后端流程：先拿本机证书探测对端——已配对直接返回（`already_paired=true`，
 * 全程不拉任何进程）；未配对时按 `forceHandshake` 选择路径：
 * - `forceHandshake=true`：走自研握手（NvHTTP 协议实现），不拉 Moonlight
 *   进程，失败不回退——「进入桌面」按钮固定用这条路径；
 * - `forceHandshake=false`：先试自研握手，失败回退 `moonlight pair`（会闪现窗口）。
 *
 * Web UI 请求全部走对端发现端口的代理，认证 = 网络名 / 网络密钥；
 * **没有 Sunshine 账密参与**（2026-12-18 改版）。配对报 `creds_rejected`
 * （网络凭据被拒）时前端只弹提示。
 */
export async function pairDevice(host: string, forceHandshake?: boolean) {
  return await invoke<PairReport>('pair_device', {
    host,
    forceHandshake,
  })
}

/** 本机实例路由表里的一个对端。 */
export interface ClientPeer {
  virtual_ip: string
  hostname: string
  /** `p2p`（一跳直连）或 `relay(N)`（经 N 跳中继），与 easytier-cli 同口径。 */
  route: string
  /** 默认连接的隧道协议（tcp / udp / …）；拿不到时为空串。 */
  protocol: string
  /** 毫秒；直连是连接 RTT，中继是路径延迟。拿不到时为 null。 */
  latency_ms: number | null
  /** 数据面是否可通：p2p 恒 true；relay 路由时表示沿途中继（初始节点）未禁数据转发。 */
  relay_ok: boolean
  /** 对端上报的 EasyTier 版本（route.version），如 "2.6.4" 或 "2.6.4-8428a89d"；拿不到时为空串。 */
  version: string
  /** 对端 peer id（路由条目里的 peer_id）。 */
  peer_id: number
  /**
   * 探测出的物理直连地址（局域网 IPv4）；没探到为 null。
   *
   * 跟着设备数据一起走，详情页直接读设备条目——不另建组件级状态，
   * 也就不会出现「上一台设备的 IP 显示在当前设备上」的串台。
   */
  physical_ip: string | null
  /**
   * 上一轮 discover 的终态：ok / not_running / not_installed / unreachable
   * （还没探过也是 unreachable）。PC 设备的「在线」判定就看它（在线 =
   * discover Ok）；移动端没有发现服务，不读这个字段。
   */
  port_state: string
}

/**
 * 当前实例路由表里可达的对端，用来判断设备列表里的「已连接」。
 *
 * 没套用配置、RPC 还没连上、实例还在启动时后端会报错，调用方按「都未连接」处理。
 */
export async function listClientPeers(instanceId: string) {
  return await invoke<ClientPeer[]>('client_peers', { instanceId })
}

/**
 * 删除设备（标准模式）：调服务端 `DELETE /api/devices/{device_id}` 真删档案。
 * 返回服务端是否真的删了（false = 档案本来就不存在，调用方无需报错）。
 * 在线设备下一轮 sync 会重新注册回来——删除的意义是清理离线残留。
 */
export async function deleteRemoteDevice(deviceId: string) {
  return await invoke<boolean>('client_delete_device', { deviceId })
}

/**
 * 删除设备的本机清理：删 Moonlight.ini 里该地址的 `[hosts]` 配对记录
 * （含对端服务端证书），下次连它需要重新配对。
 * 返回删除的条目数：0 表示本来就没有记录（没配过对 / ini 不存在），不算失败。
 */
export async function forgetStreamingHost(host: string) {
  return await invoke<number>('forget_device', { host })
}

/** 「控制端设置」配置。Rust 侧唯一落盘位置：`<exe 同级>\data\data.json`。
 *  2026-12-21 起 Sunshine 相关字段（webui_url / flavor / 账密）退役：
 *  被控端设置走 svc 回环分支（127.0.0.1:48979），对端信息由发现响应直发。 */
export interface StreamingConfig {
  /** Moonlight 路径，只认 Moonlight.exe 完整路径（空 = 未安装）。 */
  moonlight_dir: string
  /** 显示模式：fullscreen（全屏）/ borderless（无边框窗口）/ windowed（窗口化）。 */
  moonlight_display_mode: 'fullscreen' | 'borderless' | 'windowed'
  /** 分辨率，形如 1920x1080。默认 1080p，恒传。 */
  moonlight_resolution: string
  /** 帧率（10-480）。默认 60，恒传。 */
  moonlight_fps: number
  /** 码率 Kbps（500-500000）；0 = 由 Moonlight 自动计算（同 getDefaultBitrate 推荐算法）。UI 以 Mbps 展示（streaming.vue bitrateMbps 换算）。 */
  moonlight_bitrate: number
  /** HDR：on / off（UI 用开关，默认 off；旧文件遗留空串按 off 处理）。 */
  moonlight_hdr: 'on' | 'off'
  /** 远程桌面优化鼠标（默认开）。启动串流时以 `-absolute-mouse|-no-absolute-mouse` 传入。 */
  moonlight_absolute_mouse: boolean
}

export async function getStreamingConfig() {
  return await invoke<StreamingConfig>('get_streaming_config')
}

export async function saveStreamingConfig(config: StreamingConfig) {
  return await invoke('set_streaming_config', { config })
}

/** 直连模式组网参数（Rust 侧同名结构，存 data.json 的 `direct` 子对象）。 */
export interface DirectConfig {
  /** 共享节点完整地址（含协议，如 tcp://1.2.3.4:11010），用户完整输入。 */
  node: string
  /** 网络名：同一组客户端必须一致。 */
  network_name: string
  /** 网络密钥：同一组客户端必须一致。 */
  network_secret: string
  /** 本机虚拟 IP（完整 IPv4，不含前缀），TOML 里固定拼 /24。 */
  virtual_ip: string
  /** 设备名（登录时填，留空为主机名），下发给 core 作为 hostname。老配置缺省为空串。 */
  device_name: string
  /** 稳定实例 id：缺失时 core 会当场造新 uuid，每次套用都会多出一个实例。 */
  instance_id: string
  /**
   * 是否已登录。直连没有服务端，登录态全靠这个本地标记：登录成功 true、
   * 退出登录 false。**与配置同存 data.json**，卸载/重装不会出现「标记在、
   * 配置没了」的脏态。字段缺省（老文件）按 false 处理。
   */
  session_active: boolean
}

export async function getDirectConfig(): Promise<DirectConfig> {
  return await invoke<DirectConfig>('get_direct_config')
}

export async function setDirectConfig(config: DirectConfig) {
  return await invoke('set_direct_config', { config })
}

/* ------------------------------------------------------------------
 * panel 自身（Rust 进程）日志查看
 *
 * 后端 logger.rs 是内存环形缓冲（最多 10000 条），同时落盘到
 * `%LOCALAPPDATA%/Sunshine GUI/logs/panel.log`（5MB 滚动）。
 * 这里调的是内存副本，不走文件——所以重启后历史日志就没了，
 * 要看跨启动的历史得直接打开那个 panel.log 文件。
 * ------------------------------------------------------------------ */

/** 一条 panel 日志，字段对齐后端 `LogEntry`。 */
export interface PanelLogEntry {
  /** 固定 "panel"，预留多进程来源扩展。 */
  source: string
  /** 形如 "2026-12-23 11:35:12.123"。 */
  timestamp: string
  /** error / warn / info / debug / trace。 */
  level: string
  message: string
  target?: string
  file?: string
  line?: number
}

/** 拉取 panel 当前内存里的全部日志（最多 10000 条，按时间正序）。 */
export async function getPanelLogs(): Promise<PanelLogEntry[]> {
  return await invoke<PanelLogEntry[]>('get_all_logs')
}

/** 清空 panel 内存日志缓冲和落盘文件。 */
export async function clearPanelLogs(): Promise<void> {
  return await invoke('clear_logs')
}

/* ------------------------------------------------------------------
 * panel 日志级别（desktop-settings.json 的 logLevel 字段）
 *
 * 后端 DesktopSettings 是 camelCase，save_desktop_settings 是整对象回写——
 * 改级别必须先 get 出当前全部字段、只覆盖 logLevel、再整体 save，
 * 否则其它字段（autoStart / clipboardSyncEnabled 等）会被默认值覆盖。
 * ------------------------------------------------------------------ */

/**
 * 只取我们用到的字段。后端 DesktopSettings 字段很多，全量声明会拖慢迭代，
 * 但 save 时必须把读到的原样带回去（见上面注释）。
 */
export interface DesktopSettings {
  logLevel: string
  [key: string]: unknown
}

/** 读出当前 desktop-settings（含 logLevel）。 */
export async function getDesktopSettings(): Promise<DesktopSettings> {
  return await invoke<DesktopSettings>('get_desktop_settings')
}

/**
 * 整对象回写 desktop-settings。
 * 调用方应该先 get、改完字段再 save，不要自己造一个新对象。
 */
export async function saveDesktopSettings(settings: DesktopSettings): Promise<void> {
  await invoke('save_desktop_settings', { settings })
}
