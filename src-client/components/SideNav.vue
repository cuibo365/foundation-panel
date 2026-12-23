<script setup lang="ts">
import { useToast } from 'primevue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import { useRemoteClient } from '~/composables/remote_client'

/**
 * 左侧导航栏。
 *
 * 四个一级入口：我的设备 / 控制端设置 / 被控端设置 / 网络调试。
 * 原「网络管理」页（标准模式的只读配置查看）已随注册表链路一起移除——
 * 新版本只有直连模式，组网配置在登录页定死，没有可管理的配置。
 * 「我的设备」带子菜单：「全部设备」（落地页，登录后两种模式都默认落在它，
 * 所以排在子菜单第一位）+ 除本机外的所有设备。点整个菜单行 = 展开/收缩 +
 * 跳转第一个子项（有设备进第一个设备详情，没设备进全部设备页）。
 * 设备列表没就绪时不渲染子菜单、点击也不跳转——这时既不知道
 * 第一个设备是谁，「全部设备」兜底也不成立。
 *
 * 设备状态直接用 `useRemoteClient()` 的共享缓存（标准模式 60 秒同步、
 * 直连模式 5 秒路由表轮询），与设备详情页看到的是同一份数据，
 * 子菜单不自己轮询。
 */
const route = useRoute()
const router = useRouter()
const { clientState, remoteDevices, devicesLoaded, logoutClient, isDeviceOnline, loginMode, directConfig } = useRemoteClient()
const toast = useToast()

/** 底部身份行：标准模式显示账号，直连模式显示网络名。 */
const displayName = computed(() =>
  loginMode.value === 'direct'
    ? (directConfig.value?.network_name || '')
    : (clientState.value?.username || ''),
)

/** 子菜单展开状态：默认展开，收起后图标随状态翻转。 */
const devicesExpanded = ref(true)

/** 除本机外的设备（子菜单数据源）。 */
const otherDevices = computed(() => remoteDevices.value.filter(d => !d.is_self))

/**
 * 点「我的设备」的目标：第一个设备详情；一台设备都没有时回落全部设备页。
 *
 * 服务端还没返回列表（devicesLoaded=false）时返回 null：此时不知道第一个
 * 设备是谁，也不该把「全部设备」当结论，点了只展开/收缩、不跳转。
 */
const devicesFirstTarget = computed<string | null>(() => {
  if (!devicesLoaded.value) {
    return null
  }
  const first = otherDevices.value[0]
  return first ? `/device/${first.device_id}` : '/'
})

/** 菜单行点击：展开/收缩；列表已加载才顺带进入第一个子项。 */
function onDevicesHeader() {
  devicesExpanded.value = !devicesExpanded.value
  const target = devicesFirstTarget.value
  if (target) {
    void router.push(target)
  }
}

/** 当前路由是不是某个设备详情页，用来高亮对应子项。 */
function isDeviceActive(deviceId: string) {
  return route.name === '/device/[id]' && route.params.id === deviceId
}

/** 一级菜单是否高亮：精确匹配或前缀匹配。 */
function isActive(path: string) {
  if (path === '/') {
    return route.path === '/'
  }
  return route.path === path || route.path.startsWith(`${path}/`)
}

const devicesActive = computed(() => route.path === '/' || route.name === '/device/[id]')

async function onLogout() {
  await logoutClient()
  toast.add({ severity: 'secondary', summary: '已退出登录', life: 2000 })
}
</script>

