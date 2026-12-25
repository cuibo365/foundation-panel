<script setup lang="ts">
import { useToast, useConfirm } from 'primevue'
import { listen } from '@tauri-apps/api/event'
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import {
  closeMoonlight,
  focusMoonlight,
  launchMoonlight,
  moonlightAlive,
  pairDevice,
  peerPortState,
  type PairReport,
  type PeerPortState,
} from '~/composables/backend'
import {
  isMobileVersion,
  platformFromVersion,
  stripIpPrefix,
  useRemoteClient,
  type RemoteDevice,
} from '~/composables/remote_client'

/**
 * 设备详情页：`/device/<device_id>`。
 *
 * 左侧子菜单 / 首页设备卡片点进来。信息分两块：
 * 1. 设备基础信息 —— 来自服务端设备列表；在线状态在顶部标签行展示
 *    （在线 = 本机路由表里有对端且为 p2p 直连）；
 * 2. 链路信息 —— 来自本机 EasyTier 路由表（5 秒轮询），只有这里能看到
 *    路由形态（p2p / relay）与延迟。
 *
 * 操作：PC 的「配对」「进入桌面」「删除设备」三个按钮**常显**（在线才可点除外），
 * 不按配对状态隐藏——本机 `Moonlight.ini` 只在标准/定制 moonlight-qt 下可靠，
 * 用户换客户端时会把「进入桌面」误藏掉。配对与否交给串流结果兜底。
 * 移动设备（手机/平板）不显示「配对」「进入桌面」，只留「删除设备」。
 * - 「配对」：静默配对（自研握手，不拉 Moonlight 进程）；
 * - 「进入桌面」：直接拉起 Moonlight，不校验配对、也不自动配对；返回
 *   `not_paired`（对端不认本机证书）时提示用户去点「配对」；
 * - 串流中这两个按钮换成「显示桌面 / 关闭桌面」，删除设备临时隐藏（删设备会
 *   清本机配对记录，跟正在跑的串流打架）。
 * 「控制端设置」里配置的 Sunshine 账号被对端 401/403 拒绝时只弹提示，不再
 * 让用户输入账号重试（对端账号要在对端的「被控端设置」里改）。
 */
const route = useRoute()
const router = useRouter()
const toast = useToast()
const confirm = useConfirm()

const {
  clientState,
  remoteDevices,
  loadRemoteDevices,
  isDeviceOnline,
  peerDetailFor,
  deleteDevice,
  loginMode,
} = useRemoteClient()

/** Sunshine 默认应用名；对端改过应用名要同步改这里。 */
const STREAM_APP = 'Desktop'

/**
 * 本页路由名。unplugin-vue-router 把 `route.params` 生成成所有路由参数的联合
 * （`Record<never, never> | { id: string }`），不窄化就直接取 `.id` 过不了类型检查；
 * 用名字把联合收窄到本页再看 params（写死的字面量，与 typed-router.d.ts 里的路由名一致）。
 */
const ROUTE_NAME = '/device/[id]'

const deviceId = computed(() => {
  if (route.name !== ROUTE_NAME) {
    return ''
  }
  return String(route.params.id ?? '')
})
const device = computed<RemoteDevice | undefined>(() =>
  remoteDevices.value.find(d => d.device_id === deviceId.value),
)

/** 「进入桌面」按钮可点的前提：在线（PC = discover Ok；移动端 = p2p 直连或中继可通）。 */
const canStream = computed(() =>
  device.value ? isDeviceOnline(device.value) : false,
)

/**
 * 移动端（版本串带 android / ios / harmony 标记）是手机或平板，本机没有 Moonlight
 * 可拉起，「配对」「进入桌面」对它没有意义，详情页只保留「删除设备」。
 */
const isMobileDevice = computed(() => isMobileVersion(device.value?.version))

// --- 配对 + 进入桌面 ---

/** 正在配对/拉起 Moonlight，避免连点开出多个窗口。 */
const busy = ref(false)
/** 两个操作各自转自己的圈，别让「配对」连累「进入桌面」一起转。 */
const pairing = ref(false)
const entering = ref(false)
/** 正在确认对端端口状态（首轮 discover 未回时的窄窗口）。 */
const confirming = ref(false)

