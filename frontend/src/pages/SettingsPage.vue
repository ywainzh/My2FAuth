<template>
  <div class="settings-page">
    <section class="settings-list">
      <div class="settings-section">
        <div class="settings-section-heading">
          <span class="eyebrow">Release</span>
          <h2>软件更新</h2>
        </div>
        <div class="settings-row">
          <div>
            <strong>当前版本</strong>
            <span>My2FAuth {{ updates.currentVersion || '-' }}</span>
          </div>
          <span class="settings-status">{{ updateStatus }}</span>
        </div>
        <div class="settings-row">
          <div>
            <strong>检查更新</strong>
            <span>{{ updates.lastCheckedAt ? `上次检查：${updates.lastCheckedAt}` : '从 GitHub Release 检查最新版本。' }}</span>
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
        <div v-if="updates.error" class="settings-row danger-row">
          <div>
            <strong>更新失败</strong>
            <span>{{ updates.error }}</span>
          </div>
        </div>
      </div>

      <div v-if="settings.settings" class="settings-section">
        <div class="settings-section-heading">
          <span class="eyebrow">Windows</span>
          <h2>桌面行为</h2>
        </div>
        <label class="settings-row">
          <div>
            <strong>开机自启</strong>
            <span>登录 Windows 后自动启动 My2FAuth。</span>
          </div>
          <input v-model="autostart" class="switch-input" type="checkbox" @change="setStartup(autostart)" />
        </label>
        <label class="settings-row">
          <div>
            <strong>最小化到托盘</strong>
            <span>关闭或最小化窗口时保留在系统托盘中。</span>
          </div>
          <input v-model="settings.settings.minimizeToTray" class="switch-input" type="checkbox" @change="save(settings.settings)" />
        </label>
      </div>

      <div class="settings-section">
        <div class="settings-section-heading">
          <span class="eyebrow">静态数据</span>
          <h2>安全与加密</h2>
        </div>
        <div class="settings-row">
          <div>
            <strong>主密码加密</strong>
            <span>开启后将密钥字段以应用层加密形式保存。</span>
          </div>
          <span class="pill" :class="{ active: session.encryptionEnabled }">
            {{ session.encryptionEnabled ? '已启用' : '未启用' }}
          </span>
        </div>
        <div class="settings-row settings-row-input">
          <label>
            主密码
            <input v-model="password" type="password" autocomplete="current-password" placeholder="输入主密码" />
          </label>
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

      <div class="settings-section">
        <div class="settings-section-heading">
          <span class="eyebrow">本地副本</span>
          <h2>本地备份</h2>
        </div>
        <div class="settings-row">
          <div>
            <strong>立即备份</strong>
            <span>创建当前 SQLite 数据库的本地备份。</span>
          </div>
          <button class="primary-button" type="button" @click="backup">
            <Archive :size="17" />
            立即备份
          </button>
        </div>
        <div class="settings-backups">
          <div v-for="backupItem in settings.backups" :key="backupItem.id" class="backup-row">
            <strong>{{ backupReasonLabel(backupItem.reason) }}</strong>
            <span>{{ backupItem.path }}</span>
          </div>
          <p v-if="settings.backups.length === 0" class="muted">暂无备份记录。</p>
        </div>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { Archive, Download, RefreshCw, ShieldCheck, ShieldOff } from 'lucide-vue-next'
import { isAutostartEnabled, setAutostart } from '../api/desktop'
import type { AppSettings } from '../api/types'
import { useBusStore } from '../stores/bus'
import { useSessionStore } from '../stores/sessionStore'
import { useSettingsStore } from '../stores/settingsStore'
import { useUpdateStore } from '../stores/updateStore'
import { backupReasonLabel } from '../utils/labels'

const settings = useSettingsStore()
const session = useSessionStore()
const updates = useUpdateStore()
const bus = useBusStore()
const autostart = ref(false)
const password = ref('')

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
  await settings.backup()
  bus.notify('备份已创建', 'success')
}

const save = async (data: AppSettings) => {
  await settings.save(data)
}

const setStartup = async (enabled: boolean) => {
  autostart.value = await setAutostart(enabled)
}
</script>
