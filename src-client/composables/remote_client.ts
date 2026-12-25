import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { NetworkTypes, Utils } from 'easytier-frontend-lib'
import { useToast } from 'primevue'
import { onMounted, ref } from 'vue'
import { useRouter, type Router } from 'vue-router'
import { generateNetworkConfig, deleteNetworkInstance, listClientPeers, listNetworkInstanceIds, runNetworkInstance, getDirectConfig, setDirectConfig, deleteRemoteDevice, forgetStreamingHost, loadInstanceBase, validateConfig } from '~/composables/backend'
import type { DirectConfig } from '~/composables/backend'

/**
 * 服务端账号 / 设备列表的前端状态。
 *
 * 真正的登录、配置同步、设备列表拉取都在 Rust 侧（`src-tauri/src/client`），
 * 这里只做缓存与界面入口。状态放在模块作用域而不是 `useRemoteClient()` 内部，
 * 这样「网络管理」和「我的设备」两个页面看到的是同一份数据，切页不会闪空。
 *
 * 配置跟随策略：60 秒轮询和「刷新配置」都只看 etag —— 服务端配置变了就重建网络，
 * 没变就什么都不做。登录成功、或冷启动时本地令牌还有效，也会自动建一次
 * （见 `autoApplyRemoteNetwork`）。
 *
 * 直连（去中心化）模式见下方「登录模式与直连配置」一节：不走注册表，
 * 设备列表从本机路由表合成，本文件大部分导出对两种模式同样适用。
 */

export interface ClientSnapshot {
  logged_in: boolean
  username: string
  server_url: string
  device_id: string
  /** 令牌过期时间（unix 秒），0 表示没登录过。Rust 侧判定登录只看 token 非空，所以这里自己比时间。 */
  token_expires_at: number
  virtual_ip: string
  etag: string
  last_error: string
  toml: string
  device_name: string
}

export interface RemoteDevice {
  device_id: string
  name: string
  platform: string
  virtual_ip: string
  is_self: boolean
  /** 对端的 EasyTier 版本（2.6.4 及其带构建后缀的版本 = 移动设备，其余 = PC）。详情「EasyTier版本」用。 */
  version?: string
  /** 对端 peer id。详情「设备 ID」用它显示（device_id 在直连下就是虚拟 IP）。 */
  peer_id?: number
  /**
   * 物理直连地址（局域网 IPv4），探测成功才有值。
   *
   * 2026-12-25：物理 IP 随设备数据一起存，**不再由详情页单独轮询维护**——
   * 组件复用（Vue Router 同一路由换 params 不重新挂载）会让组件级的裸 ref
   * 残留上一台设备的值，显示成「物理 IP 串到别的设备上」。跟着设备条目走
   * 就没这个问题，顺带省掉详情页那个 5s 轮询。
   */
  physical_ip?: string | null
  /**
   * 上一轮 discover 的终态（ok / not_running / not_installed / unreachable）。
   * PC 设备的「在线」判定用（在线 = discover Ok）。落盘名册里没有这个字段，
   * 首轮轮询更新前视为离线。
   */
  port_state?: string
}

/** `client_refresh` 的返回。`changed=false` 表示服务端配置没变，前端什么都不做。 */
interface RefreshResult {
  changed: boolean
  snapshot: ClientSnapshot
}

/** 只用到 `add`，避免把 primevue 的完整类型拖进来。 */
interface ToastLike {
  add(options: {
    severity: string
    summary: string
    detail?: string
    life?: number
  }): void
}

const clientState = ref<ClientSnapshot | null>(null)
const remoteDevices = ref<RemoteDevice[]>([])
const devicesLoading = ref(false)
const devicesError = ref('')
/**
 * 设备列表是否已经从服务端拿到过至少一次。
 *
 * 登录后到首次列表返回之间是「真空期」：此刻 `remoteDevices` 为空不代表
 * 真没有设备。依赖这个标记的 UI（如侧边栏子菜单）在真空期不该做
 * 「没有设备」的结论，也不能提前跳转兜底页面。
 */
const devicesLoaded = ref(false)
const applyingNetwork = ref(false)
/** 「刷新配置」按钮的转圈状态。配置没变时界面只用这个给反馈，不弹 toast。 */
const configRefreshing = ref(false)

// ---------------------------------------------------------------------------
// 登录模式与直连（去中心化）配置
//
// 现在只有 direct 一种（`loginMode` 恒为 'direct'）：凭据即 EasyTier 网络名/密钥，
// 没有服务端参与，组网配置本地构造（buildDirectNetworkConfig），设备列表从本机
// 路由表合成。registry（标准模式）的相关代码**已废弃、不再维护（2026-12-18 定）**，
// 留着只为少改页面模板；涉及 registry 分支的字段与函数一律不要更新或引用。
//
// 直连的持久化**只有一份**：`data.json` 的 `direct` 子对象（Rust 侧
// get/set_direct_config）。表单值、网络密钥、会话标记（`session_active`）全在里面，
// 登出只把 `session_active` 置 false、保留其余字段供登录页预填。
//
// 这里**一个 localStorage 都不用**（2026-12-07 定）。历史坑：早期把「网络密钥」
// 和「会话标记」放 localStorage（想让密钥不进 data.json），配置却在 data.json；
// 而手动卸载只删 `{app}`、不删 WebView2 的用户数据目录
// （`%LOCALAPPDATA%\<identifier>\EBWebView`），于是重装后出现「显示已登录、
// 但没有任何组网配置」的脏态 —— 标记还在、配置没了，而且没有任何代码会把
// 这种不一致收拾掉，用户连登录页都进不去。
// 现在两样东西同存一份文件、同生共死：卸载即干净。老环境残留由
// [`purgeLegacyLocalStorage`] 在启动时直接删掉（**不迁移**，2026-12-07 定：
// 老版本升上来重登一次即可，不做迁移逻辑，少一段一次性代码）。
//
// 网络密钥进 data.json 没有安全损失：core 本来就会把**完整实例配置（含
// network_secret）**写进 `{app}\data\easytier\<instance_id>.toml`
// （`process_rpc.rs` 的 RunNetworkInstance），同机同用户三处都能读到。
// ---------------------------------------------------------------------------

export type LoginMode = 'registry' | 'direct'

