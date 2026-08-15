<template>
  <header class="topbar">
    <div class="topbar-title">
      <UiHeading as="h1" variant="page">{{ title }}</UiHeading>
    </div>
    <div class="topbar-actions">
      <template v-if="isAccountsRoute">
        <div class="topbar-search">
          <Search :size="16" />
          <input v-model="accounts.search" placeholder="搜索服务或账户..." @input="accounts.load()" />
        </div>
        <div class="topbar-action-group">
          <button
            class="icon-button"
            :title="settings.settings?.showOtpAsDots ? '显示验证码' : '隐藏验证码'"
            :aria-label="settings.settings?.showOtpAsDots ? '显示验证码' : '隐藏验证码'"
            @click="toggleMask"
          >
            <component :is="settings.settings?.showOtpAsDots ? Eye : EyeOff" :size="16" />
          </button>
        </div>
      </template>
    </div>
  </header>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import { Eye, EyeOff, Search } from 'lucide-vue-next'
import { useAccountStore } from '../../stores/accountStore'
import { useSettingsStore } from '../../stores/settingsStore'
import UiHeading from '../ui/UiHeading.vue'

const route = useRoute()
const accounts = useAccountStore()
const settings = useSettingsStore()

const title = computed(() => {
  const map: Record<string, string> = {
    '/accounts': '账户',
    '/manage': '账号管理',
    '/settings': '设置'
  }
  return map[route.path] ?? 'My2FAuth'
})
const isAccountsRoute = computed(() => route.path === '/accounts')

const toggleMask = async () => {
  if (!settings.settings) return
  await settings.save({
    ...settings.settings,
    showOtpAsDots: !settings.settings.showOtpAsDots
  })
}
</script>