/**
 * 端口状态 → 用户提示文案。
 *
 * 状态由后端调度器内存给出（每 5s 刷新）：`not_running` = 被控端装了
 * Sunshine 但没启动；`not_installed` = 没装；`unreachable` = 无响应；
 * `unknown` = 后端内存里没这台设备（刚启动 / 手输陌生 host），同样中止。
 */
const PORT_STATE_HINTS: Record<Exclude<PeerPortState, 'ok' | 'in_flight'>, string> = {
  not_running: '被控端的 Sunshine 未启动（请在被控端启动 Sunshine 后重试）',
  not_installed: '被控端未安装 Sunshine（不支持远程控制）',
  unreachable: '设备无响应，请稍后重试',
  unknown: '设备状态未知（尚未完成首轮探测），请稍后重试',
}

/**
 * 动作前确认对端端口状态。
 *
 * 返回 `true` = 可以继续；`false` = 已经提示过用户，本次动作中止。
 * `in_flight`（设备刚上线、首轮 discover 还在路上）不中止——后端会等它
 * 回来（≤4s），这里只是先把「正在确认」显示出来。
 */
async function confirmPortState(host: string): Promise<boolean> {
  const state = await peerPortState(host)
  if (state === 'ok') {
    return true
  }
  if (state === 'in_flight') {
    confirming.value = true
    return true
  }
  toast.add({
    severity: 'warn',
    summary: '设备暂时不可用',
    detail: PORT_STATE_HINTS[state],
    life: 5000,
    group: 'center',
  })
  return false
}

/**
 * 正在串流的 Moonlight 进程。
 *
 * - `pid`：`launchMoonlight` 返回的进程号，串流期间的「显示桌面 / 关闭桌面」
 *   都靠它找到窗口和进程；
 * - `host`：那次串流对应的虚拟 IP，决定这套按钮只在**本设备**显示
 *   （切到别的设备详情页时串流仍然在跑，不去打断它，只是不该显示在别人身上）。
 *
 * 落一份到 localStorage：dev 模式 HMR 或刷新页面后仍能接着关掉这次串流。
 */
const STREAM_KEY = 'easy-remote.active-stream'
const streamPid = ref<number | null>(null)
const streamHost = ref('')

/** 当前设备就是正在串流的那台 → 按钮换成「显示桌面 / 关闭桌面」。 */
const streamingHere = computed(() =>
  streamPid.value != null && streamHost.value === stripIpPrefix(device.value?.virtual_ip ?? ''),
)

/** 记下/清掉串流状态，同时同步 localStorage。 */
function rememberStream(pid: number | null, host = '') {
  streamPid.value = pid
  streamHost.value = pid == null ? '' : host
  try {
    if (pid == null) {
      localStorage.removeItem(STREAM_KEY)
    }
    else {
      localStorage.setItem(STREAM_KEY, JSON.stringify({ pid, host }))
    }
  }
  catch {
    // 存储被禁用（隐私模式）不影响本次会话，只是刷新后认不出来。
  }
}

let aliveTimer: ReturnType<typeof setInterval> | undefined
/** `moonlight://exited` 的监听解绑函数（组件卸载时调用）。 */
let unlistenExit: (() => void) | undefined

function stopAliveWatch() {
  if (aliveTimer !== undefined) {
    clearInterval(aliveTimer)
    aliveTimer = undefined
  }
}

/**
 * 兜底轮询：每 10 秒确认一次 Moonlight 还活着。
 *
 * 正常情况下不靠它——串流进程一退出，后端读 stderr 的任务会立刻 emit
 * `moonlight://exited`，前端毫秒级收回按钮。这里只防事件没送到
 * （后端重启过、监听还没挂上）时按钮卡在「关闭桌面」。
 */
function startAliveWatch() {
  stopAliveWatch()
  if (streamPid.value == null) {
    return
  }
  aliveTimer = setInterval(async () => {
    const pid = streamPid.value
    if (pid == null) {
      stopAliveWatch()
      return
    }
    try {
      if (!(await moonlightAlive(pid))) {
        rememberStream(null)
        stopAliveWatch()
      }
    }
    catch {
      // 单次 invoke 失败（比如后端重启）不代表进程没了，下一轮再看。
    }
  }, 10000)
}