/**
 * 老版本遗留在 localStorage 的 3 个 key。**只删一次**，不读、不迁移。
 * 之后整个项目不再碰 localStorage。
 */
const LEGACY_SESSION_KEY = 'easy_remote_direct_session'
const LEGACY_SECRET_KEY = 'easy_remote_direct_secret'
const LEGACY_ROSTER_KEY = 'easy_remote_direct_roster'

/** 直连模式组网参数（结构定义与 Rust `client::DirectConfig` 对应，见 backend.ts）。 */
export type { DirectConfig }

/**
 * 登录模式：现在**恒为 `direct`**。
 *
 * 双模式时代的切换入口、`easy_remote_login_mode` 这个 localStorage 记忆都已删除，
 * 登录页固定是直连表单。保留 ref 是为了让侧边栏 / 首页 / 设备详情页那些
 * `loginMode === 'direct'` 的分支照常工作（它们本来就走 direct 这一支）；
 * 不要再写回持久化，也不要有任何地方给它赋 'registry'。
 */
export const loginMode = ref<LoginMode>('direct')

/**
 * 直连的全部持久值：表单四个字段 + 稳定实例 id + 会话标记 + 网络密钥。
 * 只来自 `data.json` 的 `direct`，不再有第二份。
 */
export const directConfig = ref<DirectConfig | null>(null)

/**
 * 配置字段是否够用（缺一项就算「没有配置」）。
 *
 * `network_secret` 不参与判定：「有配置但没密钥」的表现应该是登录页让你补输，
 * 不是当作全新安装。密钥是否为空由 Rust 侧 `client_state.logged_in` 把关。
 */
function directConfigComplete(cfg: DirectConfig | null): cfg is DirectConfig {
  return !!cfg && !!cfg.node && !!cfg.network_name && !!cfg.virtual_ip && !!cfg.instance_id
}

/**
 * 把老版本留在 localStorage 的 3 个 key 删掉（**不迁移**）。
 *
 * 老环境（会话标记/密钥在 WebView 存储里）升上来后要重新登录一次；这段只是
 * 顺手清理残留 —— 密钥明文躺在 `EBWebView` 里没人会再读它，留着不如删掉。
 * 删不掉（存储被禁用等）也不影响任何逻辑：已经没有任何代码读这些 key。
 */
function purgeLegacyLocalStorage() {
  try {
    localStorage.removeItem(LEGACY_SESSION_KEY)
    localStorage.removeItem(LEGACY_SECRET_KEY)
    localStorage.removeItem(LEGACY_ROSTER_KEY)
  }
  catch {
    // localStorage 不可用：本来就没东西可删。
  }
}

// 模块加载即从 data.json 水合一次：登录页预填、冷启动自动建网、路由守卫都依赖它。
const directConfigReady = (async () => {
  purgeLegacyLocalStorage()
  let raw: DirectConfig | null = null
  try {
    raw = await getDirectConfig()
  }
  catch {
    // 非 Tauri 环境 / 读取失败：当没有配置。
    raw = null
  }
  directConfig.value = raw
})()

/**
 * 持久化直连配置（先同步内存 ref 再落盘，写的是含密钥的完整版本）。
 *
 * 调用方决定 `session_active`：登录成功传 true，退出登录传 false
 * （见 [`applyDirectNetwork`] 与 [`logoutClient`]）。
 */
export async function saveDirectConfig(cfg: DirectConfig) {
  directConfig.value = cfg
  await setDirectConfig(cfg)
}

/** 供外部预填表单读取；与 `directConfig` ref 同源（等待水合完成）。 */
export async function loadDirectConfig(): Promise<DirectConfig | null> {
  await directConfigReady
  return directConfig.value
}

/**
 * 直连会话是否有效：`session_active` 为真**且**配置字段齐全。
 *
 * 真相源是 `data.json`（Rust 侧 `client_state.logged_in` 用同一套判据，
 * 另外还要求密钥非空）。这里同步读缓存 —— 冷启动的调用方必须先
 * `await directSessionReady()`，否则配置还没水合完会被误判成没登录。
 */
export function isDirectSessionActive(): boolean {
  const cfg = directConfig.value
  return loginMode.value === 'direct'
    && directConfigComplete(cfg)
    && cfg.session_active
    && !!cfg.network_secret
}

/** 等 data.json 水合完成后判会话（路由守卫 / 登录页用）。 */
export async function directSessionReady(): Promise<boolean> {
  await directConfigReady
  return isDirectSessionActive()
}

/** 直连网络实例是否已在跑（决定设备轮询是否工作）。 */
const directActive = ref(false)

/**
 * 直连模式的本地会话名册：见过的设备一直保留，只有手动删除才移除。
 *
 * p2p 连接会周期性抖动（NAT 映射老化 → 断开 → 重新打洞，数秒间隙里对端
 * 掉出路由表）。列表不直接等于当前路由表投影：掉出路由表的设备保留条目、
 * 显示离线（peerDetails 里没有它的路由，isDeviceOnline 自然为 false），
 * 抖动期间只是圆点短暂变灰。设备不会因超时自动消失，避免手机休眠一会儿
 * 就被清掉名册。
 *
 * **落盘，但不把「缓存」当「在线」**（2026-12-11 起）：条目本身持久化到
 * `<exe 同级>\data\devices.json`（Rust 侧 `devices.rs`），冷启动先铺一份全离线
 * 的列表，等首轮路由表轮询把在线的改回来；在线与否始终只看 `peerDetails`
 * （`isDeviceOnline`），跟名册文件无关。这样既不会「关掉再打开设备全没了」，
 * 也不会「实例都没了界面还挂着一排在线的」。
 *
 * 早期写 localStorage 的那版（2026-12-07 前）是纯内存化的起因：缓存与真实在线
 * 混在一起确实误导，所以那次改成纯内存；现在把「持久化」与「在线判定」拆开，
 * 两者并不矛盾。
 */
const directRoster = new Map<string, RemoteDevice>()

/** 是否已经从 `devices.json` 铺过一次离线名册（进入 / 退出直连时重置）。 */
let rosterHydrated = false

/**
 * `data\devices.json` 的一行，字段与 Rust 侧 `devices::CachedDevice` 对齐。
 *
 * 名册只是**设备身份与展示信息**的落盘快照：端口状态、局域网候选、探测结果
 * 这些运行时状态都在后端内存里（每 5s 刷新），不随名册下发。
 */
