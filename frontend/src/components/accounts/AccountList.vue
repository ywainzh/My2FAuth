<template>
  <div class="account-list">
    <AccountCard
      v-for="account in accounts"
      :key="account.id"
      :account="account"
      :masked="masked"
      @refresh="$emit('refresh', $event)"
      @reveal="$emit('reveal', $event)"
      @delete="$emit('delete', $event)"
    />
    <div v-if="accounts.length === 0" class="empty-state">
      <KeyRound :size="34" />
      <strong>No accounts yet</strong>
      <span>Add an otpauth URI or import a vault to begin.</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { KeyRound } from 'lucide-vue-next'
import type { AccountSummary } from '../../api/types'
import AccountCard from './AccountCard.vue'

defineProps<{
  accounts: AccountSummary[]
  masked?: boolean
}>()

defineEmits<{
  refresh: [id: number]
  reveal: [id: number]
  delete: [id: number]
}>()
</script>
