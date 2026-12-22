import Aura from '@primeuix/themes/aura';
import PrimeVue from 'primevue/config';

import EasyTierFrontendLib, { I18nUtils } from 'easytier-frontend-lib';
import { createRouter, createWebHistory } from 'vue-router/auto';
import { routes } from 'vue-router/auto-routes';
import { setupLayouts } from 'virtual:generated-layouts';
import { invoke } from '@tauri-apps/api/core';
import App from '~/App.vue';

import 'easytier-frontend-lib/style.css';
import { ConfirmationService, DialogService, ToastService } from 'primevue';
import Tooltip from 'primevue/tooltip';
import type { RemoteDevice } from '~/composables/remote_client';
import { directSessionReady } from '~/composables/remote_client';
import '~/styles.css';


if (import.meta.env.PROD) {
  document.addEventListener('keydown', (event) => {
    if (
      event.key === 'F5'
      || (event.ctrlKey && event.key === 'r')
      || (event.metaKey && event.key === 'r')
    ) {
      event.preventDefault()
    }
  })

  document.addEventListener('contextmenu', (event) => {
    event.preventDefault()
  })
}

async function main() {
  // 界面语言强制中文：不读 localStorage 的 lang（语言切换入口早已删除，
  // 残留值可能还是 "en"）。loadLanguageAsync 内部会把 lang 覆盖写回 "cn"，
  // 因此存量环境也不用手动清 localStorage。
  await I18nUtils.loadLanguageAsync('cn')

  const app = createApp(App)

  const router = createRouter({
    history: createWebHistory(),
    // 必须包一层 setupLayouts，否则 src/layouts/default.vue 永远不会被渲染
    // （vite-plugin-vue-layouts 是靠改写路由表挂载布局的，不是靠 App.vue）。
    routes: setupLayouts(routes),
  })

  // 未登录一律回登录页。登录态由 Rust 侧（client_state）判定，看的是本地令牌。
  // 这里吞掉异常：非 Tauri 环境（浏览器直开）或命令缺失时放行，避免整页白屏。
  //
  // 首次导航落在根路径（启动软件的场景，不经过登录页）时，进第一个设备详情；
  // 没设备或拉取失败才留「全部设备」。只限首次——之后的显式导航（如点「全部设备」
  // 子菜单）必须放行，否则那个页面就永远到不了了。手动登录的落地逻辑在
  // login.vue 的 enterHome 里，两处行为一致。
  let isFirstNavigation = true
  router.beforeEach(async (to) => {
    if (to.path === '/login') {
      isFirstNavigation = false
      return true
    }
    // 直连模式：没有服务端可问，登录态就是 data.json 里 `direct.session_active`
    // 加配置是否齐全（见 remote_client.ts，判据与 Rust 侧 client_state.logged_in
    // 一致）。首次导航不重定向到设备详情——设备列表要等路由表轮询合成，
    // 先落「全部设备」，列表回来后用户自行进入。
    if (await directSessionReady()) {
      isFirstNavigation = false
      return true
    }
    try {
      const state = await invoke<{ logged_in: boolean }>('client_state')
      if (!state.logged_in) {
        return '/login'
      }
      if (isFirstNavigation && to.path === '/') {
        isFirstNavigation = false
        try {
          const devices = await invoke<RemoteDevice[]>('client_list_devices')
          const first = devices.find(d => !d.is_self)
          if (first) {
            return `/device/${first.device_id}`
          }
        }
        catch {
          // 列表拉取失败就留在全部设备页，不拦导航。
        }
        return true
      }
    }
    catch {
      return true
    }
    isFirstNavigation = false
    return true
  })

  app.use(router)
  app.use(createPinia())
  app.use(EasyTierFrontendLib)
  // app.use(i18n, { useScope: 'global' })
  app.use(PrimeVue, {
    theme: {
      preset: Aura,
      options: {
        prefix: 'p',
        darkModeSelector: 'system',
        cssLayer: {
          name: 'primevue',
          order: 'tailwind-base, primevue, tailwind-utilities',
        },
      },
    },
  })
  app.use(ToastService)
  app.use(DialogService)
  app.use(ConfirmationService)
  // 参数说明角标（streaming.vue 等页面标题后的 ? 图标悬浮提示）。
  app.directive('tooltip', Tooltip)
  app.mount('#app')
}

main()