interface CachedDeviceRow {
  hostname: string
  virtual_ip: string
  version: string
  last_seen_at: number
}

/**
 * 读落盘的设备名册。
 *
 * 读失败（文件不存在、被占用、后端还是老版本没有这条命令）一律当空名册 ——
 * 名册只负责让冷启动的列表好看一点，不能因为它挡住设备列表本身。
 */
async function loadDeviceRoster(): Promise<CachedDeviceRow[]> {
  try {
    return await invoke<CachedDeviceRow[]>('load_device_roster')
  }
  catch {
    return []
  }
}

/** 删除设备时同步清掉名册条目。失败不提示：名册是缓存，最坏情况是下次又显示成离线。 */
async function forgetDeviceRoster(virtualIp: string) {
  try {
    await invoke('remove_device_roster', { virtualIp })
  }
  catch {
    // 忽略。
  }
}

/** crypto.randomUUID 的兜底：非安全上下文里它可能不存在。 */
export function genUuid(): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return crypto.randomUUID()
  }
  return 'xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx'.replace(/[xy]/g, (c) => {
    const r = Math.trunc(Math.random() * 16)
    return (c === 'x' ? r : ((r & 0x3) | 0x8)).toString(16)
  })
}

/**
 * 直连建网时写死的字段（等价旧 TOML 模板）。
 *
 * **只在没有上次快照时使用**：一旦 `data\instance-base.json` 存在，就以快照为底
 * （见 [`buildDirectNetworkConfig`]）。否则这些值会硬盖上去，用户在网络调试里改过的
 * `mtu` / `listeners` / 端口转发，登录时会被还原成默认值。
 */
const DIRECT_DEFAULTS = {
  dhcp: false,
  network_length: 24,
  networking_method: NetworkTypes.NetworkingMethod.Manual,
  listener_urls: ['udp://0.0.0.0:12010'],
  mtu: 1380,
  latency_first: false,
  disable_relay_data: true,
  // 关掉 UPnP / NAT-PMP 端口映射（2026-12-07 用户要求）。实测两端都是
  // 「igd 发现 SSDP 无应答 + nat-pmp 网关不响应」：映射从未成功过，但每个
  // 打洞 socket 都要白等 1 秒（igd 1s + nat-pmp 1s）并刷两条 WARN。
  // 而且映射对象只是打洞用的临时 socket（租约 300 秒），不是主监听 12010 —
  // 对连通性没有贡献，STUN 拿到的公网端点已经能直接打洞。
  disable_upnp: true,
  // 转发其他设备的**控制面** RPC 包（打洞协调要用）。与 disable_relay_data
  // 不冲突：那条禁数据面，这条放控制面。默认开启，与 Rust 侧 render_toml 一致。
  relay_all_peer_rpc: true,
  enable_private_mode: true,
  no_tun: false,
  // TOML 的 enable_encryption = true
  disable_encryption: false,
  // 与注册表模式同款（render_toml 里的临时实验开关），两边行为保持一致。
  disable_tcp_hole_punching: true,
  // 默认开启 QUIC 代理（2026-12-18 用户要求）：TCP 流量经 QUIC 隧道转发。
  // 仅首次建网（无 instance-base.json 快照）生效，之后以快照为准。
  enable_quic_proxy: true,
} as const

/**
 * 表单（`data.json` 的 `direct`）真正管的那几项。
 *
 * **合并时只有它们覆盖旧配置**，其余字段（`proxy_cidrs`、`listeners`、
 * `port_forwards`、各种 flags）一律保留快照里的值 —— 那些字段表单没有入口，
 * 用户只能在「网络调试 / 远程管理」里改。新增表单字段时必须加到这里。
 */
function directFormFields(cfg: DirectConfig) {
  return {
    instance_id: cfg.instance_id,
    // 直连恒为固定 IP：快照里万一被改成 dhcp，这里也必须压回来，否则虚拟 IP 失效。
    dhcp: false,
    // TOML 里写的是 `ipv4 = "<ip>/24"`，结构化配置拆成 IP + 前缀长度两个字段
    // （core 侧 api_input.rs 会重新拼成 `{ip}/{len}`）。
    virtual_ipv4: cfg.virtual_ip.trim(),
    network_length: 24,
    // 设备名（登录时填，留空为主机名）：下发给 core 作为 hostname，对端路由表
    // 里显示的就是它。normalizeNetworkConfig 会保留这个字段。
    hostname: cfg.device_name,
    network_name: cfg.network_name,
    network_secret: cfg.network_secret,
    // 手工指定对端，等价于 TOML 的 `[[peer]] uri`。
    networking_method: NetworkTypes.NetworkingMethod.Manual,
    peer_urls: [cfg.node.trim()],
  }
}

/**
 * 由直连表单构造 `NetworkConfig`。
 *
 * core 的 `RunNetworkInstance` 只收结构化配置，**没有**「TOML 文本 → 配置」的 RPC
 * （客户端也不链接 easytier 库，拿不到 TomlConfigLoader），所以这里直接拼消息，
 * 不再经由 TOML 中转。
 *
 * `base` 是「上次真正下发的完整配置」（`data\instance-base.json`，由
 * `runNetworkInstance` 每次成功时写入）。退出登录会把 core 的
 * `data\easytier\<instance_id>.toml` 一起删掉，而 `data.json` 只存表单那 7 项 ——
 * 子网代理这类只在「远程管理」里配过的字段，只能靠这份快照活过重登。
 *
 * 字段与旧 TOML 版一一对应，两处差异都不影响行为：
 * - `default_protocol`：proto 的 `NetworkConfig` 没暴露这个字段（只有 TOML 有），
 *   core 会用默认值 `"tcp"`。它只参与「连对端时 listener 的优先级排序」
 *   （direct/mod.rs 里 default=3、udp=2、其它=1），而本机与共享节点都只监听
 *   udp（`listener_urls` 里只有 udp://），所以实际仍走 udp。
 * - `instance_name`：同样没暴露，core 自己取机器名/实例 id 显示。
 *
 * `hostname` 也省略，与 TOML 版一致（core 自己取机器名）。
 */
