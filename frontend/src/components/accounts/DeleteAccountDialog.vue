<template>
  <div v-if="account" class="dialog-backdrop management-delete-backdrop" @click.self="$emit('cancel')">
    <section class="management-delete-dialog" role="dialog" aria-modal="true" aria-labelledby="delete-account-title">
      <header class="dialog-header">
        <div>
          <UiText variant="eyebrow" tone="muted">永久删除</UiText>
          <UiHeading id="delete-account-title" variant="section">删除这个账号？</UiHeading>
        </div>
        <button class="icon-button" type="button" :disabled="deleting" aria-label="取消删除" @click="$emit('cancel')">
          <X :size="19" />
        </button>
      </header>

      <div class="management-delete-account">
        <UiText as="strong" variant="label" tone="main">{{ displayService(account.service) }}</UiText>
        <UiText as="span" variant="caption" tone="muted">{{ account.accountName }}</UiText>
      </div>
      <UiText as="p" variant="caption" tone="muted">
        删除后无法恢复。需要迁移到其他验证器时，请先下载 JSON 或扫描二维码。
      </UiText>

      <div class="dialog-actions management-delete-actions">
        <button class="secondary-button" type="button" :disabled="deleting" @click="$emit('cancel')">取消</button>
        <button class="primary-button danger-button" type="button" :disabled="deleting" @click="$emit('confirm')">
          <Trash2 :size="17" />
          {{ deleting ? '删除中...' : '确认删除' }}
        </button>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { Trash2, X } from 'lucide-vue-next'
import type { AccountSummary } from '../../api/types'
import UiHeading from '../ui/UiHeading.vue'
import UiText from '../ui/UiText.vue'
import { displayService } from '../../utils/format'

defineProps<{
  account?: AccountSummary
  deleting?: boolean
}>()

defineEmits<{
  cancel: []
  confirm: []
}>()
</script>