/**
 * 这里**不判断配对状态**：「配对」和「进入桌面」两个按钮常显，由用户自己点。
 *
 * 原因：本机读到的 `Moonlight.ini` 只有在用我们定制/标准 moonlight-qt 时才可靠，
 * 用户换别的客户端（甚至没装）时会读到假阴性，反而把「进入桌面」藏掉。
 * 真实状态由串流启动结果兜底——没配对会返回 `not_paired`，提示用户去点「配对」。
 */

/** 毫秒数转显示文本；拿不到就给 `-`。 */
function formatLatency(ms: number | null | undefined) {
  if (ms == null || !Number.isFinite(ms)) {
    return '-'
  }
  return ms < 10 ? `${ms.toFixed(1)} ms` : `${Math.round(ms)} ms`
}

/**
 * 「进入桌面」：直接拉起 Moonlight，**不校验配对状态、也不自动配对**。
 *
 * 后端会观察进程启动后的几秒，期间退出就把原因带回来：
 * - `not_paired`（对端不认本机证书）→ 提示用户去点「配对」；
 * - 其他原因 → 只弹提示（离线、应用不存在都跟配对无关）。
 */
async function enterDesktop() {
  const d = device.value
  if (!d || busy.value || !isDeviceOnline(d)) {
    return
  }
  const host = stripIpPrefix(d.virtual_ip)
  if (!(await confirmPortState(host))) {
    return
  }
  busy.value = true
  entering.value = true
  try {
    const report = await launchMoonlight(host, STREAM_APP)
    if (report.ok) {
      // 进入串流：串流窗口自己会盖上来，不再弹提示，按钮换成
      // 「显示桌面 / 关闭桌面」。pid 只在成功时才有。
      if (report.pid != null) {
        rememberStream(report.pid, host)
        startAliveWatch()
      }
      return
    }

    if (report.reason === 'not_paired') {
      // 对端不认本机证书。按钮是常显的，「配对」就在旁边，指路即可。
      toast.add({
        severity: 'warn',
        summary: '需要先配对',
        detail: report.message,
        life: 6000,
        group: 'center',
      })
      return
    }

    toast.add({
      severity: 'error',
      summary: '进入桌面失败',
      detail: report.message,
      life: 5000,
      group: 'center',
    })
  }
  catch (e) {
    toast.add({ severity: 'error', summary: '进入桌面失败', detail: String(e), life: 5000, group: 'center' })
  }
  finally {
    busy.value = false
    entering.value = false
    confirming.value = false
  }
}

/**
 * 「显示桌面」：把正在跑的串流窗口拉回前台（最小化的会还原）。
 *
 * 窗口属于 `Moonlight.exe`，后端按 pid 找主窗口再 `SetForegroundWindow`。
 * 找不到窗口最常见的原因是进程已经退了 —— 先核对存活状态：真没了就
 * 静默收回按钮，还活着才报错。
 */
async function showDesktop() {
  const pid = streamPid.value
  if (pid == null || busy.value) {
    return
  }
  busy.value = true
  try {
    await focusMoonlight(pid)
  }
  catch (e) {
    const alive = await moonlightAlive(pid).catch(() => false)
    if (!alive) {
      rememberStream(null)
      stopAliveWatch()
    }
    else {
      toast.add({
        severity: 'error',
        summary: '显示桌面失败',
        detail: String(e),
        life: 5000,
        group: 'center',
      })
    }
  }
  finally {
    busy.value = false
  }
}

/**
 * 「关闭桌面」：结束这次串流。后端先让 Moonlight 自己关窗口（正常收尾），
 * 2 秒还没退才强杀；进程本来就不在了也算成功。
 * 成功不弹提示——按钮已经变回「进入桌面」，那就是反馈。
 */
async function closeDesktop() {
  const pid = streamPid.value
  if (pid == null || busy.value) {
    return
  }
  busy.value = true
  try {
    await closeMoonlight(pid)
    rememberStream(null)
    stopAliveWatch()
  }
  catch (e) {
    toast.add({
      severity: 'error',
      summary: '关闭桌面失败',
      detail: String(e),
      life: 5000,
      group: 'center',
    })
  }
  finally {
    busy.value = false
  }
}

