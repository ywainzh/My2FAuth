import type { Update } from '@tauri-apps/plugin-updater'
import { defineStore } from 'pinia'
import { markRaw } from 'vue'
import { checkForUpdate, downloadAndInstallUpdate, getCurrentVersion } from '../api/updater'

type UpdateMode = 'idle' | 'checking' | 'available' | 'downloading' | 'installing' | 'error' | 'upToDate'

const toChineseError = (err: unknown) => {
  const text = String(err)
  const lower = text.toLowerCase()

  if (lower.includes('signature')) return '更新包签名校验失败'
  if (lower.includes('network') || lower.includes('fetch') || lower.includes('dns') || lower.includes('timed')) {
    return '无法连接更新服务器'
  }
  if (lower.includes('download')) return '更新包下载失败'
  if (lower.includes('install')) return '更新安装失败，请稍后重试'
  return text.startsWith('Error') ? '检查更新失败，请稍后重试' : text
}

export const useUpdateStore = defineStore('update', {
  state: () => ({
    mode: 'idle' as UpdateMode,
    checking: false,
    updateAvailable: false,
    currentVersion: '',
    latestVersion: '',
    date: '',
    notes: '',
    error: '',
    downloaded: 0,
    contentLength: undefined as number | undefined,
    percent: undefined as number | undefined,
    installing: false,
    skippedThisSession: false,
    dialogOpen: false,
    update: null as Update | null,
    lastCheckedAt: ''
  }),
  actions: {
    async loadCurrentVersion() {
      if (!this.currentVersion) this.currentVersion = await getCurrentVersion()
    },
    async check(options: { silent?: boolean; openDialog?: boolean } = {}) {
      if (this.checking || this.installing) return

      this.checking = true
      this.mode = 'checking'
      this.error = ''
      await this.loadCurrentVersion()

      try {
        const { update, info } = await checkForUpdate()
        this.update = update ? markRaw(update) : null
        this.currentVersion = info.currentVersion
        this.latestVersion = info.version ?? ''
        this.date = info.date ?? ''
        this.notes = info.body ?? ''
        this.updateAvailable = info.available
        this.lastCheckedAt = new Date().toLocaleString('zh-CN')

        if (info.available) {
          this.mode = 'available'
          if (!this.skippedThisSession || options.openDialog) this.dialogOpen = true
        } else {
          this.mode = 'upToDate'
          if (!options.silent) this.dialogOpen = true
        }
      } catch (err) {
        this.error = toChineseError(err)
        this.mode = 'error'
        if (!options.silent) this.dialogOpen = true
      } finally {
        this.checking = false
      }
    },
    async autoCheck() {
      if (import.meta.env.DEV || this.skippedThisSession) return
      window.setTimeout(() => {
        void this.check({ silent: true })
      }, 2000)
    },
    dismissForSession() {
      this.skippedThisSession = true
      this.dialogOpen = false
    },
    closeDialog() {
      if (this.installing) return
      this.dialogOpen = false
    },
    resetError() {
      this.error = ''
      if (this.mode === 'error') this.mode = 'idle'
    },
    async downloadAndInstall() {
      if (!this.update) {
        this.error = '没有可安装的更新'
        this.mode = 'error'
        this.dialogOpen = true
        return
      }

      this.mode = 'downloading'
      this.installing = true
      this.error = ''
      this.downloaded = 0
      this.contentLength = undefined
      this.percent = undefined

      try {
        await downloadAndInstallUpdate(this.update as Update, (progress) => {
          this.downloaded = progress.downloaded
          this.contentLength = progress.contentLength
          this.percent = progress.percent
        })
        this.mode = 'installing'
      } catch (err) {
        this.error = toChineseError(err)
        this.mode = 'error'
        this.installing = false
      }
    }
  }
})
