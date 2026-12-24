<script setup lang="ts">
import { onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { useRemoteClient, stripIpPrefix, platformFromVersion, type RemoteDevice } from '~/composables/remote_client'

/**
 * 我的设备：落地页。
 *
 * 设备列表已经挪到左侧导航的子菜单，这里保留两块内容：
 * 1. 基础信息（账号 / 服务器 / 本机 / 虚拟 IP / 配置指纹），右上角可刷新配置；
 * 2. 设备卡片：本机置顶（仅「本机」标记，点击不进详情）+ 其他设备，点击进
 *    设备详情页 —— 与侧边栏子菜单等价，给个更醒目的入口。
 */
const router = useRouter()
const {
  clientState,
  remoteDevices,
  devicesLoading,
  devicesError,
  applyingNetwork,
  configRefreshing,
  loginMode,
  directConfig,
  refreshClientState,
  loadRemoteDevices,
  refreshRemoteConfig,
  isDeviceOnline,
  peerDetailFor,
} = useRemoteClient()

/** 毫秒数转显示文本（与设备详情页同口径）；拿不到就给 `-`。 */
function formatLatency(ms: number | null | undefined) {
  if (ms == null || !Number.isFinite(ms)) {
    return '-'
  }
  return ms < 10 ? `${ms.toFixed(1)} ms` : `${Math.round(ms)} ms`
}

/** 除本机外的设备卡片数据源。 */
const otherDevices = computed(() => remoteDevices.value.filter(d => !d.is_self))

/**
 * 本机显示名：登录页输入的设备名 → Windows 主机名。
 *
 * 直接读本地配置，不发 RPC —— `client_state.device_name` 是 Rust 侧读的
 * Windows 主机名，不是登录页下发给 core 的 hostname。登录页设备名留空时
 * 提交逻辑已用主机名兜底写入配置，所以这里通常直接就有值。
 */
const selfName = computed(() =>
  directConfig.value?.device_name
  || clientState.value?.device_name
  || '',
)

/**
 * 本机卡片：两个模式都显示，点击不进详情（详情页是对端设备的概念）。
 * 名字用登录页设备名（本地配置，零 RPC）；虚拟 IP 直连取登录配置、注册表取快照。
 */
const selfDevice = computed<RemoteDevice | null>(() => {
  const name = selfName.value
  if (!name) {
    return null
  }
  const virtual_ip = loginMode.value === 'direct'
    ? (directConfig.value?.virtual_ip || '')
    : (clientState.value?.virtual_ip || '')
  return {
    device_id: clientState.value?.device_id || 'self',
    name,
    platform: '',
    virtual_ip,
    is_self: true,
  }
})

/** 卡片列表：本机置顶 + 其他设备。 */
const allDevices = computed(() => {
  const self = selfDevice.value
  return self ? [self, ...otherDevices.value] : [...otherDevices.value]
})

function openDevice(deviceId: string) {
  void router.push(`/device/${deviceId}`)
}

async function refreshAll() {
  await refreshClientState()
  await loadRemoteDevices()
}

/** 设备列表由心跳事件自动带回，这里只在进页和手动刷新时兜底拉一次。 */
onMounted(async () => {
  await refreshAll()
})
</script>

<template>
  <div class="devices-page flex-1 min-h-0 overflow-y-auto">
    <div class="mx-auto flex flex-col gap-5" style="max-width: 960px; padding: 20px">
      <!-- 基础信息：账号 / 服务器 / 虚拟 IP / 配置指纹。右上角「刷新配置」拉服务端配置并在变化时重建网络。 -->
      <section class="flex flex-col gap-3">
        <div class="flex items-center gap-3">
          <h2 class="m-0" style="font-size: 16px; font-weight: 600">基础信息</h2>
          <div class="flex-1"></div>
          <span v-if="applyingNetwork" class="text-secondary" style="font-size: 12px">正在重建网络…</span>
          <!-- 「刷新配置」是注册表概念（拉服务端下发配置），直连模式没有服务端可拉。 -->
          <Button v-if="loginMode === 'registry'" label="刷新配置" size="small" text :loading="configRefreshing"
            :disabled="!clientState?.logged_in" @click="refreshRemoteConfig" />
        </div>

        <!-- 直连模式：信息来自本地登录配置，没有账号/服务器/配置指纹这些概念。 -->
        <section v-if="loginMode === 'direct'" class="info-card grid gap-x-6 gap-y-2" style="font-size: 13px; grid-template-columns: minmax(88px, max-content) 1fr">
          <div class="text-secondary">模式</div>
          <div>直连（去中心化）</div>
          <div class="text-secondary">共享节点</div>
          <div class="font-mono break-all">{{ directConfig?.node || '-' }}</div>
          <div class="text-secondary">网络名</div>
          <div>{{ directConfig?.network_name || '-' }}</div>
          <div class="text-secondary">本机虚拟 IP</div>
          <div class="font-mono">{{ directConfig?.virtual_ip || '-' }}</div>
        </section>

        <div v-else-if="!clientState || !clientState.logged_in" class="text-secondary" style="font-size: 13px">
          尚未登录。请先返回登录页。
        </div>

        <section v-else class="info-card grid gap-x-6 gap-y-2" style="font-size: 13px; grid-template-columns: minmax(88px, max-content) 1fr">
          <div class="text-secondary">账号</div>
          <div>{{ clientState.username }}</div>
          <div class="text-secondary">服务器</div>
          <div class="break-all">{{ clientState.server_url }}</div>
          <div class="text-secondary">本机</div>
          <div>{{ selfName || '-' }}</div>
          <div class="text-secondary">虚拟 IP</div>
          <div class="font-mono">{{ clientState.virtual_ip || '-' }}</div>
          <div class="text-secondary">配置指纹</div>
          <div class="font-mono">{{ clientState.etag || '-' }}</div>
        </section>

        <Message v-if="clientState?.last_error" severity="warn" :closable="false">
          {{ clientState.last_error }}
        </Message>
      </section>

      <!-- 设备卡片：与左侧子菜单同源，点击进设备详情页 -->
      <section class="flex flex-col gap-3">
        <div class="flex items-center gap-3">
          <h2 class="m-0" style="font-size: 16px; font-weight: 600">我的设备</h2>
          <div class="flex-1"></div>
          <!-- 直连模式设备列表由路由表轮询自动刷新（5 秒），不提供手动刷新。 -->
          <Button v-if="loginMode === 'registry'" label="刷新" size="small" text :loading="devicesLoading"
            :disabled="!clientState?.logged_in" @click="loadRemoteDevices()" />
        </div>

        <Message v-if="devicesError && loginMode === 'registry'" severity="error" :closable="false">{{ devicesError }}</Message>

        <div class="grid grid-cols-2 gap-3">
          <!-- 本机卡片：仅标记、不可点击、不进详情；其余设备照常跳转。 -->
          <div
            v-for="d in allDevices"
            :key="`card-${d.device_id}`"
            class="device-card"
            :class="{ self: d.is_self }"
            :role="d.is_self ? undefined : 'button'"
            :tabindex="d.is_self ? -1 : 0"
            @click="!d.is_self && openDevice(d.device_id)"
            @keydown.enter="!d.is_self && openDevice(d.device_id)"
          >
            <div class="flex items-center">
              <span class="field-label text-secondary">名称：</span>
              <span class="truncate" style="font-weight: 500">{{ d.name || d.device_id.slice(0, 8) }}</span>
              <span v-if="d.is_self" class="tag self-tag ml-2">本机</span>
              <span v-else class="tag ml-2" :class="isDeviceOnline(d) ? 'online' : 'offline'">
                {{ isDeviceOnline(d) ? '在线' : '离线' }}
              </span>
            </div>
            <div class="text-secondary" style="font-size: 12px"><span class="field-label">虚拟 IP：</span><span class="font-mono">{{ stripIpPrefix(d.virtual_ip) || '-' }}</span></div>
            <div class="text-secondary" style="font-size: 12px"><span class="field-label">平台：</span>{{ platformFromVersion(d.version) }}</div>
            <div class="text-secondary" style="font-size: 12px"><span class="field-label">路由：</span>{{ peerDetailFor(d)?.route || '-' }}</div>
            <div class="text-secondary" style="font-size: 12px"><span class="field-label">延迟：</span>{{ formatLatency(peerDetailFor(d)?.latency_ms) }}</div>
          </div>
          <div
            v-if="!otherDevices.length && !devicesLoading"
            class="text-secondary col-span-2 py-6 text-center"
            style="font-size: 13px"
          >
            {{ loginMode === 'direct'
              ? '没有其他设备在线（直连模式列表只显示当前可达的对端）'
              : clientState?.logged_in ? '没有其他设备' : '尚未登录' }}
          </div>
        </div>
      </section>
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

.device-card {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 14px;
  border: 1px solid var(--p-content-border-color);
  border-radius: 8px;
  background: var(--p-content-background);
  font-size: 13px;
  cursor: pointer;
  transition: border-color 0.15s, background-color 0.15s;
}

.device-card:hover {
  border-color: var(--p-primary-color);
  background: var(--p-content-hover-background);
}

/* 本机卡片：不可交互，去掉手型和 hover 反馈。 */
.device-card.self {
  cursor: default;
}

.device-card.self:hover {
  border-color: var(--p-content-border-color);
  background: var(--p-content-background);
}

/* 卡片里的字段名统一宽度，让右侧的值在各行之间对齐。颜色沿用各自的 text-secondary。 */
.field-label {
  display: inline-block;
  flex-shrink: 0;
  width: 56px;
  font-size: 12px;
}

.tag.self-tag {
  color: var(--p-primary-color);
  border: 1px solid currentColor;
}

.tag {
  flex-shrink: 0;
  padding: 1px 8px;
  border-radius: 999px;
  font-size: 11px;
}

.tag.online {
  color: var(--p-green-500, #22c55e);
  border: 1px solid currentColor;
}

.tag.offline {
  color: var(--p-text-muted-color);
  border: 1px solid currentColor;
}
</style>