/**
 * 跑一次静默配对（自研握手，全程不拉 Moonlight 进程）。Web UI 请求走对端
 * 发现端口的代理，认证 = 网络名 / 网络密钥（没有 Sunshine 账密）；后端会先
 * 探测配对状态——已配对直接返回成功并带上 `already_paired`，所以重复点击/
 * 已配对设备不会重复配，调用方据此提示「已经配对」。
 *
 * 返回 report（`ok` 与 `already_paired` 交给调用方区分「刚配上」和「本来就有」）；
 * 凭据被拒等任何失败 → 只弹 toast 提示；返回 report，调用方看 `ok` 即可。
 */
async function pairOnce(): Promise<PairReport | null> {
  const d = device.value
  if (!d) {
    return null
  }
  const report = await pairDevice(stripIpPrefix(d.virtual_ip), true)
  if (report.ok) {
    return report
  }
  toast.add({
    severity: 'error',
    summary: report.creds_rejected ? '网络凭据被对端拒绝' : `配对失败（${report.stage}）`,
    detail: report.creds_rejected
      ? `${report.message}（确认两台设备加入了同一个网络）`
      : `${report.message} · 耗时 ${report.elapsed_ms} ms`,
    life: report.creds_rejected ? 6000 : 3000,
    group: 'center',
  })
  return report
}

/**
 * 「配对」：走一次静默配对（自研握手，不拉 Moonlight 进程）。
 *
 * 后端会先探测对端认不认本机证书——已配对时不会重复握手，直接返回
 * `already_paired`；这里据此提示「已经配对」，而不是再报一次「配对成功」
 * （那会让人以为又配了一遍）。
 */
async function startPairing() {
  const d = device.value
  if (!d || busy.value || !isDeviceOnline(d)) {
    return
  }
  if (!(await confirmPortState(stripIpPrefix(d.virtual_ip)))) {
    return
  }
  busy.value = true
  pairing.value = true
  try {
    const report = await pairOnce()
    if (!report || !report.ok) {
      return
    }
    if (report.already_paired) {
      toast.add({
        severity: 'info',
        summary: '已经配对',
        detail: `「${d.name || d.virtual_ip}」已经配过对了，直接点「进入桌面」即可`,
        life: 3000,
        group: 'center',
      })
      return
    }
    // 不再回查本机 ini 判断「配对是否真的落地」：那个判断只对标准
    // moonlight-qt 的 ini 可靠，用户换客户端时反而会误报。对端收下就算成功，
    // 真有问题会在点「进入桌面」时以 `not_paired` 暴露出来。
    toast.add({
      severity: 'success',
      summary: '配对成功',
      detail: `「${d.name || d.virtual_ip}」现在可以进入桌面了`,
      life: 3000,
      group: 'center',
    })
  }
  catch (e) {
    toast.add({ severity: 'error', summary: '配对失败', detail: String(e), life: 6000, group: 'center' })
  }
  finally {
    busy.value = false
    pairing.value = false
    confirming.value = false
  }
}

// --- 删除设备 ---

/** 正在删除，避免连点。 */
const deleting = ref(false)

/**
 * 删除设备（带确认）。
 *
 * 标准模式：服务端档案真删 + 本机配对记录清掉；在线设备下一轮同步会重新
 * 注册回来（删除主要用来清理离线残留）。直连模式：删本地名册缓存条目 +
 * 配对记录；设备还在线的话几秒后轮询会重新出现在列表里。
 * 两种模式都意味着「下次连接要重新配对」，确认文案里明说。
 */
function confirmDelete() {
  const d = device.value
  if (!d || deleting.value) {
    return
  }
  const label = d.name || d.device_id.slice(0, 8)
  confirm.require({
    message: `确定删除设备「${label}」吗？`
      + '服务端档案与本机配对记录会一并清除，下次连接需要重新配对。',
    header: '删除设备',
    icon: 'pi pi-exclamation-triangle',
    rejectProps: {
      label: '取消',
      severity: 'secondary',
      outlined: true,
    },
    acceptProps: {
      label: '删除',
      severity: 'danger',
    },
    accept: async () => {
      deleting.value = true
      try {
        await deleteDevice(d)
        toast.add({ severity: 'success', summary: '已删除', detail: `设备「${label}」已删除`, life: 3000, group: 'center' })
        await router.back()
      }
      catch (e) {
        toast.add({ severity: 'error', summary: '删除失败', detail: String(e), life: 8000, group: 'center' })
      }
      finally {
        deleting.value = false
      }
    },
  })
}

