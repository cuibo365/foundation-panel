<script lang="ts">
/**
 * 告警去重状态放模块作用域，不能放 `<script setup>`。
 *
 * setup 里的变量在页面重新挂载时会被重置，而 Rust 侧的 `last_outcome` 会一直保留
 * 上一条 reconciliation_warning（直到下一次操作把它覆盖）。加了顶部导航后每次切页
 * 都会重新拉一次 `getManagementStatus()`，于是同一条提示被反复弹出。
 * 提到模块作用域后，同一进程内同文本只提示一次。
 */
let lastManagementWarning = ''
</script>

<script setup lang="ts">
/**
 * 网络调试页：连上本机 core 的 RPC 门户，把它的网络实例、路由、节点状态展示出来。
 *
 * 上游 EasyTier GUI 那套「客户端自己托管 core」的东西已整体移除，不要再加回来：
 * 底部菜单（切换模式 / 开机自启 / 配置服务器 / 日志目录 / 语言 / 关于 / 退出）、
 * `ModeSwitcher`、`composables/mode.ts`。理由：core 由 easy-remote-svc 托管，
 * 客户端既不 spawn 进程也不读写它的日志目录；「远程模式」与「配置服务器」在我们
 * 的部署里没有对应服务端；日志级别只改 core 进程内存、重启即回 info。
 *
 * 退出：关窗是最小化到托盘（`lib.rs` 的 CloseRequested 拦截），退出走托盘右键菜单。
 */

import { listen } from '@tauri-apps/api/event'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import { open } from '@tauri-apps/plugin-shell'
import type { MenuItem } from 'primevue/menuitem'
import { RemoteManagement, Utils } from "easytier-frontend-lib"
import { useTray } from '~/composables/tray'
import { GUIRemoteClient } from '~/modules/api'

import { useToast } from 'primevue'
import { getCoreLogDirPath, getManagementStatus, setLoggingLevel } from '~/composables/backend'
import { managementWarningDetails, type OperationOutcome } from '~/composables/management_status'

const { t } = useI18n()
const managementReady = ref(true)
/** core 不可达时「重试」按钮的 loading。 */
const connecting = ref(false)

/**
 * 连本机 core 的 RPC 门户。
 *
 * core 由 easy-remote-svc 托管，地址固定在 Rust 侧 `core_rpc` 里（默认 16888），
 * 所以这两个参数只是兼容旧签名——Rust 侧的 `init_rpc_connection` 已经忽略它们。
 */
async function connectToCore() {
  await initRpcConnection(false, undefined)
}

async function connectRpcClient() {
  await connectToCore()
  console.log("easytier rpc connection established")
}

/**
 * 页面挂载时的「保证有连接」逻辑，只做连接这一件事：已连上就直接复用。
 *
 * 为什么必须判断：`connect_or_reconnect` 每次都会把 `runtime_state_known` 置为 false
 * （easytier-core/src/management/full/application_client.rs:382-384，注释写明「旧端点的观测
 * 不能证明当前运行态」）。加了顶部导航后本页会被反复挂载，若每次都重连，
 * 重连后紧跟的 `load_configs` 就会带出 "Runtime state has not been confirmed"，
 * 表现为每次切到网络调试都弹「网络或 VPN 状态需要重新同步」。
 */
async function ensureRpcConnection() {
  if (await isClientRunning().catch(() => false)) {
    clientRunning.value = true
    return
  }
  await connectRpcClient()
  clientRunning.value = await isClientRunning()
}

const remoteClient = computed(() => new GUIRemoteClient());
const instanceId = ref<string | undefined>(undefined);
const clientRunning = ref(false);

/**
 * 选中要观察的实例：取当前第一个运行中的实例。
 *
 * 我们的实例是客户端自动建的、从不经过本页面，所以没有「上次选中」可言；
 * 早期把选中的 id 存进 localStorage（`last_network_instance_id`），实际首次
 * 进入永远是空的，已随 localStorage 一起移除。
 */
async function pickRunningInstance(): Promise<string | undefined> {
  try {
    const ids = (await remoteClient.value.list_network_instance_ids())?.running_inst_ids ?? []
    return ids.map(id => Utils.UuidToStr(id))[0]
  }
  catch (e) {
    console.error('list running network instances failed', e)
    return undefined
  }
}

watch(clientRunning, async (newVal, oldVal) => {
  if (!managementReady.value) return
  if (!newVal && oldVal) {
    await reconnectClient()
  } else if (newVal && !oldVal) {
    instanceId.value = await pickRunningInstance()
  }
});

