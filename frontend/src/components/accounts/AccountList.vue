<template>
  <div class="account-list" :class="{ empty: accounts.length === 0 }">
    <div v-if="accounts.length === 0" class="empty-state">
      <div class="empty-icon">
        <KeyRound :size="34" />
      </div>
      <strong>还没有账户</strong>
      <span>添加第一个 TOTP / HOTP / Steam 账户后，这里会显示验证码卡片。</span>
      <button class="primary-button" type="button" @click="$emit('add')">
        <Plus :size="18" />
        添加账户
      </button>
    </div>
    <template v-else>
      <AccountCard
        v-for="account in accounts"
        :key="account.id"
        :account="account"
        :masked="masked"
        @refresh="$emit('refresh', $event)"
        @reveal="$emit('reveal', $event)"
        @delete="$emit('delete', $event)"
      />
    </template>
  </div>
</template>

<script setup lang="ts">
import { KeyRound, Plus } from 'lucide-vue-next'
import type { AccountSummary } from '../../api/types'
import AccountCard from './AccountCard.vue'

defineProps<{
  accounts: AccountSummary[]
  masked?: boolean
}>()

defineEmits<{
  add: []
  refresh: [id: number]
  reveal: [id: number]
  delete: [id: number]
}>()
</script>
