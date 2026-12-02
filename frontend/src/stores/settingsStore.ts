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

export const useSettingsStore = defineStore('settings', {
  state: () => ({
    settings: undefined as AppSettings | undefined,
    backups: [] as BackupRow[],
    backupStatus: undefined as BackupStatus | undefined,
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