export function buildDirectNetworkConfig(
  cfg: DirectConfig,
  base?: NetworkTypes.NetworkConfig,
): NetworkTypes.NetworkConfig {
  // 有快照就以它为底：写死值一个都不掺，否则会盖掉用户在远程管理里的改动。
  const partial = { ...(base ?? DIRECT_DEFAULTS), ...directFormFields(cfg) }
  // 表单只填了部分字段，repeated 字段（proxy_cidrs 等）缺省。normalize 内部走
  // 一次 proto 的 fromJson，把缺失项补成空数组，避免下游拿到 undefined。
  return NetworkTypes.normalizeNetworkConfig(partial as unknown as NetworkTypes.NetworkConfig)
}

let directApplyInFlight: Promise<boolean> | null = null

/**
 * 登录互斥：停掉本机所有不属于当前模式的实例。
 *
 * 标准模式与直连模式各自只允许一个实例（id 分别为服务端下发的 device_id /
 * 直连配置里的稳定 uuid）。两条建网路径互不知晓，切模式不登出会留下对方的
 * 实例（两个 TUN、两套路由），这里在建网前兜底清理。
 *
 * `keepId` 是本次要保留的实例 id。**空串一律不动**：早期调用方在拿到空的
 * device_id 时会传空串进来，语义就变成了「停掉所有实例」，连带把另一个模式的
 * 实例删掉（实测会把刚恢复的直连实例搞没）。宁可留着多余实例，也不能误删正在用的。
 */
async function stopForeignInstances(keepId: string, ids: string[]) {
  if (!keepId.trim()) {
    return
  }
  for (const id of ids) {
    if (id !== keepId) {
      try {
        await deleteNetworkInstance(id)
      }
      catch {
        // 实例可能恰好自己退了，忽略；不阻断本模式的建网。
      }
    }
  }
}

/**
 * 落一个直连网络实例（登录按钮与冷启动恢复共用）。
 *
 * 幂等：实例已在跑就直接视为成功（dev 热更新/重复登录不重建）。
 *
 * 会话标记不由这里置位 —— 它是 `data.json` 里的 `direct.session_active`，
 * 由调用方在写配置时一起定（登录 true / 登出 false）。这里只负责把实例弄起来。
 */
export async function applyDirectNetwork(cfg: DirectConfig): Promise<boolean> {
  if (directApplyInFlight) {
    return directApplyInFlight
  }
  directApplyInFlight = (async () => {
    try {
      await ensureRpcConnection()
      const running = await listNetworkInstanceIds()
      const ids = (running.running_inst_ids ?? []).map(Utils.UuidToStr)
      // 登录互斥：直连之外的本机实例（标准模式残留）一律停掉，再决定建不建。
      await stopForeignInstances(cfg.instance_id, ids)
      if (ids.includes(cfg.instance_id)) {
        directActive.value = true
        // 立即查一轮 peer（刷新页面恢复会话走的就是这条路径）：不等 5 秒
        // tick，在线状态马上就位。
        void loadPeerIps()
        return true
      }
      // 没有密钥建不了网（core 会起一个连不进任何人的实例）。正常路径下
      // data.json 里一定存着密钥；这里只兜住手工清文件的边角情况。
      if (!cfg.network_secret) {
        toastRef?.add({
          severity: 'warn',
          summary: '直连网络密钥缺失，请重新登录一次直连',
          life: 8000,
        })
        return false
      }
      applyingNetwork.value = true
      // 以「上次真正下发的完整配置」为底，只盖表单那几项。登出会删实例、连
      // core 的 `data\easytier\<id>.toml` 一起删掉，而 `data.json` 只存 7 个字段 ——
      // 不这么合并，网络调试里设的子网代理（`proxy_cidrs`）重登即丢。
      const base = await loadInstanceBase()
      let config = buildDirectNetworkConfig(cfg, base ?? undefined)
      if (base) {
        try {
          // 快照可能是旧版本留下的、字段已被 core 废弃：先验一次。
          await validateConfig(config)
        }
        catch (invalid) {
          // 宁可丢那几个附加字段，也不能因为一份缓存把用户卡在登录页。
          console.warn('instance-base.json 被 core 拒绝，退回纯表单配置', invalid)
          config = buildDirectNetworkConfig(cfg)
        }
      }
      await runNetworkInstance(config, true)
      directActive.value = true
      void loadPeerIps()
      return true
    }
    catch (e) {
      toastRef?.add({
        severity: 'error',
        summary: '建立直连网络失败',
        detail: String(e),
        life: 10000,
      })
      return false
    }
    finally {
      applyingNetwork.value = false
    }
  })()
  try {
    return await directApplyInFlight
  }
  finally {
    directApplyInFlight = null
  }
}

/**
 * 冷启动恢复：直连会话还有效就把网络建起来，不经过登录页。
 *
 * 实例其实多半已经在跑 —— core 会从 `{app}\data\easytier\<instance_id>.toml`
 * 自己恢复（svc 拉 core 时带 `--config-dir`，core 启动时扫目录里的 toml 逐个
 * `run_network_instance`）。所以这里的 [`applyDirectNetwork`] 通常直接命中
 * 幂等分支，既不会重建、也不需要客户端再提供一次密钥。
 */
async function autoApplyDirectNetwork(): Promise<boolean> {
  // 等 data.json 水合完成，否则刚启动时 ref 还是 null。
  await directConfigReady
  const cfg = directConfig.value
  if (loginMode.value !== 'direct' || !cfg || !cfg.session_active) {
    return false
  }
  if (!directConfigComplete(cfg)) {
    return false
  }
  return applyDirectNetwork(cfg)
}

/** 对端的链路细节，按虚拟 IP（已去前缀）索引。设备是否在线就看这里：数据面可通。 */
export interface PeerDetail {
  route: string
  protocol: string
  latency_ms: number | null
  /** 对端 EasyTier 版本（2.6.4 及其带构建后缀的版本 = 移动设备，其余 = PC）。 */
  version: string
  /**
   * 数据面可通：p2p 直连恒为 true；relay 路由时取决于沿途中继节点（初始节点）
   * 是否声明了 avoid_relay_data（disable_relay_data=true 时经它中继的数据包
   * 会被丢弃，只剩 RPC 可达，不能算在线）。由 Rust 侧 client_peers 判定。
   */
  relay_ok: boolean
}

