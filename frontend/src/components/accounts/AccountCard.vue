<template>
  <article class="account-card">
    <div class="account-icon">{{ serviceInitials(account.service) }}</div>
    <div class="account-main">
      <div class="account-heading">
        <strong>{{ account.service }}</strong>
        <span>{{ account.accountName }}</span>
      </div>
      <OtpDisplay :otp="account.otp" :period="account.period" :masked="masked" @copy="copyOtp" />
    </div>
    <div class="card-actions">
      <button class="icon-button" title="Refresh code" @click="$emit('refresh', account.id)"><RefreshCcw :size="17" /></button>
      <button class="icon-button" title="Reveal secret" @click="$emit('reveal', account.id)"><Eye :size="17" /></button>
      <button class="icon-button danger" title="Delete account" @click="$emit('delete', account.id)"><Trash2 :size="17" /></button>
    </div>
  </article>
</template>

<script setup lang="ts">
import { Eye, RefreshCcw, Trash2 } from 'lucide-vue-next'
import type { AccountSummary } from '../../api/types'
import { useClipboard } from '../../composables/useClipboard'
import { useBusStore } from '../../stores/bus'
import { serviceInitials } from '../../utils/format'
import OtpDisplay from './OtpDisplay.vue'

const props = defineProps<{
  account: AccountSummary
  masked?: boolean
}>()

defineEmits<{
  refresh: [id: number]
  reveal: [id: number]
  delete: [id: number]
}>()

const { copy } = useClipboard()
const bus = useBusStore()

const copyOtp = async () => {
  if (!props.account.otp?.code) return
  await copy(props.account.otp.code)
  bus.notify('Code copied', 'success')
}
</script>
