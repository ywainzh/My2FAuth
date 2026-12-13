<template>
  <div class="management-page">
    <section class="management-panel">
      <header class="management-heading">
        <div>
          <UiHeading as="h2" variant="section">账号管理</UiHeading>
        </div>
        <UiMono v-if="!loading" class="management-count" variant="metric">{{ managedAccounts.length }} 个账号</UiMono>
      </header>

      <div v-if="loading" class="management-state" role="status">
        <LoaderCircle :size="22" class="spin-icon" />
        正在读取账号...
      </div>
      <div v-else-if="loadError" class="management-state error-text" role="alert">{{ loadError }}</div>
      <div v-else-if="managedAccounts.length === 0" class="management-empty">
        <strong>还没有可管理的账号</strong>
        <span>添加账号后，可在这里生成迁移二维码、下载 JSON 或删除账号。</span>
      </div>
      <div v-else class="management-account-list">
        <article
          v-for="account in managedAccounts"
          :key="account.id"
          class="management-account-row"
        >
          <div class="management-account-main">
            <div class="management-account-identity">
              <div
                class="account-icon management-account-icon"
                :class="{ custom: providerFor(account).id === 'custom' }"
                :style="{
                  color: providerFor(account).color,
                  background: providerFor(account).background
                }"
              >
                <img
                  v-if="providerFor(account).logoUrl"
                  :src="providerFor(account).logoUrl"
                  :alt="providerFor(account).name"
                />
                <template v-else>{{ providerFor(account).logoText }}</template>
              </div>
              <div class="management-account-copy">
                <strong :title="displayService(account.service)">{{ displayService(account.service) }}</strong>
                <span :title="account.accountName">{{ account.accountName }}</span>
              </div>
            </div>

            <UiMono class="management-type-badge" variant="badge">{{ account.otpType.toUpperCase() }}</UiMono>

            <div class="management-account-actions">
              <button
                class="icon-button management-action-button google-qr-button"
                type="button"
                :disabled="Boolean(googleQrReason(account))"
                :title="googleQrReason(account) || 'Google Authenticator 专用二维码'"
                :aria-label="googleQrReason(account) || '显示 Google Authenticator 专用二维码'"
                aria-haspopup="dialog"
                @click="toggleQr(account, 'google_migration')"
              >
                <LoaderCircle
                  v-if="qrLoadingKey === qrKey(account.id, 'google_migration')"
                  :size="17"
                  class="spin-icon"
                />
                <span v-else class="google-qr-icon" aria-hidden="true">
                  <QrCode :size="18" />
                  <img :src="googleLogo" alt="" />
                </span>
              </button>
              <button
                class="icon-button management-action-button"
                type="button"
                title="其他 2FA 软件通用二维码"
                aria-label="显示其他 2FA 软件通用二维码"
                aria-haspopup="dialog"
                @click="toggleQr(account, 'otp_auth')"
              >
                <LoaderCircle
                  v-if="qrLoadingKey === qrKey(account.id, 'otp_auth')"
                  :size="17"
                  class="spin-icon"
                />
                <QrCode v-else :size="18" />
              </button>
              <button
                class="icon-button management-action-button"
                type="button"
                title="下载账号 JSON"
                aria-label="下载账号 JSON"
                :disabled="exportingId === account.id"
                @click="downloadAccount(account)"
              >
                <LoaderCircle v-if="exportingId === account.id" :size="17" class="spin-icon" />
                <Download v-else :size="18" />
              </button>
              <button
                class="icon-button management-action-button danger"
                type="button"
                title="删除账号"
                aria-label="删除账号"
                @click="requestDelete(account)"
              >
                <Trash2 :size="18" />
              </button>
            </div>
          </div>

        </article>
      </div>
    </section>

    <ManagementQrDialog
      :open="Boolean(selectedQr)"
      :account="activeQrAccount"
      :loading="Boolean(qrLoadingKey)"
      :error="qrError"
      :data-url="qrDataUrl"
      @close="closeQr"
    />

    <DeleteAccountDialog
      :account="deleteCandidate"
      :deleting="deletingId === deleteCandidate?.id"
      :backing-up="backingUpBeforeDelete"
      :checking-backup="checkingBackupBeforeDelete"
      :backup-status="deleteBackupStatus"
      @cancel="closeDeleteDialog"
      @confirm="confirmDelete"
      @backup-and-confirm="backupAndConfirmDelete"
      @open-backup="openBackupFolder"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { Download, LoaderCircle, QrCode, Trash2 } from 'lucide-vue-next'