/**
 * 物理直连地址。
 *
 * 2026-12-25：不再由本组件另建一份状态 + 5s 轮询去取——**跟着设备数据走**
 * （后端 `client_peers` 返回前用内存里的探测结果补好，前端存进设备条目）。
 * 原因：Vue Router 对同一路由换 params 会**复用组件实例**（不重新挂载），
 * 组件级的裸 ref 会残留上一台设备的值，显示成「物理 IP 串到别的设备上」。
 * 挂在设备条目上则每台各存各的，结构上不可能串，还省掉一次轮询。
 */
const peerPhysicalIp = computed(() => device.value?.physical_ip ?? null)

/** 路由表轮询已在布局层全局跑（见 `useRemoteClient` 的 `ensureListeners`），页面不用自建定时器。 */
onMounted(async () => {
  // 串流进程退出时后端会推事件（它读 stderr 的任务结束 = 进程没了），
  // 收到就立刻把按钮收回「显示桌面 / 关闭桌面」之外的状态，不必等轮询。
  try {
    unlistenExit = await listen<number>('moonlight://exited', (event) => {
      if (streamPid.value != null && event.payload === streamPid.value) {
        rememberStream(null)
        stopAliveWatch()
      }
    })
  }
  catch {
    // 注册失败不阻塞页面，还有 10 秒兜底轮询。
  }

  // 恢复上次的串流记录：刷新页面 / HMR 之后「关闭桌面」还得能点。
  // 先确认进程还活着——上次的串流可能早就结束了，pid 甚至可能被系统复用。
  try {
    const raw = localStorage.getItem(STREAM_KEY)
    if (raw) {
      const saved = JSON.parse(raw) as { pid?: number, host?: string }
      if (typeof saved.pid === 'number' && await moonlightAlive(saved.pid)) {
        streamPid.value = saved.pid
        streamHost.value = saved.host ?? ''
        startAliveWatch()
      }
      else {
        localStorage.removeItem(STREAM_KEY)
      }
    }
  }
  catch {
    // 解析失败/存储不可用：当作没有在跑的串流。
  }
  await loadRemoteDevices({ silent: true })
})

// 轮询/事件监听随页面卸载停掉；localStorage 里的记录要留着，回到本页还能继续关。
onUnmounted(() => {
  stopAliveWatch()
  unlistenExit?.()
  unlistenExit = undefined
})
</script>

