<template>
  <div v-if="open" class="dialog-backdrop import-preview-backdrop" @click.self="cancel">
    <section class="import-confirm-dialog" role="dialog" aria-modal="true" aria-labelledby="import-confirm-title">
      <header class="dialog-header import-confirm-header">
        <div>
          <UiText variant="eyebrow" tone="muted">二维码导入</UiText>
          <UiHeading id="import-confirm-title" variant="section">确认导入</UiHeading>
          <UiText as="p" variant="caption" tone="muted">
            识别到 {{ preview.items.length }} 个账户，请确认后完成添加。
          </UiText>
        </div>
        <button class="icon-button" type="button" :disabled="saving" aria-label="关闭导入预览" @click="cancel">
          <X :size="19" />
        </button>
      </header>

      <div class="import-confirm-summary">
        <span><CircleCheck :size="16" /> {{ readyCount }} 个可添加</span>
        <span v-if="duplicateCount" class="duplicate"><CopyCheck :size="16" /> {{ duplicateCount }} 个已存在</span>
        <span v-if="issueCount" class="issue"><CircleAlert :size="16" /> {{ issueCount }} 个无法导入</span>
      </div>

      <div class="import-account-list">
        <article v-for="item in preview.items" :key="item.index" class="import-account-row">
          <div
            v-if="item.account"
            class="account-icon import-account-icon"
            :class="{ custom: provider(item).id === 'custom' }"
            :style="{ color: provider(item).color, background: provider(item).background }"
          >
            <img v-if="provider(item).logoUrl" :src="provider(item).logoUrl" :alt="provider(item).name" />
            <template v-else>{{ provider(item).logoText }}</template>
          </div>
          <div v-else class="account-icon import-account-icon invalid"><CircleAlert :size="18" /></div>

          <div class="import-account-copy">
            <UiText as="strong" variant="label" tone="main">
              {{ item.account ? displayService(item.account.service) : '无法识别的账户' }}
            </UiText>
            <UiText as="span" variant="caption" tone="muted">
              {{ item.account?.accountName ?? item.message ?? '二维码内容不受支持' }}
            </UiText>
          </div>

          <div class="import-account-meta">
            <UiMono v-if="item.account" class="otp-type-badge" variant="badge">
              {{ otpTypeLabel(item.account.otpType) }}
            </UiMono>
            <span class="import-item-status" :class="`status-${item.status}`">{{ statusLabel(item.status) }}</span>
          </div>
        </article>
      </div>

      <p v-if="error" class="dialog-error error-text" role="alert">{{ error }}</p>

      <footer class="dialog-actions import-confirm-actions">
        <button class="secondary-button" type="button" :disabled="saving" @click="cancel">取消</button>
        <button class="primary-button" type="button" :disabled="saving || importableCount === 0" @click="$emit('complete')">
          <LoaderCircle v-if="saving" :size="17" class="spin-icon" />
          <Check v-else :size="17" />
          {{ saving ? '正在添加…' : '完成' }}
        </button>
      </footer>
    </section>
  </div>
</template>

<script setup lang="ts">
import { Check, CircleAlert, CircleCheck, CopyCheck, LoaderCircle, X } from 'lucide-vue-next'
import { computed, onBeforeUnmount, onMounted } from 'vue'
import type { ImportPreview, ImportPreviewItem } from '../../api/types'
import UiHeading from '../ui/UiHeading.vue'
import UiMono from '../ui/UiMono.vue'
import UiText from '../ui/UiText.vue'
import { displayService } from '../../utils/format'
import { otpTypeLabel } from '../../utils/labels'
import { useIconStore } from '../../stores/iconStore'

const props = defineProps<{
  open: boolean
  preview: ImportPreview
  saving: boolean
  error?: string
}>()

const emit = defineEmits<{
  cancel: []
  complete: []
}>()

const readyCount = computed(() => props.preview.items.filter((item) => item.status === 'ready').length)
const duplicateCount = computed(() => props.preview.items.filter((item) => item.status === 'duplicate').length)
const issueCount = computed(() => props.preview.items.filter((item) => item.status === 'invalid' || item.status === 'unsupported').length)
const importableCount = computed(() => readyCount.value + duplicateCount.value)

const iconStore = useIconStore()
const provider = (item: ImportPreviewItem) =>
  iconStore.resolveProvider(displayService(item.account?.service ?? ''), item.account?.iconId)

const statusLabel = (status: ImportPreviewItem['status']) => {
  const labels: Record<ImportPreviewItem['status'], string> = {
    ready: '可添加',
    duplicate: '已存在，将跳过',
    invalid: '无法导入',
    unsupported: '暂不支持'
  }
  return labels[status]
}

const cancel = () => {
  if (!props.saving) emit('cancel')
}

const handleKeydown = (event: KeyboardEvent) => {
  if (event.key === 'Escape' && props.open) cancel()
}

onMounted(() => window.addEventListener('keydown', handleKeydown))
onBeforeUnmount(() => window.removeEventListener('keydown', handleKeydown))
</script>