import { deleteAccounts, getAccountQr, listAccounts } from '../api/accounts'
import { exportAccounts } from '../api/importExport'
import { getBackupStatus, openBackupDir } from '../api/settings'
import type { AccountQrFormat, AccountSummary, BackupStatus } from '../api/types'
import DeleteAccountDialog from '../components/accounts/DeleteAccountDialog.vue'
import ManagementQrDialog from '../components/accounts/ManagementQrDialog.vue'
import UiHeading from '../components/ui/UiHeading.vue'
import UiMono from '../components/ui/UiMono.vue'
import { pickAccountExportPath } from '../composables/useDialog'
import { useBusStore } from '../stores/bus'
import { useSettingsStore } from '../stores/settingsStore'
import { useIconStore } from '../stores/iconStore'
import { displayService } from '../utils/format'
import googleLogo from '../assets/providers/google.svg'

type QrSelection = {
  accountId: number
  format: AccountQrFormat
}

const bus = useBusStore()
const settings = useSettingsStore()
const managedAccounts = ref<AccountSummary[]>([])
const loading = ref(true)
const loadError = ref('')
const selectedQr = ref<QrSelection>()
const qrDataUrl = ref('')
const qrError = ref('')
const qrLoadingKey = ref('')
const exportingId = ref<number>()
const deletingId = ref<number>()
const deleteCandidate = ref<AccountSummary>()
const checkingBackupBeforeDelete = ref(false)
const backingUpBeforeDelete = ref(false)
const deleteBackupStatus = ref<BackupStatus>()

const activeQrAccount = computed(() =>
  selectedQr.value ? managedAccounts.value.find((account) => account.id === selectedQr.value?.accountId) : undefined
)

onMounted(loadManagedAccounts)

async function loadManagedAccounts() {
  loading.value = true
  loadError.value = ''
  try {
    managedAccounts.value = await listAccounts({ includeOtp: false })
  } catch (error) {
    loadError.value = String(error)
  } finally {
    loading.value = false
  }
}

const iconStore = useIconStore()
const providerFor = (account: AccountSummary) =>
  iconStore.resolveProvider(displayService(account.service), account.iconId)

const qrKey = (accountId: number, format: AccountQrFormat) => `${accountId}:${format}`

const isQrActive = (accountId: number, format: AccountQrFormat) =>
  selectedQr.value?.accountId === accountId && selectedQr.value.format === format

const googleQrReason = (account: AccountSummary) => {
  if (account.otpType === 'steam') return 'Google Authenticator 不支持 Steam Guard，请使用通用二维码'
  if (![6, 8].includes(account.digits)) return 'Google Authenticator 专用迁移仅支持 6 位或 8 位验证码'
  if (account.otpType === 'totp' && (account.period ?? 30) !== 30) {
    return 'Google Authenticator 专用迁移仅支持 30 秒 TOTP 周期'
  }
  return ''
}

const toggleQr = async (account: AccountSummary, format: AccountQrFormat) => {
  if (format === 'google_migration' && googleQrReason(account)) return
  if (isQrActive(account.id, format)) {
    closeQr()
    return
  }

  const key = qrKey(account.id, format)
  selectedQr.value = { accountId: account.id, format }
  qrDataUrl.value = ''
  qrError.value = ''
  qrLoadingKey.value = key
  try {
    const result = await getAccountQr(account.id, format)
    if (isQrActive(account.id, format)) qrDataUrl.value = result.dataUrl
  } catch (error) {
    if (isQrActive(account.id, format)) qrError.value = String(error)
  } finally {
    if (qrLoadingKey.value === key) qrLoadingKey.value = ''
  }
}

