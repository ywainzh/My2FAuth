import { invoke } from '@tauri-apps/api/core'

export const setAutostart = (enabled: boolean) => invoke<boolean>('set_autostart', { enabled })

export const isAutostartEnabled = () => invoke<boolean>('is_autostart_enabled')

export const showMainWindow = () => invoke<void>('show_main_window')

export const hideToTray = () => invoke<void>('hide_to_tray')

export const quitApp = () => invoke<void>('quit_app')
