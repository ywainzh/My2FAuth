<template>
  <div v-if="updates.dialogOpen" class="dialog-backdrop update-backdrop" @click.self="updates.closeDialog">
    <section class="update-dialog" role="dialog" aria-modal="true" aria-labelledby="update-title">
      <header class="dialog-header">
        <div>
          <span class="eyebrow">软件更新</span>
          <h2 id="update-title">{{ title }}</h2>
        </div>
        <button
          class="icon-button"
          type="button"
          :disabled="updates.installing"
          aria-label="关闭更新弹框"
          @click="updates.closeDialog"
        >
          <X :size="19" />
        </button>
      </header>

      <div class="update-dialog-body">
        <div class="update-version-line">
          <span>当前版本 {{ updates.currentVersion || '-' }}</span>
          <ArrowRight :size="16" />
          <strong>{{ updates.latestVersion || updates.currentVersion || '-' }}</strong>
        </div>

        <div v-if="updates.mode === 'checking'" class="update-status-card">
          <LoaderCircle :size="20" class="spin-icon" />
          正在检查更新...
        </div>

        <div v-else-if="updates.mode === 'upToDate'" class="update-status-card success">
          <CheckCircle2 :size="20" />
          当前已是最新版本
        </div>

        <div v-else-if="updates.mode === 'error'" class="update-status-card danger">
          <AlertCircle :size="20" />
          {{ updates.error || '检查更新失败，请稍后重试' }}
        </div>

        <div v-else-if="updates.mode === 'downloading' || updates.installing" class="update-download">
          <div class="progress-track">
            <div class="progress-fill" :style="{ width: `${updates.percent ?? 0}%` }"></div>
          </div>
          <span>{{ progressText }}</span>
        </div>

        <div v-if="updates.notes" class="update-notes">
          <strong>更新说明</strong>
          <p>{{ updates.notes }}</p>
        </div>
      </div>

      <div class="dialog-actions">
        <button
          class="secondary-button"
          type="button"
          :disabled="updates.installing"
          @click="updates.updateAvailable ? updates.dismissForSession() : updates.closeDialog()"
        >
          {{ updates.updateAvailable ? '稍后再说' : '关闭' }}
        </button>
        <button
          v-if="updates.updateAvailable"
          class="primary-button"
          type="button"
          :disabled="updates.installing"
          @click="updates.downloadAndInstall"
        >
          <Download :size="17" />
          {{ updates.installing ? '更新中...' : '立即更新' }}
        </button>
        <button v-else class="primary-button" type="button" :disabled="updates.checking" @click="updates.check({ openDialog: true })">
          <RefreshCw :size="17" />
          重新检查
        </button>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { AlertCircle, ArrowRight, CheckCircle2, Download, LoaderCircle, RefreshCw, X } from 'lucide-vue-next'
import { useUpdateStore } from '../../stores/updateStore'

const updates = useUpdateStore()

const title = computed(() => {
  if (updates.mode === 'upToDate') return '已经是最新版本'
  if (updates.mode === 'error') return updates.updateAvailable ? '更新失败' : '检查更新失败'
  if (updates.installing) return '正在安装更新'
  if (updates.updateAvailable) return `发现新版本 ${updates.latestVersion}`
  return '检查更新'
})

const formatSize = (bytes?: number) => {
  if (!bytes) return '-'
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`
  return `${(bytes / 1024 / 1024).toFixed(1)} MB`
}

const progressText = computed(() => {
  if (updates.mode === 'installing') return '正在安装更新，应用稍后会重启'
  const percent = updates.percent ?? 0
  return `${percent}% · ${formatSize(updates.downloaded)} / ${formatSize(updates.contentLength)}`
})
</script>