<template>
  <div class="device-detail flex-1 min-h-0 overflow-y-auto">
    <div class="mx-auto flex flex-col gap-5" style="max-width: 960px; padding: 20px">
      <div v-if="!device" class="text-secondary py-8 text-center" style="font-size: 13px">
        {{ loginMode === 'direct'
          ? '找不到该设备（已下线超过一分钟，被本地列表移除），请返回刷新'
          : clientState?.logged_in ? '找不到该设备（可能刚下线被列表移除），请返回刷新' : '尚未登录' }}
      </div>

      <template v-else>
        <!-- 标题行：设备名 + 在线状态 + 进入桌面 -->
        <div class="flex items-center gap-3">
          <h2 class="m-0" style="font-size: 16px; font-weight: 600">
            {{ device.name || device.device_id.slice(0, 8) }}
          </h2>
          <!-- 在线 = 本机路由表里有对端且数据面可通（p2p 直连，或初始节点允许中继的中继路由） -->
          <span
            class="tag"
            :class="isDeviceOnline(device) ? 'online' : 'offline'"
            :title="isDeviceOnline(device)
              ? '本机路由表里有该设备且数据面可达，串流可用'
              : '离线：本机路由表里没有该设备的数据面路由（可能刚上线还在打洞、中继节点禁了数据转发，或已下线）'"
          >
            {{ isDeviceOnline(device) ? '在线' : '离线' }}
          </span>
          <div class="flex-1"></div>
          <!-- 这台设备正在串流：按钮换成「显示桌面 / 关闭桌面」。
               显示桌面 = 把被最小化/被盖住的串流窗口拉回前台；
               关闭桌面 = 结束这次串流（进程自己关不掉才强杀）。 -->
          <template v-if="streamingHere">
            <Button
              label="显示桌面"
              icon="pi pi-window-maximize"
              severity="secondary"
              outlined
              :loading="busy"
              @click="showDesktop"
            />
            <Button
              label="关闭桌面"
              icon="pi pi-power-off"
              severity="danger"
              outlined
              :loading="busy"
              @click="closeDesktop"
            />
          </template>
          <!-- 没在串流时：PC 的三个按钮常显，**不按配对状态隐藏任何一个**。
               本机读到的 Moonlight.ini 只在标准/定制 moonlight-qt 下可靠，
               用户换别的客户端时会把「进入桌面」误藏掉；真实状态交给串流结果
               兜底（没配对会返回 not_paired 并提示去点「配对」）。
               移动设备（手机/平板）没有配对/进入桌面的概念，只留删除设备。
               删除设备放在这里是因为串流中不给删——删设备会清本机配对记录。 -->
          <template v-else>
            <template v-if="!isMobileDevice">
              <Button
                label="配对"
                icon="pi pi-key"
                :disabled="!canStream"
                :loading="pairing"
                @click="startPairing"
              />
              <Button
                :label="confirming ? '正在确认设备状态…' : '进入桌面'"
                icon="pi pi-desktop"
                severity="secondary"
                outlined
                :disabled="!canStream"
                :loading="entering || confirming"
                @click="enterDesktop"
              />
            </template>
            <Button
              label="删除设备"
              icon="pi pi-trash"
              severity="danger"
              outlined
              :disabled="device.is_self"
              :loading="deleting"
              @click="confirmDelete"
            />
          </template>
        </div>

        <!-- 设备信息（来自服务端） -->
        <section class="flex flex-col gap-3">
          <h3 class="m-0" style="font-size: 14px; font-weight: 600">设备信息</h3>
          <div class="info-card grid gap-x-6 gap-y-2" style="font-size: 13px; grid-template-columns: minmax(88px, max-content) 1fr">
            <div class="text-secondary">名称</div>
            <div>{{ device.name || '-' }}</div>
            <div class="text-secondary">虚拟 IP</div>
            <div class="font-mono">{{ stripIpPrefix(device.virtual_ip) || '-' }}</div>
            <div class="text-secondary">LAN IP</div>
            <div class="font-mono">{{ peerPhysicalIp || '-' }}</div>
            <div class="text-secondary">平台</div>
            <div>{{ platformFromVersion(device.version) }}</div>
            <div class="text-secondary">EasyTier版本</div>
            <div class="font-mono">{{ device.version || '-' }}</div>
            <div class="text-secondary">设备ID</div>
            <div class="font-mono break-all">{{ device.peer_id ?? '-' }}</div>
          </div>
        </section>

        <!-- 链路信息（来自本机路由表） -->
        <section class="flex flex-col gap-3">
          <h3 class="m-0" style="font-size: 14px; font-weight: 600">链路信息</h3>
          <div class="info-card grid gap-x-6 gap-y-2" style="font-size: 13px; grid-template-columns: minmax(88px, max-content) 1fr">
            <div class="text-secondary">路由</div>
            <div class="font-mono">{{ peerDetailFor(device)?.route || '-' }}</div>
            <div class="text-secondary">协议</div>
            <div>{{ peerDetailFor(device)?.protocol || '-' }}</div>
            <div class="text-secondary">延迟</div>
            <div>{{ formatLatency(peerDetailFor(device)?.latency_ms) }}</div>
          </div>
        </section>
      </template>
    </div>
  </div>
</template>

<style scoped>
.info-card {
  padding: 16px;
  border: 1px solid var(--p-content-border-color);
  border-radius: 8px;
  background: var(--p-content-background);
}

.tag {
  flex-shrink: 0;
  padding: 1px 8px;
  border-radius: 999px;
  font-size: 11px;
  border: 1px solid currentColor;
}

.tag.online {
  color: var(--p-green-500, #22c55e);
}

.tag.offline {
  color: var(--p-text-muted-color);
}
</style>