/**
 * 本机路由表快照。
 *
 * 单独存而不是把细节塞进 `RemoteDevice`：设备列表来自服务端（60 秒一轮），
 * 链路信息来自本机路由表（5 秒一轮），两者刷新节奏不同，混在一起会出现
 * 「设备名是旧的、延迟是新的」这种半新半旧的行。
 */
const peerDetails = ref<Map<string, PeerDetail>>(new Map())

// 事件监听只注册一次：布局切换页面时组件会重挂，重复 listen 会收到多份事件。
let routerRef: Router | null = null
let toastRef: ToastLike | null = null
let listenersPromise: Promise<void> | null = null

async function refreshClientState() {
  try {
    clientState.value = await invoke<ClientSnapshot>('client_state')
  }
  catch {
    clientState.value = null
  }
}

/**
 * 拉设备列表。
 *
 * `silent = true` 用于「轮询带回列表」之外的兜底场景（目前没用到）：不显示 loading、
 * 失败保留旧数据，避免自动刷新把表格闪成空态。
 */
async function loadRemoteDevices(options: { silent?: boolean } = {}) {
  const silent = options.silent === true
  // 直连模式：设备列表由路由表轮询合成（见 loadPeerIps），注册表命令不存在
  // 也不该调。必须放在「未登录清空」守卫之前——直连模式下 client_state 返回
  // 的是 logged_in=false 的快照（Rust 侧不报错），守卫会把名册刚合成的列表
  // 整表清掉，页面一切换设备就消失，几秒后轮询再恢复。
  if (loginMode.value === 'direct') {
    return
  }
  // 登录态判定不能依赖 clientState：刷新页面后最初几百毫秒里它还是 null
  // （布局层比页面后挂载），但磁盘上的 token 已经在了——此时应照常拉取。
  // 真正的登录态校验在 Rust 侧 auth()：token 为空直接报错、不发任何网络请求。
  // 只有 clientState 已就绪且明确未登录时才跳过并清空列表。
  if (clientState.value && !clientState.value.logged_in) {
    remoteDevices.value = []
    return
  }
  if (!silent) {
    devicesLoading.value = true
    devicesError.value = ''
  }
  try {
    remoteDevices.value = await invoke<RemoteDevice[]>('client_list_devices')
    devicesLoaded.value = true
  }
  catch (e) {
    if (!silent) {
      devicesError.value = String(e)
      remoteDevices.value = []
    }
  }
  finally {
    if (!silent) {
      devicesLoading.value = false
    }
  }
}

/** 虚拟 IP 去掉 `/24` 这类前缀长度，只留地址本身。 */
export function stripIpPrefix(ip: string) {
  return (ip || '').split('/')[0].trim()
}

/**
 * 由对端上报的 EasyTier 版本推断平台。
 *
 * EasyTier 没有平台字段，唯一信号是版本串：移动端构建把 OS 作为尾部 token 拼进去
 * （我们的 Android 构建是 `2.6.4-android`，将来 iOS/HarmonyOS 同理），桌面端保持
 * 原生版本号（`2.7.1-2834ca7d`）。所以把版本按非字母数字切开、逐个 token 找已知
 * 移动端标记即可；找不到就当 PC。以后新增平台只在 MOBILE_VERSION_MARKS 里加一项，
 * 调用方不用改。
 *
 * 这是启发式判断：恰好带同样标记的桌面端会被画成手机。等列表需要的是「能不能从
 * 这台机器串流」而不是「这是不是手机」时，应改成探测 GameStream 端口。
 * 版本字符串取不到时按 PC 显示，不空着——列表和详情都要有值。
 */
export function platformFromVersion(version?: string): string {
  return isMobileVersion(version) ? '移动设备' : 'PC'
}

/** 版本串里是否带移动端 OS 标记。 */
export function isMobileVersion(version?: string): boolean {
  const tokens = (version || '').toLowerCase().split(/[^a-z0-9]+/).filter(Boolean)
  return tokens.some(token => MOBILE_VERSION_MARKS.some(mark => token.startsWith(mark)))
}

/** 移动端构建在版本号尾部携带的 OS 标记，随平台增加而扩展。 */
const MOBILE_VERSION_MARKS = ['android', 'ios', 'harmony']

/**
 * 虚拟 IP 的 /24 前缀（`10.144.0.3` → `10.144.0.`）；不是四段 IPv4 时返回空串。
 *
 * 用来过滤名册里的旧网段设备：用户换过一次网络后，`devices.json` 里上一个 /24
 * 的设备不该以「离线」的名义混进当前列表。登录网段固定为 /24
 * （`buildDirectNetworkConfig` 里 `network_length: 24`）。
 */
function subnetPrefix(ip: string): string {
  const parts = (ip || '').split('.')
  if (parts.length !== 4 || parts.some(part => !/^\d{1,3}$/.test(part))) {
    return ''
  }
  return `${parts[0]}.${parts[1]}.${parts[2]}.`
}

/**
 * 冷启动铺名册：把 `devices.json` 里的设备先按「离线」塞进 `directRoster`，
 * 首轮路由表轮询再把其中在线的逐个改回在线。
 *
 * 这正是两个平台行为对齐的地方 —— Android 端有 `DeviceRegistry.kt` 做同一件事
 * （VPN 被系统杀掉 / 冷启动后列表不能看起来全没了），PC 端此前只有内存名册。
 */
async function hydrateDeviceRoster(cfg: DirectConfig) {
  const selfIp = stripIpPrefix(cfg.virtual_ip)
  const subnet = subnetPrefix(selfIp)
  for (const row of await loadDeviceRoster()) {
    const ip = stripIpPrefix(row.virtual_ip)
    if (!ip || ip === selfIp || directRoster.has(ip)) {
      continue
    }
    if (subnet && !ip.startsWith(subnet)) {
      continue
    }
    directRoster.set(ip, {
      device_id: ip,
      name: row.hostname || '',
      platform: platformFromVersion(row.version),
      version: row.version || '',
      // 名册里不存 peer id（每次加入都会重算），详情页那一行显示 `-` 即可。
      virtual_ip: row.virtual_ip,
      is_self: false,
    })
  }
  remoteDevices.value = Array.from(directRoster.values())
}

/**
 * 拉一次本机路由表，更新「哪些设备在线」。
 *
 * 未登录、没套用配置、RPC 未连上、实例还在起 —— 这些情况后端都会报错或返回空，
 * 这里统一清空映射并静默处理：下一轮轮询自然恢复，别每 5 秒弹一次 toast。
 */
