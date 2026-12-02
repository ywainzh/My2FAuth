import type { Update } from '@tauri-apps/plugin-updater'
import { defineStore } from 'pinia'
import { markRaw } from 'vue'
import { checkForUpdate, downloadAndInstallUpdate, getCurrentVersion } from '../api/updater'

type UpdateMode = 'idle' | 'checking' | 'available' | 'downloading' | 'installing' | 'error' | 'upToDate'
type UpdateStage = 'check' | 'install'

const toChineseError = (err: unknown, stage: UpdateStage) => {
  const text = String(err)
  const lower = text.toLowerCase()

  if (lower.includes('signature')) return '更新包签名校验失败'
  if (
    lower.includes('network') ||
    lower.includes('fetch') ||
    lower.includes('dns') ||
    lower.includes('timed') ||
    lower.includes('connect') ||
    lower.includes('sending request')
  ) {
    return '无法连接更新服务器'
  }
  if (stage === 'install') {
    if (lower.includes('download')) return '更新包下载失败'
    if (lower.includes('install')) return '更新安装失败，请稍后重试'
    return '更新失败，请稍后重试'
  }
  return '检查更新失败，请稍后重试'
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

      const previousMode: UpdateMode =
        this.mode === 'checking' || this.mode === 'error'
          ? this.lastCheckedAt
            ? 'upToDate'
            : 'idle'
          : this.mode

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
        if (options.silent) {
          this.error = ''
          this.mode = previousMode
        } else {
          this.error = toChineseError(err, 'check')
          this.mode = 'error'
          this.dialogOpen = true
        }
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
      if (!this.updateAvailable && this.mode === 'error') {
        this.error = ''
        this.mode = this.lastCheckedAt ? 'upToDate' : 'idle'
      }
    },
    resetError() {
      this.error = ''
      if (this.mode === 'error') this.mode = this.lastCheckedAt ? 'upToDate' : 'idle'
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
        this.error = toChineseError(err, 'install')
        this.mode = 'error'
        this.installing = false
      }
    }
  }
})
