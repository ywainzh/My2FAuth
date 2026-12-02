import { defineStore } from 'pinia'
import {
  createBackup,
  disableEncryption,
  enableEncryption,
  getSettings,
  listBackups,
  openBackupDir,
  updateSettings
} from '../api/settings'
import type { AppSettings, BackupRow } from '../api/types'

export const useSettingsStore = defineStore('settings', {
  state: () => ({
    settings: undefined as AppSettings | undefined,
    backups: [] as BackupRow[],
    loading: false,
    error: undefined as string | undefined
  }),
  actions: {
    async load() {
      this.loading = true
      try {
        this.settings = await getSettings()
        this.backups = await listBackups()
      } finally {
        this.loading = false
      }
    },
    async save(settings: AppSettings) {
      this.settings = await updateSettings(settings)
    },
    async enable(password: string) {
      await enableEncryption(password)
    },
    async disable(password: string) {
      await disableEncryption(password)
    },
    async backup(reason = 'manual') {
      await createBackup(reason)
      this.backups = await listBackups()
    },
    async openBackupDir(path?: string) {
      await openBackupDir(path)
    }
  }
})