async function loadPeerIps() {
  // 直连模式：实例 id 用登录时定下的稳定 uuid；同一次轮询顺手把设备列表
  // 合成掉。列表来自「本地会话名册」而不是当前路由表——在线对端每次刷新
  // 条目并写入路由详情，掉出路由表的设备保留条目、显示离线
  // （peerDetails 里没有它的路由，isDeviceOnline 自然为 false），只有手动
  // 删除才移除名册条目。轮询失败不动名册——列表原样保留。
  if (loginMode.value === 'direct') {
    const cfg = directConfig.value
    if (!directActive.value || !cfg) {
      peerDetails.value = new Map()
      return
    }
    // 会话第一次轮询前先把落盘名册铺进来：之后每轮都在它的基础上更新，
    // 掉出路由表的设备保留条目显示离线，只有「删除设备」才移除。
    if (!rosterHydrated) {
      rosterHydrated = true
      await hydrateDeviceRoster(cfg)
    }
    try {
      const peers = await listClientPeers(cfg.instance_id)
      const details = new Map<string, PeerDetail>()
      for (const peer of peers) {
        const ip = stripIpPrefix(peer.virtual_ip)
        if (!ip) {
          continue
        }
        details.set(ip, {
          route: peer.route,
          protocol: peer.protocol,
          latency_ms: peer.latency_ms,
          version: peer.version,
          relay_ok: peer.relay_ok,
        })
        directRoster.set(ip, {
          device_id: ip,
          name: peer.hostname || '',
          platform: platformFromVersion(peer.version),
          version: peer.version,
          peer_id: peer.peer_id,
          virtual_ip: peer.virtual_ip,
          // 物理直连地址随设备数据一起存（后端探测结果）。没探到是 null，
          // 详情页显示 `-`——每台设备各存各的，不会互相串。
          physical_ip: peer.physical_ip,
          // discover 终态随设备数据一起存：PC 的「在线」= discover Ok，
          // isDeviceOnline 直接读本条目，不另查 runtime。
          port_state: peer.port_state,
          is_self: false,
        })
      }
      peerDetails.value = details
      remoteDevices.value = Array.from(directRoster.values())
      devicesLoaded.value = true
    }
    catch {
      peerDetails.value = new Map()
    }
    return
  }
  const id = clientState.value?.device_id
  if (!clientState.value?.logged_in || !id) {
    peerDetails.value = new Map()
    return
  }
  try {
    const peers = await listClientPeers(id)
    const details = new Map<string, PeerDetail>()
    for (const peer of peers) {
      const ip = stripIpPrefix(peer.virtual_ip)
      if (!ip) {
        continue
      }
      details.set(ip, {
        route: peer.route,
        protocol: peer.protocol,
        latency_ms: peer.latency_ms,
        version: peer.version,
        relay_ok: peer.relay_ok,
      })
    }
    peerDetails.value = details
  }
  catch {
    peerDetails.value = new Map()
  }
}

/**
 * 该设备当前是否「在线」。
 *
 * PC（2026-12-25 拍板）：在线 = 本机路由表里有对端 **且 discover Ok**——
 * 被控端 Sunshine 在跑、可控制才算在线；NotRunning / NotInstalled / Unreachable
 * 一律离线（设备活着但控制不了，对用户等同离线）。discover 结果每轮（5s
 * 轮询触发）覆盖写入，见后端 discovery_scheduler。掉出路由表的设备 discover
 * 不会再发（目标筛选就是路由表），port_state 停在旧值，所以「路由表里有对端」
 * 这层前置必须保留，不能只看 port_state。
 *
 * 移动端没有发现服务（discovery_scheduler 明确跳过它们），discover 永远
 * 发不了，保持原判据：p2p 直连或中继可通即在线。
 *
 * 本机自己永远返回 false —— 列表里本机不展示网络状态。
 */
function isDeviceOnline(device: RemoteDevice) {
  if (device.is_self) {
    return false
  }
  const detail = peerDetails.value.get(stripIpPrefix(device.virtual_ip))
  if (!detail) {
    // 掉出路由表：隧道层面已不可达，无论上一轮 discover 结果如何都算离线。
    return false
  }
  if (isMobileVersion(device.version)) {
    return detail.route === 'p2p' || detail.relay_ok
  }
  return device.port_state === 'ok'
}

/** 该设备的链路细节；本机或未连接时返回 undefined，界面显示 `-`。 */
function peerDetailFor(device: RemoteDevice): PeerDetail | undefined {
  if (device.is_self) {
    return undefined
  }
  return peerDetails.value.get(stripIpPrefix(device.virtual_ip))
}

/**
 * 删除设备。
 *
 * 两种模式分开处理，共同点是都清本机 Moonlight 配对记录（Moonlight.ini
 * 里该地址的 `[hosts]` 条目，含对端服务端证书）——下次连它需要重新配对。
 *
 * - 标准模式：调服务端 `DELETE /api/devices/{id}` 真删档案，然后刷新列表。
 *   在线设备下一轮 sync 会重新注册回来，这是预期行为（删除主要用来清理
 *   离线残留档案）。
 * - 直连模式：设备列表来自本地名册缓存，直接删条目并落盘；如果设备当前
 *   还在路由表里，5 秒后轮询会把它重新加回来——删除的主要目标是清掉
 *   已下线设备的缓存垃圾。
 *
 * 清配对记录失败不阻断删除：可能没配过对、Moonlight 没装，只提示不拦截。
 */
async function deleteDevice(device: RemoteDevice): Promise<void> {
  const ip = stripIpPrefix(device.virtual_ip)
  try {
    await forgetStreamingHost(ip)
  }
  catch (e) {
    toastRef?.add({
      severity: 'warn',
      summary: '清理配对记录失败',
      detail: String(e),
      life: 8000,
    })
  }
  if (loginMode.value === 'direct') {
    directRoster.delete(ip)
    // 名册文件里也要删，否则下次冷启动它又以「离线」的身份回来。
    void forgetDeviceRoster(ip)
    remoteDevices.value = Array.from(directRoster.values())
    const details = new Map(peerDetails.value)
    details.delete(ip)
    peerDetails.value = details
    return
  }
  await deleteRemoteDevice(device.device_id)
  await loadRemoteDevices({ silent: true })
}