const closeQr = () => {
  selectedQr.value = undefined
  qrDataUrl.value = ''
  qrError.value = ''
  qrLoadingKey.value = ''
}

const downloadAccount = async (account: AccountSummary) => {
  exportingId.value = account.id
  try {
    const destination = await pickAccountExportPath(defaultExportName(account))
    if (!destination) return
    await exportAccounts({
      ids: [account.id],
      format: 'two_f_auth_json',
      destination,
      includeIcons: true
    })
    bus.notify('账号 JSON 已导出，请妥善保管', 'success')
  } catch (error) {
    bus.notify(String(error), 'error')
  } finally {
    exportingId.value = undefined
  }
}

const requestDelete = async (account: AccountSummary) => {
  deleteCandidate.value = account
  deleteBackupStatus.value = undefined
  checkingBackupBeforeDelete.value = true
  try {
    const status = await getBackupStatus()
    if (deleteCandidate.value?.id === account.id) {
      deleteBackupStatus.value = status
    }
  } catch {
    if (deleteCandidate.value?.id === account.id) {
      deleteBackupStatus.value = {
        hasUpToDateBackup: false,
        reason: 'never',
        latestBackup: null,
        accountCount: managedAccounts.value.length
      }
    }
  } finally {
    if (deleteCandidate.value?.id === account.id) {
      checkingBackupBeforeDelete.value = false
    }
  }
}

const closeDeleteDialog = () => {
  if (backingUpBeforeDelete.value || deletingId.value !== undefined) return
  deleteCandidate.value = undefined
  deleteBackupStatus.value = undefined
  checkingBackupBeforeDelete.value = false
}

const openBackupFolder = async (path?: string) => {
  try {
    await openBackupDir(path)
  } catch (error) {
    bus.notify(String(error), 'error')
  }
}

const executeDelete = async (account: AccountSummary, successMessage: string) => {
  deletingId.value = account.id
  try {
    await deleteAccounts([account.id])
    managedAccounts.value = managedAccounts.value.filter((item) => item.id !== account.id)
    if (selectedQr.value?.accountId === account.id) closeQr()
    deleteCandidate.value = undefined
    deleteBackupStatus.value = undefined
    bus.notify(successMessage, 'success')
  } catch (error) {
    bus.notify(String(error), 'error')
  } finally {
    deletingId.value = undefined
  }
}

const confirmDelete = async () => {
  const account = deleteCandidate.value
  if (!account) return
  await executeDelete(account, '账号已删除')
}

const backupAndConfirmDelete = async () => {
  const account = deleteCandidate.value
  if (!account || backingUpBeforeDelete.value || deletingId.value !== undefined) return
  backingUpBeforeDelete.value = true
  try {
    await settings.backup('before-delete')
  } catch (error) {
    bus.notify(`备份失败，已取消删除：${String(error)}`, 'error')
    backingUpBeforeDelete.value = false
    return
  }
  backingUpBeforeDelete.value = false
  await executeDelete(account, '已自动多格式备份并删除账号')
}

const defaultExportName = (account: AccountSummary) => {
  const source = `${displayService(account.service, 'account')}-${account.accountName}`
  const safeName = source
    .normalize('NFKC')
    .replace(/[<>:"/\\|?*\u0000-\u001F]/g, '-')
    .replace(/\s+/g, '-')
    .replace(/-+/g, '-')
    .replace(/^[.\s-]+|[.\s-]+$/g, '')
    .slice(0, 80)
  return `vaultick-${safeName || `account-${account.id}`}.json`
}
</script>
