<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import SideNav from '~/components/SideNav.vue'
import { useRemoteClient } from '~/composables/remote_client'

/**
 * 默认布局：左侧导航 + 右侧页面内容区。
 *
 * 导航放在这里而不是 `App.vue`，因为布局是唯一对所有页面都生效的层级；
 * 布局实例在路由切换时不会重建，所以 `client://config-changed` 这类
 * 全局事件也只注册一次（见 `useRemoteClient` 里的 `ensureListeners`）。
 */
const route = useRoute()
const showNav = computed(() => route.path !== '/login')

// 在这里注册全局事件监听，保证任何页面（含直接进 /）都能收到推送。
useRemoteClient()
</script>

<template>
  <div class="app-shell flex">
    <SideNav v-if="showNav" />
    <div class="app-body flex-1 flex flex-col min-w-0">
      <RouterView />
    </div>
  </div>
</template>

<style scoped>
.app-shell {
  height: 100vh;
  width: 100vw;
  overflow: hidden;
  /* 页面自绘背景：卡片外的边距区域原来透明，露出的是 Rust 侧 surface.rs
     给窗口刷的 boot 底色（#f6f6ff 淡紫，easy-remote 没这个机制所以是白）。
     跟主题走（浅色白/深色深灰），透明漏洞堵上，颜色与卡片同源。 */
  background: var(--p-content-background);
}

.app-body {
  min-height: 0;
}
</style>
