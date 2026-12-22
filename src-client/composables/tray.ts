import { invoke } from '@tauri-apps/api/core'
import { CheckMenuItem, Menu, MenuItem, PredefinedMenuItem } from '@tauri-apps/api/menu'
import { TrayIcon } from '@tauri-apps/api/tray'
import { getCurrentWindow } from '@tauri-apps/api/window'
import {
  disable as disableAutostart,
  enable as enableAutostart,
  isEnabled as isAutostartEnabled,
} from '@tauri-apps/plugin-autostart'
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
 */
async function menuItems(labels?: TrayMenuLabels) {
  const l: TrayMenuLabels = labels ?? { show: 'Show / Hide', quit: 'Exit', autostart: 'Start at Login' }
  return [
    await MenuItemShow(l.show),
    await PredefinedMenuItem.new({ item: 'Separator' }),
    await MenuItemAutostart(l.autostart),
    await PredefinedMenuItem.new({ item: 'Separator' }),
    await MenuItemExit(l.quit),
  ]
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
  return await MenuItem.new({
    id: 'show',
    text,
    action: async () => {
      await toggleVisibility()
    },
  })
}

/**
 * 「开机启动」勾选项。
 *
 * 勾选状态每次都从插件回读（Windows 上是 `HKCU\...\Run` 里有没有本程序的项），
 * 不自己记一份，这样用户手动删了注册表项、或用别的工具关掉时，菜单还能对上。
 *
 * 点击后原生 check 项会自己翻转勾选，但失败时必须翻回去，所以这里显式
 * `setChecked` 一次目标值；失败则回读真实状态兜底。
 */
export async function MenuItemAutostart(text: string) {
  let checked = false
  try {
    checked = await isAutostartEnabled()
  }
  catch (error) {
    // 插件不可用（非桌面端 / 插件没注册）时不要炸，按未勾选显示。
    console.warn('读取开机启动状态失败:', error)
  }

  let item: CheckMenuItem | undefined
  const created = await CheckMenuItem.new({
    id: 'autostart',
    text,
    checked,
    action: async () => {
      try {
        const next = !(await isAutostartEnabled())
        if (next)
          await enableAutostart()
        else
          await disableAutostart()
        await item?.setChecked(next)
      }
      catch (error) {
        console.warn('切换开机启动失败:', error)
        await item?.setChecked(await isAutostartEnabled().catch(() => false))
      }
    },
  })
  // 先建再赋给闭包可见的变量：action 里要用到菜单项自身来纠正勾选状态。
  item = created
  return created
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
