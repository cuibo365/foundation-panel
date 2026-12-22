import { networkInterfaces } from 'node:os'
import path from 'node:path'
import process from 'node:process'
import VueI18n from '@intlify/unplugin-vue-i18n/vite'
import { PrimeVueResolver } from '@primevue/auto-import-resolver'
import Vue from '@vitejs/plugin-vue'
import { containsCidr, parseCidr } from 'cidr-tools'
import { gateway4sync } from 'default-gateway'
import AutoImport from 'unplugin-auto-import/vite'
import Components from 'unplugin-vue-components/vite'
import VueMacros from 'unplugin-vue-macros/vite'
import { VueRouterAutoImports } from 'unplugin-vue-router'
import VueRouter from 'unplugin-vue-router/vite'
import { defineConfig } from 'vite'
import Layouts from 'vite-plugin-vue-layouts'

// 本配置从 easy-remote-client/vite.config.ts 原样迁移（2026-12-21 前端整体替代），
// 仅改路径：源码目录 src → src-client，其余（插件、端口、宏开关）保持一致。

function findIp(gateway: string) {
  // Look for the matching interface in all local interfaces
  console.log('gateway', gateway)
  for (const addresses of Object.values(networkInterfaces())) {
    if (!addresses)
      continue
    for (const { cidr } of addresses) {
      if (cidr && containsCidr(cidr, gateway)) {
        return parseCidr(cidr).ip
      }
    }
  }
}

const host = process.env.TAURI_DEV_HOST

// 关掉两个本项目用不到的 vue-macros 宏，详见下方 plugins 里 VueMacros 的注释。
// 类型定义没给 false 分支，但运行时 resolvePlugin 是 `if (!options) return`，
// 传 false 就是不注册该宏 —— 所以这里必须绕一层类型，不能直接写 false。
const disabledMacros = {
  setupComponent: false,
  reactivityTransform: false,
} as unknown as Parameters<typeof VueMacros>[0]

// https://vitejs.dev/config/
export default defineConfig(async () => ({
  resolve: {
    alias: {
      '~/': `${path.resolve(__dirname, 'src-client')}/`,
    },
  },
  plugins: [
    /**
     * ⚠️ 性能开关，别随手删。`...disabledMacros` 关掉的两个宏在本项目里【完全没用到】，
     * 保留开启会让 `vite build` 从 ~7s 变成 ~2min3s（实测占 88%）。
     *
     * 原因链（2026-11-28 用 node --cpu-prof 实测确认）：
     * easytier-frontend-lib 是 file: 依赖（npm 软链），vite 的 preserveSymlinks: false
     * 会把 id 解析成真实路径，该路径里没有 "node_modules" 字样，于是 1.42MB 的
     * 【预编译产物】被当成源码送进宏里逐 AST 节点白工。
     *
     * 以后真要用到这些语法，不要直接把 disabledMacros 删掉，正确做法是保留宏、
     * 改用对象形式覆盖 exclude 把 frontend-lib 排掉
     * （注意：对象形式是整体替换 exclude，必须自己补回 /node_modules/）：
     *   setupComponent: { exclude: [/node_modules/, /easytier-frontend-lib/] }
     *   reactivityTransform: { exclude: [/node_modules/, /easytier-frontend-lib/] }
     */
    VueMacros({
      ...disabledMacros,
      plugins: {
        vue: Vue({
          include: [/\.vue$/, /\.md$/],
        }),
      },
    }),

    // https://github.com/posva/unplugin-vue-router
    // routesFolder/layout 默认值是 src/，前端源码迁到 src-client 后必须显式指过去，
    // 否则路由表为空 → "No match found for location with path /" → 白屏
    VueRouter({
      extensions: ['.vue', '.md'],
      dts: 'src-client/typed-router.d.ts',
      routesFolder: 'src-client/pages',
    }),

    // https://github.com/JohnCampionJr/vite-plugin-vue-layouts
    // 注意选项名是复数 layoutsDirs/pagesDirs；默认值是 src/，不指过去页面就不会
    // 被包进 default 布局（表现为：页面能渲染、左侧导航消失）
    Layouts({
      layoutsDirs: 'src-client/layouts',
      pagesDirs: 'src-client/pages',
    }),

    // https://github.com/antfu/unplugin-auto-import
    AutoImport({
      imports: [
        'vue',
        'vue-i18n',
        'pinia',
        VueRouterAutoImports,
        {
          // add any other imports you were relying on
          'vue-router/auto': ['useLink'],
        },
      ],
      dts: 'src-client/auto-imports.d.ts',
      dirs: [
        'src-client/composables',
        'src-client/stores',
      ],
      vueTemplate: true,
    }),

    // https://github.com/antfu/unplugin-vue-components
    Components({
      // allow auto load markdown components under `./src/components/`
      extensions: ['vue', 'md'],
      // allow auto import and register components used in markdown
      include: [/\.vue$/, /\.vue\?vue/, /\.md$/],
      dts: 'src-client/components.d.ts',
      resolvers: [
        PrimeVueResolver(),
      ],
    }),

    // https://github.com/intlify/bundle-tools/tree/main/packages/unplugin-vue-i18n
    VueI18n({
      runtimeOnly: true,
      compositionOnly: true,
      fullInstall: true,
      include: [path.resolve(__dirname, 'locales/**')],
    }),

    // 已移除 vite-plugin-vue-devtools：它在 dev 时向页面底部正中注入一条悬浮浮层
    // （Vue 标志 + 组件检查两个圆钮），正好压住底部功能菜单，且 Tauri 窗口里
    // 用 F12 原生 devtools 已足够调试。如需临时恢复，加回插件并 import 即可。
  ],

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    // 必须显式绑 IPv4 回环。默认的 `host: false` 只绑 localhost，而 Windows 上
    // Node 解析 localhost 优先给 ::1 → vite 实际只监听 [::1]:1420，于是任何用
    // 127.0.0.1 去连的地方（dev.bat 的端口探测、WebView2 载入 devUrl）全部连不上。
    host: host || '127.0.0.1',
    strictPort: true,
    watch: {
      // 3. tell vite to ignore watching `src-tauri`
      ignored: ['**/src-tauri/**'],
    },
    hmr: host
      ? {
          protocol: 'ws',
          host: findIp(gateway4sync().gateway),
          port: 1430,
        }
      : undefined,
  },
}))
