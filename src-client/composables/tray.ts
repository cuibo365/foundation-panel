import { invoke } from '@tauri-apps/api/core'
import { CheckMenuItem, Menu, MenuItem, PredefinedMenuItem } from '@tauri-apps/api/menu'
import { TrayIcon } from '@tauri-apps/api/tray'
import { getCurrentWindow } from '@tauri-apps/api/window'
import pkg from '~/../package.json'

const DEFAULT_TRAY_NAME = 'main'

interface TrayMenuLabels {
  show: string
  quit: string
  /** 「开机启动」勾选项文案。 */
  autostart: string
}

function usesUserTray() {
  return invoke<boolean>('uses_user_tray')
}

async function toggleVisibility() {
  if (await getCurrentWindow().isVisible()) {
    await getCurrentWindow().hide()
  }
  else {
    await getCurrentWindow().show()
    await getCurrentWindow().setFocus()
  }
}

export async function useTray(init: boolean = false, labels?: TrayMenuLabels) {
  let tray
  try {
    // The Linux user-session process owns the tray; never recreate it as root.
    if (await usesUserTray())
      return null

    tray = await TrayIcon.getById(DEFAULT_TRAY_NAME)
    if (!tray) {
      tray = await TrayIcon.new({
        tooltip: `easy-remote\n${pkg.version}`,
        title: `easy-remote\n${pkg.version}`,
        id: DEFAULT_TRAY_NAME,
        menu: await Menu.new({
          id: 'main',
          items: await menuItems(labels),
        }),
        action: async () => {
          toggleVisibility()
        },
      })
    }
  }
  catch (error) {
    console.warn('Error while creating tray icon:', error)
    return null
  }

  if (init) {
    tray.setTooltip(`easy-remote\n${pkg.version}`)
    tray.setMenuOnLeftClick(false)
    tray.setMenu(await Menu.new({
      id: 'main',
      items: await menuItems(labels),
    }))
  }

  return tray
}

/**
 * 托盘菜单项。`labels` 为空时用内置英文，传了就用调用方的文案（i18n）。
 * 显隐 / 开机启动 / 退出之间固定插分隔线，避免中文文案长短不一导致视觉上粘在一起。
 * 「开机启动」只在生产构建（vite build）出现：tauri dev（debug）下 Rust 侧
 * apply_auto_start 不写注册表，菜单留着只会显示与正式版不一致的假状态
 * （2026-12-24 debug 隐藏）。
 */
async function menuItems(labels?: TrayMenuLabels) {
  const l: TrayMenuLabels = labels ?? { show: 'Show / Hide', quit: 'Exit', autostart: 'Start at Login' }
  const items: Array<MenuItem | CheckMenuItem | PredefinedMenuItem> = [
    await MenuItemShow(l.show),
    await PredefinedMenuItem.new({ item: 'Separator' }),
  ]
  if (import.meta.env.PROD) {
    items.push(await MenuItemAutostart(l.autostart))
    items.push(await PredefinedMenuItem.new({ item: 'Separator' }))
  }
  items.push(await MenuItemExit(l.quit))
  return items
}

export async function generateMenuItem() {
  return await menuItems()
}

export async function MenuItemExit(text: string) {
  return await PredefinedMenuItem.new({
    text,
    item: 'Quit',
  })
}

export async function MenuItemShow(text: string) {
  // 动作由 Rust 侧 handle_tray_menu_event 的 "show" 分支处理：
  // 主窗口隐藏在托盘时 WebView 可能被 mem_adaptive 释放，JS 的 Channel 回调会失效。
  return await MenuItem.new({
    id: 'show',
    text,
  })
}

/**
 * 「开机启动」勾选项。
 *
 * 状态源是 panel 的组合语义（Rust 命令 `combined_auto_start_enabled`）：
 * 有受管 Sunshine 服务时看服务 StartType，否则看 panel 的 GUI Run 条目——
 * 与设置页同一套状态。动作在 Rust 侧（handle_tray_menu_event 的 "autostart"
 * 分支，原因同 MenuItemShow：WebView 被 mem_adaptive 释放后 JS 回调失效），
 * 点击后原生 check 项自己翻转勾选。
 */
export async function MenuItemAutostart(text: string) {
  let checked = false
  try {
    checked = await invoke<boolean>('combined_auto_start_enabled')
  }
  catch (error) {
    // 命令不可用时不要炸，按未勾选显示。
    console.warn('读取开机启动状态失败:', error)
  }

  return await CheckMenuItem.new({
    id: 'autostart',
    text,
    checked,
  })
}

export async function setTrayMenu(labels?: TrayMenuLabels) {
  const l: TrayMenuLabels = labels ?? { show: 'Show / Hide', quit: 'Exit', autostart: 'Start at Login' }
  if (await usesUserTray()) {
    // Linux 用户会话那条路由 Rust 建菜单，它的载荷只认 show / quit，
    // 多传字段会被反序列化丢掉，所以这里只挑这两个。
    await invoke('update_user_tray', {
      update: { type: 'menu', show: l.show, quit: l.quit },
    })
    return
  }
  const tray = await useTray()
  if (!tray)
    return
  const menu = await Menu.new({
    id: 'main',
    items: await menuItems(labels),
  })
  tray.setMenu(menu)
}

export async function setTrayRunState(isRunning: boolean = false) {
  if (await usesUserTray()) {
    await invoke('update_user_tray', { update: { type: 'run_state', running: isRunning } })
    return
  }
  const tray = await useTray()
  if (!tray)
    return
  tray.setIcon(isRunning ? 'icons/icon-inactive.ico' : 'icons/icon.ico')
}

export async function setTrayTooltip(tooltip: string) {
  if (tooltip) {
    const text = `easy-remote\n${pkg.version}\n${tooltip}`
    if (await usesUserTray()) {
      await invoke('update_user_tray', { update: { type: 'tooltip', tooltip: text } })
      return
    }
    const tray = await useTray()
    if (!tray)
      return
    tray.setTooltip(text)
    tray.setTitle(text)
  }
}
