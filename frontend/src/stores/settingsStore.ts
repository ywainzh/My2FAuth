import { getCurrentWindow } from '@tauri-apps/api/window'
import { defineStore } from 'pinia'
import {
  createBackup,
  disableEncryption,
  enableEncryption,
  getBackupStatus,
  getSettings,
  listBackups,
  openBackupDir,
  updateSettings
} from '../api/settings'
import type { AppSettings, BackupRow, BackupStatus } from '../api/types'

const THEME_STORAGE_KEY = 'vaultick-theme'

export type ThemeMode = 'dark' | 'light'

const normalizeTheme = (value?: string | null): ThemeMode =>
  value === 'light' ? 'light' : 'dark'

export const applyThemeMode = (theme?: string | null): ThemeMode => {
  const mode = normalizeTheme(theme)
  if (typeof document !== 'undefined') {
    document.documentElement.dataset.theme = mode
  }
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem(THEME_STORAGE_KEY, mode)
  }
  try {
    void getCurrentWindow().setTheme(mode)
  } catch {
    // Ignore when running outside Tauri webview
  }
  return mode
}

export const getInitialTheme = (): ThemeMode => {
  if (typeof localStorage !== 'undefined') {
    const saved = localStorage.getItem(THEME_STORAGE_KEY)
    if (saved === 'light' || saved === 'dark') {
      return saved
    }
  }
  return 'dark'
}

export const useSettingsStore = defineStore('settings', {
  state: () => ({
    settings: undefined as AppSettings | undefined,
    backups: [] as BackupRow[],
    backupStatus: undefined as BackupStatus | undefined,
    theme: getInitialTheme() as ThemeMode,
    loading: false,
    error: undefined as string | undefined
  }),
  actions: {
    async load() {
      this.loading = true
      try {
        const [settingsData, backups, backupStatus] = await Promise.all([
          getSettings(),
          listBackups(),
          getBackupStatus()
        ])
        this.settings = settingsData
        this.backups = backups
        this.backupStatus = backupStatus
        const persisted =
          settingsData.theme === 'light' || settingsData.theme === 'dark'
            ? settingsData.theme
            : this.theme
        this.theme = applyThemeMode(persisted)
      } finally {
        this.loading = false
      }
    },
    async save(settings: AppSettings) {
      this.settings = await updateSettings(settings)
      if (this.settings.theme === 'light' || this.settings.theme === 'dark') {
        this.theme = applyThemeMode(this.settings.theme)
      }
    },
    async toggleTheme() {
      const next: ThemeMode = this.theme === 'dark' ? 'light' : 'dark'
      this.theme = applyThemeMode(next)
      if (this.settings) {
        this.settings = await updateSettings({
          ...this.settings,
          theme: next
        })
      }
    },
    async enable(password: string) {
      await enableEncryption(password)
    },
    async disable(password: string) {
      await disableEncryption(password)
    },
    async backup(reason = 'manual') {
      const created = await createBackup(reason)
      const [backups, backupStatus] = await Promise.all([listBackups(), getBackupStatus()])
      this.backups = backups
      this.backupStatus = backupStatus
      return created
    },
    async refreshBackupStatus() {
      this.backupStatus = await getBackupStatus()
      return this.backupStatus
    },
    async openBackupDir(path?: string) {
      await openBackupDir(path)
    }
  }
})