/**
 * 「刷新配置」：走和 60 秒轮询完全相同的判断逻辑（Rust 侧 `sync_once`），
 * 服务端配置变了就重建网络，没变就什么都不做。
 */
async function refreshRemoteConfig() {
  if (!clientState.value?.logged_in || configRefreshing.value) {
    return
  }
  configRefreshing.value = true
  try {
    const res = await invoke<RefreshResult>('client_refresh')
    clientState.value = res.snapshot
    // 没变化就不重建、不提示，界面上只是按钮转了一下。
    if (res.changed) {
      await rebuildNetwork('配置已更新')
    }
  }
  catch (e) {
    toastRef?.add({ severity: 'error', summary: '刷新配置失败', detail: String(e), life: 8000 })
  }
  finally {
    configRefreshing.value = false
  }
}

/**
 * 确保 easytier 的管理 RPC 已连接。
 *
 * 「网络管理」页现在只在未连接时初始化，而默认落地页是「我的设备」——
 * 冷启动后自动建网络时 manager 可能还没建，`run_network_instance`
 * 会报 "RPC connection not initialized"。这里补一次幂等初始化。
 *
 * 用 ring tunnel（normal 模式 + 不传 url），进程内通信，不占端口。
 * 重连本身会把 `runtime_state_known` 置 false，但 `run_network` 入口会先做一次
 * 状态对账再启动，所以不会因此多出 "Runtime state has not been confirmed"。
 */
async function ensureRpcConnection() {
  try {
    if (await invoke<boolean>('is_client_running')) {
      return
    }
  }
  catch {
    // 命令未注册/后端未就绪时继续尝试初始化，真失败会在下面抛出。
  }
  await invoke('init_rpc_connection', { isNormalMode: true, url: undefined })
}

/** 把一份 TOML 落成一个网络实例（同 id 会覆盖旧实例，不会多开）。 */
async function runTomlNetwork(toml: string) {
  await ensureRpcConnection()
  const cfg = await generateNetworkConfig(toml)
  await runNetworkInstance(cfg, true)
}

/**
 * 配置变化后重建网络。60 秒轮询发现变更、点「刷新配置」都走这里。
 *
 * 并发保护：重建要几秒，正在重建时后来的调用直接复用同一个
 * promise，避免两次 `run_network_instance` 撞在一起。
 */
let rebuildInFlight: Promise<boolean> | null = null

async function rebuildNetwork(reason: string): Promise<boolean> {
  if (rebuildInFlight) {
    return rebuildInFlight
  }
  const task = (async () => {
    const toml = clientState.value?.toml
    if (!toml) {
      toastRef?.add({ severity: 'warn', summary: '没有可用的下发配置', life: 5000 })
      return false
    }
    applyingNetwork.value = true
    try {
      await runTomlNetwork(toml)
      toastRef?.add({ severity: 'success', summary: `${reason}，已重建网络`, life: 4000 })
      return true
    }
    catch (e) {
      toastRef?.add({ severity: 'error', summary: '重建网络失败', detail: String(e), life: 10000 })
      return false
    }
    finally {
      applyingNetwork.value = false
    }
  })()
  rebuildInFlight = task
  try {
    return await task
  }
  finally {
    rebuildInFlight = null
  }
}

/**
 * 「这次登录是否已经自动套用过」的标记。
 *
 * 用 `username@device_id` 而不是布尔量，是因为冷启动时可能先在登录页跑一次
 * （未登录直接返回），登录成功后必须还能再跑；登出时清空，重新登录又会生效。
 */
let autoAppliedKey = ''
let autoApplyInFlight: Promise<boolean> | null = null

/**
 * 登录成功后 / 冷启动带令牌时，自动把服务端配置落成网络实例。
 *
 * 幂等性分两层：
 * 1. 同一次登录只跑一次（`autoAppliedKey`），切页、窗口隐藏后再显示都不重建网络；
 * 2. 跑之前先查本机实例列表，目标 id 已在运行就直接视为已处理 ——
 *    dev 热更新会让模块状态重置，没有这一层就会白重建一次（重建会断几秒）。
 *
 * 刻意不弹成功的 toast（每次启动都弹太吵），失败一定要弹：否则网络没连上却没人知道。
 */
export async function autoApplyRemoteNetwork(): Promise<boolean> {
  // 标准模式（走服务端注册表）专用：直连模式没有服务端令牌，这条路走不通，
  // 而且危害不止弹错提示 —— 下面 `stopForeignInstances(state.device_id, ids)`
  // 在直连模式下 keepId 是空串，等于「停掉所有实例」，会把刚恢复的直连实例删掉。
  // 触发条件很隐蔽：`client_state.logged_in` 现在把直连会话也算作已登录
  // （见 client/mod.rs 的 snapshot），所以每次进入主界面（含登出再登录）都会
  // 走到 invoke('client_refresh') → Rust `auth()` 判 token 为空 → Err("尚未登录")
  // → 弹「自动建网络失败」。
  if (loginMode.value !== 'registry') {
    return false
  }
  if (autoApplyInFlight) {
    return autoApplyInFlight
  }
  // 注意这里必须用外层 try/finally 清 `autoApplyInFlight`：
  // 如果把清理写在异步闭包的 finally 里，闭包同步返回时它会先执行，
  // 随后才被赋值覆盖成那个已 resolved 的 promise —— 之后所有调用都会拿到
  // 缓存的 false，再也不会重新套用。
  autoApplyInFlight = (async () => {
    try {
      if (!clientState.value?.logged_in) {
        await refreshClientState()
      }
      const state = clientState.value
      if (!state?.logged_in) {
        return false
      }
      // Rust 侧的 `logged_in` 只看 token 是否非空，过期令牌也算「已登录」。
      // 这里补一次时间判断，避免拿着过期令牌去拉配置、再弹一个误导性的失败。
      if (state.token_expires_at > 0 && state.token_expires_at <= Math.floor(Date.now() / 1000)) {
        return false
      }
      const key = `${state.username}@${state.device_id}`
      if (autoAppliedKey === key) {
        return false
      }

      await ensureRpcConnection()
      const running = await listNetworkInstanceIds()
      const ids = (running.running_inst_ids ?? []).map(Utils.UuidToStr)
      // 登录互斥：标准实例（device_id）之外的本机实例（直连模式残留）一律停掉。
      await stopForeignInstances(state.device_id, ids)
      if (ids.includes(state.device_id)) {
        autoAppliedKey = key
        return false
      }

      // 冷启动时 Rust 侧只从 data.json 恢复了令牌，配置从没拉过（toml 为空）。
      // 这里必须真的向服务端要一次：`refreshClientState()` 只是重读同一份内存快照，
      // 读多少遍 toml 都是空的；`client_refresh` 才会真去打一次服务端并把 runtime 填上。
      let toml = clientState.value?.toml
      if (!toml) {
        const res = await invoke<RefreshResult>('client_refresh')
        clientState.value = res.snapshot
        toml = res.snapshot.toml
      }
      if (!toml) {
        return false
      }

      applyingNetwork.value = true
      await runTomlNetwork(toml)
      autoAppliedKey = key
      return true
    }
    catch (e) {
      toastRef?.add({
        severity: 'error',
        summary: '自动建网络失败',
        detail: String(e),
        life: 10000,
      })
      return false
    }
  })()
  try {
    return await autoApplyInFlight
  }
  finally {
    autoApplyInFlight = null
    applyingNetwork.value = false
  }
}

