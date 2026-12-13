<template>
  <div class="settings-page">
    <section class="settings-list">
      <div class="settings-section">
        <div class="settings-section-heading settings-heading-compact">
          <h2>软件更新</h2>
          <span class="settings-version">My2FAuth {{ updates.currentVersion || '-' }}</span>
        </div>
        <div class="settings-row settings-update-row">
          <div class="settings-row-copy">
            <strong>{{ updateStatus }}</strong>
            <span>{{ updates.lastCheckedAt ? `上次检查：${updates.lastCheckedAt}` : '尚未检查' }}</span>
          </div>
          <div class="settings-actions">
            <button class="secondary-button" type="button" :disabled="updates.checking || updates.installing" @click="checkUpdate">
              <RefreshCw :size="17" />
              {{ updates.checking ? '检查中...' : '检查更新' }}
            </button>
            <button
              v-if="updates.updateAvailable"
              class="primary-button"
              type="button"
              :disabled="updates.installing"
              @click="updates.downloadAndInstall"
            >
              <Download :size="17" />
              立即更新
            </button>
          </div>
        </div>
        <div v-if="updates.updateAvailable && updates.error" class="settings-row danger-row">
          <div>
            <strong>更新失败</strong>
            <span>{{ updates.error }}</span>
          </div>
        </div>
      </div>

      <div v-if="settings.settings" class="settings-section">
        <div class="settings-section-heading settings-heading-compact">
          <h2>桌面行为</h2>
        </div>
        <label class="settings-row">
          <div class="settings-row-copy">
            <strong>开机自启</strong>
            <span>登录 Windows 后启动</span>
          </div>
          <input v-model="autostart" class="switch-input" type="checkbox" @change="setStartup(autostart)" />
        </label>
        <label class="settings-row">
          <div class="settings-row-copy">
            <strong>最小化到托盘</strong>
            <span>关闭窗口时保留在托盘</span>
          </div>
          <input v-model="settings.settings.minimizeToTray" class="switch-input" type="checkbox" @change="save(settings.settings)" />
        </label>
      </div>

      <div class="settings-section">
        <div class="settings-section-heading settings-heading-compact">
          <h2>安全与加密</h2>
          <span class="pill" :class="{ active: session.encryptionEnabled }">
            {{ session.encryptionEnabled ? '已启用' : '未启用' }}
          </span>
        </div>
        <div class="settings-row settings-password-row">
          <div class="settings-row-copy">
            <strong>主密码</strong>
            <span>用于保护本地密钥</span>
          </div>
          <input
            v-model="password"
            class="settings-password-input"
            type="password"
            autocomplete="current-password"
            aria-label="主密码"
            placeholder="输入主密码"
          />
          <div class="settings-actions">
            <button class="primary-button" type="button" @click="enable">
              <ShieldCheck :size="17" />
              启用
            </button>
            <button class="secondary-button" type="button" @click="disable">
              <ShieldOff :size="17" />
              关闭
            </button>
          </div>
        </div>
      </div>

      <IconLibrarySettings />

      <div class="settings-section">
        <div class="settings-section-heading settings-heading-compact">
          <div class="settings-backup-heading">
            <h2>本地备份</h2>
            <span class="settings-backup-formats">每次备份包含 SQLite 数据库 · JSON · 谷歌验证器二维码</span>
          </div>
          <button class="primary-button" type="button" :disabled="backingUp" @click="backup">
            <Archive :size="17" />
            {{ backingUp ? '备份中...' : '立即备份' }}
          </button>
        </div>
        <div class="settings-backups">
          <div v-if="latestBackup" class="backup-row">
            <strong>{{ backupReasonLabel(latestBackup.reason) }}</strong>
            <span>{{ formatBackupDate(latestBackup.createdAt) }}</span>
            <code :title="latestBackup.path">{{ backupFileName(latestBackup.path) }}</code>
            <button
              class="secondary-button backup-open-button"
              type="button"
              @click="openBackupFolder(latestBackup.path)"
            >
              <FolderOpen :size="15" />
              打开备份目录
            </button>
          </div>
          <p v-else class="muted">暂无备份记录。</p>
        </div>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { Archive, Download, FolderOpen, RefreshCw, ShieldCheck, ShieldOff } from 'lucide-vue-next'
import { isAutostartEnabled, setAutostart } from '../api/desktop'
import type { AppSettings } from '../api/types'
import { useBusStore } from '../stores/bus'
import { useSessionStore } from '../stores/sessionStore'
import { useSettingsStore } from '../stores/settingsStore'
import { useUpdateStore } from '../stores/updateStore'
import IconLibrarySettings from '../components/settings/IconLibrarySettings.vue'
import { backupReasonLabel } from '../utils/labels'

const settings = useSettingsStore()
const session = useSessionStore()
const updates = useUpdateStore()
const bus = useBusStore()
const autostart = ref(false)
const password = ref('')
const backingUp = ref(false)
const latestBackup = computed(() => settings.backups[0])

const updateStatus = computed(() => {
  if (updates.checking) return '检查中'
  if (updates.installing) return '更新中'
  if (updates.updateAvailable) return `可更新到 ${updates.latestVersion}`
  if (updates.mode === 'upToDate') return '已是最新'
  if (updates.mode === 'error') return '检查失败'
  return '未检查'
})

onMounted(async () => {
  await Promise.all([settings.load(), updates.loadCurrentVersion()])
  autostart.value = await isAutostartEnabled()
})

const checkUpdate = async () => {
  await updates.check({ openDialog: true })
}

const enable = async () => {
  await settings.enable(password.value)
  await session.refreshStatus()
  password.value = ''
  bus.notify('已启用加密', 'success')
}

const disable = async () => {
  await settings.disable(password.value)
  await session.refreshStatus()
  password.value = ''
  bus.notify('已关闭加密', 'success')
}

const backup = async () => {
  if (backingUp.value) return
  backingUp.value = true
  try {
    await settings.backup()
    bus.notify('多格式备份已创建（数据库 / JSON / 谷歌二维码）', 'success')
  } catch (error) {
    bus.notify(String(error), 'error')
  } finally {
    backingUp.value = false
  }
}

const openBackupFolder = async (path?: string) => {
  try {
    await settings.openBackupDir(path)
  } catch (error) {
    bus.notify(String(error), 'error')
  }
}

const formatBackupDate = (value: string) => {
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return value
  return new Intl.DateTimeFormat('zh-CN', {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit'
  }).format(date)
}

const backupFileName = (path: string) => path.split(/[\\/]/).pop() || path

const save = async (data: AppSettings) => {
  await settings.save(data)
}

const setStartup = async (enabled: boolean) => {
  autostart.value = await setAutostart(enabled)
}
</script>
