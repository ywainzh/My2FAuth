<template>
  <div v-if="account" class="dialog-backdrop management-delete-backdrop" @click.self="handleCancel">
    <section
      class="management-delete-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="delete-account-title"
    >
      <header class="dialog-header">
        <div>
          <UiText variant="eyebrow" tone="muted">永久删除</UiText>
          <UiHeading id="delete-account-title" variant="section">删除这个账号？</UiHeading>
        </div>
        <button
          class="icon-button"
          type="button"
          :disabled="busy"
          aria-label="取消删除"
          @click="handleCancel"
        >
          <X :size="19" />
        </button>
      </header>

      <div class="management-delete-account">
        <UiText as="strong" variant="label" tone="main">{{ displayService(account.service) }}</UiText>
        <UiText as="span" variant="caption" tone="muted">{{ account.accountName }}</UiText>
      </div>

      <div v-if="checkingBackup" class="delete-backup-guard checking" role="status">
        <LoaderCircle :size="17" class="spin-icon" />
        <span>正在检测本地备份状态...</span>
      </div>

      <div v-else-if="hasUpToDateBackup" class="delete-backup-guard safe">
        <div class="delete-backup-guard-icon">
          <ShieldCheck :size="18" />
        </div>
        <div class="delete-backup-guard-copy">
          <strong>当前数据已有最新备份</strong>
          <span>
            上次备份：{{ latestBackupTime }}
            <button
              v-if="backupStatus?.latestBackup?.path"
              class="delete-backup-link"
              type="button"
              :disabled="busy"
              @click="$emit('openBackup', backupStatus.latestBackup.path)"
            >
              打开备份目录
            </button>
          </span>
        </div>
      </div>

      <div v-else class="delete-backup-guard warn">
        <div class="delete-backup-guard-icon">
          <ShieldAlert :size="18" />
        </div>
        <div class="delete-backup-guard-copy">
          <strong>{{ warningTitle }}</strong>
          <span>
            {{ warningDetail }}建议先自动生成多格式备份（SQLite / JSON / 谷歌二维码）再删除。
          </span>
        </div>
      </div>

      <div class="dialog-actions management-delete-actions">
        <button class="secondary-button" type="button" :disabled="busy" @click="handleCancel">
          取消
        </button>

        <template v-if="needsBackup">
          <button
            class="secondary-button danger-ghost-button"
            type="button"
            :disabled="busy || checkingBackup"
            @click="$emit('confirm')"
          >
            {{ deleting && !backingUp ? '删除中...' : '直接删除' }}
          </button>
          <button
            class="primary-button"
            type="button"
            :disabled="busy || checkingBackup"
            @click="$emit('backupAndConfirm')"
          >
            <LoaderCircle v-if="busy" :size="16" class="spin-icon" />
            <Archive v-else :size="16" />
            {{ backingUp ? '正在备份...' : deleting ? '删除中...' : '备份并删除' }}
          </button>
        </template>

        <button
          v-else
          class="primary-button danger-button"
          type="button"
          :disabled="busy || checkingBackup"
          @click="$emit('confirm')"
        >
          <Trash2 :size="16" />
          {{ deleting ? '删除中...' : '确认删除' }}
        </button>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { Archive, LoaderCircle, ShieldAlert, ShieldCheck, Trash2, X } from 'lucide-vue-next'
import type { AccountSummary, BackupStatus } from '../../api/types'
import UiHeading from '../ui/UiHeading.vue'
import UiText from '../ui/UiText.vue'
import { displayService } from '../../utils/format'

const props = defineProps<{
  account?: AccountSummary
  deleting?: boolean
  backingUp?: boolean
  checkingBackup?: boolean
  backupStatus?: BackupStatus
}>()

const emit = defineEmits<{
  cancel: []
  confirm: []
  backupAndConfirm: []
  openBackup: [path?: string]
}>()

const busy = computed(() => Boolean(props.deleting || props.backingUp))
const hasUpToDateBackup = computed(() => Boolean(props.backupStatus?.hasUpToDateBackup))
const needsBackup = computed(() => !props.checkingBackup && !hasUpToDateBackup.value)

const formatDate = (value?: string) => {
  if (!value) return '-'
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

const latestBackupTime = computed(() => formatDate(props.backupStatus?.latestBackup?.createdAt))

const warningTitle = computed(() => {
  if (props.backupStatus?.reason === 'outdated') return '上次备份后数据有更新'
  if (props.backupStatus?.reason === 'missing') return '原本地备份目录已不存在'
  return '尚未创建本地备份'
})

const warningDetail = computed(() => {
  if (props.backupStatus?.reason === 'outdated' && props.backupStatus.latestBackup?.createdAt) {
    return `上次备份时间：${latestBackupTime.value}，当前数据尚未同步。`
  }
  return '删除后无法直接恢复，'
})

const handleCancel = () => {
  if (busy.value) return
  emit('cancel')
}
</script>