async function logoutClient() {
  // 直连模式：停掉本机实例、清会话标记；direct_config 故意不清——
  // 登录页要用它预填「上次值」，用户改一个字段就能重新登录。
  if (loginMode.value === 'direct') {
    const cfg = directConfig.value
    if (cfg) {
      // 不等它跑完再跳页。正常路径是毫秒级（停 TUN + 删 toml），实例真被删掉；
      // core 假死时最多陪跑 300ms，剩下的交给后台那次请求自己超时（Rust 侧 3 秒），
      // 用户点「退出登录」不该被一个 RPC 超时卡在原地。
      // 删除失败也无所谓：实例可能本来就不在（登录失败就登出），下次登录
      // `stopForeignInstances` 也会兜底清掉。
      await Promise.race([
        deleteNetworkInstance(cfg.instance_id).catch(() => {}),
        new Promise<void>(resolve => setTimeout(resolve, 300)),
      ])
    }
    directActive.value = false
    directRoster.clear()
    // 下次登录（可能是另一个网络）要重新从 devices.json 铺一遍，走一遍网段过滤。
    rosterHydrated = false
    remoteDevices.value = []
    devicesLoaded.value = false
    peerDetails.value = new Map()
    // 会话标记在 data.json 里：置 false，**保留**表单值与密钥供登录页预填。
    // 写盘失败也照样登出（内存已清、马上回登录页，下次登录会覆盖）。
    if (cfg) {
      try {
        await saveDirectConfig({ ...cfg, session_active: false })
      }
      catch {
        // 忽略。
      }
    }
    await routerRef?.push('/login')
    return
  }
  try {
    // Rust 侧会先停掉本机网络实例、再清令牌（停实例失败不阻断登出）。
    await invoke('client_logout')
  }
  catch {
    // 退出失败也照样回登录页，本地令牌会由 Rust 侧清空。
  }
  // 清掉「已套用过」的标记：下次登录要重新套用。
  autoAppliedKey = ''
  clientState.value = null
  remoteDevices.value = []
  devicesLoaded.value = false
  peerDetails.value = new Map()
  await routerRef?.push('/login')
}

function ensureListeners() {
  if (listenersPromise) {
    return listenersPromise
  }
  listenersPromise = (async () => {
    await refreshClientState()
    // 路由表轮询（5 秒一轮）：在线状态 = 本机路由表里有对端的 p2p 路由。
    // 挂在布局层全局跑一份，首页卡片、侧边栏圆点、设备详情共用同一份
    // `peerDetails`，不再各自轮询。未登录时函数内部直接清空返回。
    void loadPeerIps()
    window.setInterval(() => { void loadPeerIps() }, 5000)
    // 注册表心跳带回的设备列表：**直连模式绝不能用它覆盖本地名册**。
    // 那是服务端注册表视角的设备档案，和本机 p2p 路由表见到的对端不是一回事；
    // 整表替换会把名册里缓存的设备（尤其休眠中的手机）直接抹掉，看起来就像
    // 「缓存设备自动消失」。直连列表只由 loadPeerIps 合成，只有手动删除和
    // 退出登录才清空名册。此事件仅服务注册表模式。
    await listen<RemoteDevice[]>('client://devices', (event) => {
      if (loginMode.value === 'direct') {
        return
      }
      if (!clientState.value?.logged_in || !Array.isArray(event.payload)) {
        return
      }
      remoteDevices.value = event.payload
      devicesLoaded.value = true
    })
    // 轮询发现服务端配置变了：直接按新配置重建网络，不用用户再点任何按钮。
    await listen<string>('client://config-changed', async () => {
      await refreshClientState()
      await rebuildNetwork('服务端配置已更新')
    })
    // 令牌失效 / 账号停用：回登录页。
    await listen<string>('client://session-lost', async () => {
      await refreshClientState()
      remoteDevices.value = []
      devicesLoaded.value = false
      await routerRef?.push('/login')
    })
  })()
  return listenersPromise
}

/**
 * 在布局里调用一次即可：负责注册全局事件监听，并把共享状态交给页面。
 */
export function useRemoteClient() {
  routerRef = useRouter()
  toastRef = useToast() as unknown as ToastLike

  onMounted(async () => {
    // ensureListeners 里已经拉过一次快照，autoApply 直接用，不再重复请求。
    await ensureListeners()
    // 冷启动时本地令牌还有效就不经过登录页，也就没人手动触发——在这里补上。
    // 未登录时函数内部直接返回，登录页也不会误触发。
    void autoApplyRemoteNetwork()
    // 直连模式的冷启动恢复：会话标记有效就把网络建起来（幂等）。
    void autoApplyDirectNetwork()
  })

  return {
    clientState,
    remoteDevices,
    devicesLoading,
    devicesError,
    devicesLoaded,
    applyingNetwork,
    configRefreshing,
    peerDetails,
    loginMode,
    directConfig,
    refreshClientState,
    loadRemoteDevices,
    loadPeerIps,
    isDeviceOnline,
    peerDetailFor,
    deleteDevice,
    refreshRemoteConfig,
    autoApplyRemoteNetwork,
    logoutClient,
  }
}