// watchdog 的清理必须注册在 setup 同步上下文里：Vue 生命周期钩子靠
// currentInstance 挂靠，await 之后实例上下文丢失，onUnmounted 注册会静默
// 失败——原实现（注册点在下面第一个 await 之后）导致离开页面后这个 1 秒
// 定时器永远清不掉，进程退出前一直每秒打一次 is_client_running。
let watchdogTimer: number | undefined
onUnmounted(() => {
  if (watchdogTimer !== undefined) {
    clearInterval(watchdogTimer)
  }
})

onMounted(async () => {
  const cleanupFns: Array<() => void> = []

  // 不再监听 save_configs：前端那份 networkList 副本已经没人读了，
  // core 的 `--config-dir` 才是配置的唯一真相源。
  cleanupFns.push(await listen<OperationOutcome>('management_warning', event => reportManagementWarning(event.payload)))
  try {
    await ensureRpcConnection();
  } catch (error) {
    toast.add({ severity: 'error', summary: t('error'), detail: String(error), life: 10000 })
    return
  }

  onUnmounted(() => {
    cleanupFns.forEach(unlisten => unlisten())
  })
});

onMounted(async () => {
  if (managementReady.value) {
    clientRunning.value = await isClientRunning().catch(() => false)
  }
  watchdogTimer = window.setInterval(async () => {
    if (!managementReady.value) return
    try {
      clientRunning.value = await isClientRunning()
      if (clientRunning.value) {
        // Recover warnings even if a lifecycle event was missed during UI attachment.
        const status = await getManagementStatus().catch(() => undefined)
        if (status) reportManagementWarning(status.last_outcome)
      }
    } catch (e) {
      clientRunning.value = false
      console.error("Error checking client running status", e)
    }
  }, 1000)
})

/**
 * 手动重连（点空态里的「重试」）。
 *
 * 服务刚启动或重启时 RPC 门户有一小段不可用窗口，所以重试几次；全都失败只弹一次
 * 错误，之后交给 1 秒 watchdog 继续探测（它只刷新 `clientRunning`，不会递归重连）。
 */
async function reconnectClient() {
  if (connecting.value) return
  connecting.value = true
  let lastError: unknown
  try {
    for (let i = 0; i < 5; i++) {
      try {
        await connectRpcClient()
        clientRunning.value = await isClientRunning()
        return
      } catch (e) {
        lastError = e
        if (i < 4) await new Promise(resolve => setTimeout(resolve, 1000))
      }
    }
    toast.add({
      severity: 'error',
      summary: t('error'),
      detail: lastError ? String(lastError) : t('client.not_running'),
      life: 10000,
    })
  } finally {
    connecting.value = false
  }
}

// App.vue 已经初始化过托盘（未登录也要有退出入口），这里只是按当前语言刷新一次文案。
useTray(true, { show: t('tray.show'), quit: t('tray.exit'), autostart: t('tray.autostart') })
let toast = useToast();

/* ------------------------------------------------------------------
 * 日志工具条
 *
 * core 的 file logger 级别由 easy-remote-svc 以 `--file-log-level info` 拉起，
 * 这里调的是 core 的 LoggerRpc（`set_logging_level` → core_rpc），只改进程内存，
 * **不落盘**，core 重启后回到 info，所以界面不做持久化、也不读 localStorage。
 * ------------------------------------------------------------------ */

const LOG_LEVELS = ['off', 'warn', 'info', 'debug', 'trace'] as const
/** 显示用；初值与 svc 拉起 core 的参数一致。 */
const logLevel = ref<string>('info')
const logMenu = ref<{ toggle: (event: Event) => void }>()

async function changeLogLevel(level: string) {
  try {
    await setLoggingLevel(level)
    logLevel.value = level
  } catch (e) {
    toast.add({ severity: 'error', summary: '调整日志级别失败', detail: String(e), life: 8000 })
  }
}

async function openCoreLogDir() {
  try {
    await open(await getCoreLogDirPath())
  } catch (e) {
    toast.add({ severity: 'error', summary: '打开日志目录失败', detail: String(e), life: 8000 })
  }
}

async function copyCoreLogDir() {
  try {
    const dir = await getCoreLogDirPath()
    await writeText(dir)
    toast.add({ severity: 'success', summary: '已复制日志路径', detail: dir, life: 3000 })
  } catch (e) {
    toast.add({ severity: 'error', summary: '复制失败', detail: String(e), life: 8000 })
  }
}