<template>
  <aside class="side-nav flex flex-col">
    <!-- 顶部不再放品牌文字：窗口标题栏已经显示 easy-remote，重复。
         py-2 顶替原来 brand 块提供的上边距，避免第一项贴住窗口边缘。 -->
    <nav class="flex-1 overflow-y-auto px-2 py-2">
      <!-- 我的设备（含设备子菜单）：整行可点，展开/收缩 + 进第一个子项 -->
      <div class="nav-group">
        <div
          class="nav-item clickable"
          :class="{ active: devicesActive }"
          role="button"
          tabindex="0"
          @click="onDevicesHeader"
          @keydown.enter="onDevicesHeader"
        >
          <span class="flex-1">我的设备</span>
          <i
            class="pi text-[10px] opacity-60"
            :class="devicesExpanded ? 'pi-chevron-down' : 'pi-chevron-right'"
          />
        </div>
        <!-- 服务端返回列表之前不渲染子菜单：没有设备数据时「全部设备」兜底
             会让整行点击先进兜底页，列表回来也不会切过去。 -->
        <div v-if="devicesExpanded && devicesLoaded" class="submenu">
          <!-- 全部设备居首：它是落地页（登录后两种模式都落这里），排第一
               与默认选中状态一致，设备条目跟在后面。 -->
          <RouterLink
            to="/"
            class="nav-subitem"
            :class="{ active: route.path === '/' }"
          >
            <i class="pi pi-th-large subitem-icon" />
            <span class="flex-1">全部设备</span>
          </RouterLink>
          <RouterLink
            v-for="d in otherDevices"
            :key="d.device_id"
            :to="`/device/${d.device_id}`"
            class="nav-subitem"
            :class="{ active: isDeviceActive(d.device_id) }"
          >
            <span
              class="dot"
              :class="isDeviceOnline(d) ? 'online' : 'offline'"
              :title="isDeviceOnline(d) ? '在线' : '离线'"
            />
            <span class="flex-1 truncate">{{ d.name || d.device_id.slice(0, 8) }}</span>
          </RouterLink>
        </div>
      </div>

      <RouterLink to="/streaming-controller" class="nav-item" :class="{ active: isActive('/streaming-controller') }">
        控制端设置
      </RouterLink>
      <RouterLink to="/streaming-host" class="nav-item" :class="{ active: isActive('/streaming-host') }">
        被控端设置
      </RouterLink>
      <RouterLink to="/network" class="nav-item" :class="{ active: isActive('/network') }">
        网络管理
      </RouterLink>
      <RouterLink to="/logs" class="nav-item" :class="{ active: isActive('/logs') }">
        日志管理
      </RouterLink>
    </nav>

    <!-- 底部：账号与退出 -->
    <div class="footer px-3 py-3 flex flex-col gap-2">
      <span v-if="displayName" class="username truncate">{{ displayName }}</span>
      <Button label="退出登录" size="small" text severity="secondary" @click="onLogout" />
    </div>
  </aside>
</template>

<style scoped>
.side-nav {
  flex-shrink: 0;
  width: 208px;
  border-right: 1px solid var(--p-content-border-color);
  background: var(--p-content-background);
}

.nav-item {
  display: flex;
  align-items: center;
  gap: 6px;
  margin: 2px 0;
  padding: 7px 10px;
  border-radius: 6px;
  font-size: 13px;
  color: var(--p-text-muted-color);
  text-decoration: none;
  transition: background-color 0.15s, color 0.15s;
}

.nav-item:hover {
  background: var(--p-content-hover-background);
  color: var(--p-text-color);
}

.nav-item.active {
  background: var(--p-highlight-background);
  color: var(--p-highlight-color);
  font-weight: 500;
}

/* 「我的设备」是 div 而非 RouterLink，补上按钮该有的指针与键盘焦点。 */
.nav-item.clickable {
  cursor: pointer;
  user-select: none;
}

.nav-item.clickable:focus-visible {
  outline: 1px solid var(--p-focus-ring-color);
}

.submenu {
  margin: 0 0 4px 10px;
  padding-left: 10px;
  border-left: 1px solid var(--p-content-border-color);
}

.nav-subitem {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 5px 8px;
  border-radius: 6px;
  font-size: 12px;
  color: var(--p-text-muted-color);
  text-decoration: none;
}

.nav-subitem:hover {
  background: var(--p-content-hover-background);
  color: var(--p-text-color);
}

.nav-subitem.active {
  background: var(--p-highlight-background);
  color: var(--p-highlight-color);
}

/* 「全部设备」兜底项的图标，替代设备项里的在线圆点。 */
.subitem-icon {
  font-size: 11px;
  opacity: 0.6;
}

.dot {
  flex-shrink: 0;
  width: 6px;
  height: 6px;
  border-radius: 50%;
}

.dot.online {
  background: var(--p-green-500, #22c55e);
}

.dot.offline {
  background: var(--p-text-muted-color);
  opacity: 0.5;
}

.footer {
  border-top: 1px solid var(--p-content-border-color);
}

.username {
  font-size: 13px;
  color: var(--p-text-muted-color);
}
</style>
