<script setup lang="ts">
import { getCurrentWindow } from '@tauri-apps/api/window'
import { useTray } from '~/composables/tray'

const { t } = useI18n()

onBeforeMount(async () => {
  await getCurrentWindow().setTitle('easy-remote')

  // 托盘菜单必须在这里建好，不能只放在 network.vue 里。
  // 未登录时路由停在 /login，network.vue 根本不会挂载，托盘就只剩 Rust 侧建的那个
  // 空图标（没有 menu），用户没有任何入口退出进程，只能去任务管理器结束。
  // network.vue 里的 useTray(true) 会再执行一次，覆盖成同样的菜单，不会冲突。
  void useTray(true, { show: t('tray.show'), quit: t('tray.exit'), autostart: t('tray.autostart') })
})
</script>

<template>
  <!-- 默认提示走右下角；配对/进入桌面这类关键提示走居中实例（group 区分，
       PrimeVue 4 的 Toast 不支持按条消息指定 position）。 -->
  <Toast position="bottom-right" />
  <Toast position="center" group="center" />
  <!-- useConfirm().require() 的渲染容器。没有它 require 会静默无操作，
       确认框永远弹不出来（删除设备、network.vue 的两处确认都靠它）。 -->
  <ConfirmDialog />
  <RouterView />
</template>