/** 只放级别选择：打开目录 / 复制路径在工具条上已有独立按钮，菜单里不重复。 */
const logMenuItems = computed<MenuItem[]>(() =>
  LOG_LEVELS.map(level => ({
    label: `${level}${logLevel.value === level ? '  ✓' : ''}`,
    command: () => changeLogLevel(level),
  })),
)

function toggleLogMenu(event: Event) {
  logMenu.value?.toggle(event)
}

// 去重变量在模块作用域（见文件顶部 <script lang="ts">），切页重挂载不会被重置。
function reportManagementWarning(outcome: OperationOutcome) {
  const detail = managementWarningDetails(outcome, key => t(key))
  if (detail && detail !== lastManagementWarning) {
    toast.add({ severity: 'warn', summary: t('management_warning'), detail, life: 10000 })
  }
  lastManagementWarning = detail
}

// 服务端账号与设备列表已挪到独立页面（`pages/index.vue`，根路径「我的设备」），
// 状态缓存与事件监听由 `composables/remote_client.ts` 共享，这里不再重复实现。
</script>

<template>
  <div id="root" class="flex flex-col">
    <RemoteManagement v-if="clientRunning" class="flex-1 min-h-0 overflow-y-auto network-observe" :api="remoteClient"
      v-model:instance-id="instanceId" />
    <div v-else class="empty-state flex-1 min-h-0 overflow-y-auto flex flex-col items-center py-12">
      <i class="pi pi-server text-5xl text-secondary mb-4 opacity-50"></i>
      <div class="text-xl text-center font-medium mb-3">{{ t('client.not_running') }}
      </div>
      <Button @click="reconnectClient" :loading="connecting" :label="t('client.retry')" icon="pi pi-replay"
        iconPos="left" />
    </div>

    <!-- 日志工具条。`min-h-0` 在上面两个 flex-1 分支上是必须的：
         flex 子项默认 min-height:auto，内容一长就把这条底栏挤出视口。 -->
    <div class="log-bar">
      <i class="pi pi-file text-xs opacity-60" />
      <span class="text-xs">日志</span>
      <span class="level">{{ logLevel }}</span>
      <span class="hint">重启后恢复 info</span>
      <div class="ml-auto flex items-center gap-1">
        <Button size="small" text icon="pi pi-cog" label="级别" aria-haspopup="true" aria-controls="log_menu"
          @click="toggleLogMenu" />
        <Button size="small" text icon="pi pi-folder-open" label="打开目录" @click="openCoreLogDir" />
        <Button size="small" text icon="pi pi-copy" label="复制路径" @click="copyCoreLogDir" />
      </div>
      <Menu id="log_menu" ref="logMenu" :model="logMenuItems" :popup="true" />
    </div>
  </div>
</template>

<style scoped lang="postcss">
/* 父级已经是「导航之下的内容区」（layouts/default.vue），这里只负责撑满它，
   不要再写 100vh——否则加上顶部导航后会超出视口。 */
#root {
  height: 100%;
  width: 100%;
  min-height: 0;
}

/* 底部日志工具条：固定高度，不参与 flex 伸缩 */
.log-bar {
  flex-shrink: 0;
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.25rem 0.75rem;
  border-top: 1px solid var(--p-content-border-color);
  color: var(--p-text-muted-color);
}

.log-bar .level {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 0.75rem;
  color: var(--p-text-color);
}

.log-bar .hint {
  font-size: 0.7rem;
  opacity: 0.6;
}

.p-dropdown :deep(.p-dropdown-panel .p-dropdown-items .p-dropdown-item) {
  padding: 0 0.5rem;
}

/* 只隐藏「创建新网络」的两个入口：工具栏的加号按钮（自带 create-button 类）
   和未选中实例空态里的新建按钮。网络实例由客户端自动创建，页面上手动
   建网没有意义。编辑网络改在状态区底部、导出留在弹出菜单，其余能力保留。 */
.network-observe :deep(.create-button),
.network-observe :deep(.empty-state button) {
  display: none !important;
}
</style>

<style>
/* body / html 的重置已移到 src/styles.css：它不该跟着某个页面加载才生效，
   否则直接进 / 或 /login 时拿不到 overflow: hidden。 */

.p-select-overlay {
  max-width: calc(100% - 2rem);
}
</style>
