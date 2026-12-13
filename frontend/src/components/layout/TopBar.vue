<template>
  <header class="topbar">
    <div class="topbar-left">
      <RouterLink to="/accounts" class="topbar-brand" @click="goHome">
        <div class="brand-mark">
          <img :src="appLogo" alt="Vaultick" />
        </div>
        <UiHeading as="strong" variant="brand">Vaultick</UiHeading>
      </RouterLink>

      <nav class="topbar-nav" aria-label="主导航">
        <RouterLink to="/accounts">
          <KeyRound :size="16" />
          <span>账户</span>
        </RouterLink>
        <RouterLink to="/manage">
          <ListChecks :size="16" />
          <span>账号管理</span>
        </RouterLink>
        <RouterLink to="/settings">
          <Settings :size="16" />
          <span>设置</span>
        </RouterLink>
      </nav>
    </div>

    <div class="topbar-actions">
      <template v-if="isAccountsRoute">
        <div class="topbar-search">
          <Search :size="16" />
          <input v-model="accounts.search" placeholder="搜索服务或账户..." @input="accounts.load()" />
        </div>
        <button
          class="icon-button"
          type="button"
          :title="settings.settings?.showOtpAsDots ? '显示验证码' : '隐藏验证码'"
          :aria-label="settings.settings?.showOtpAsDots ? '显示验证码' : '隐藏验证码'"
          @click="toggleMask"
        >
          <component :is="settings.settings?.showOtpAsDots ? Eye : EyeOff" :size="16" />
        </button>
      </template>

      <button
        class="icon-button theme-toggle-btn"
        type="button"
        :title="settings.theme === 'dark' ? '切换浅色模式' : '切换暗黑模式'"
        :aria-label="settings.theme === 'dark' ? '切换浅色模式' : '切换暗黑模式'"
        @click="settings.toggleTheme()"
      >
        <Sun v-if="settings.theme === 'dark'" :size="16" />
        <Moon v-else :size="16" />
      </button>
    </div>
  </header>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import { Eye, EyeOff, KeyRound, ListChecks, Moon, Search, Settings, Sun } from 'lucide-vue-next'
import appLogo from '../../assets/icons/app-logo.png'
import { useAccountStore } from '../../stores/accountStore'
import { useSettingsStore } from '../../stores/settingsStore'
import UiHeading from '../ui/UiHeading.vue'

const route = useRoute()
const accounts = useAccountStore()
const settings = useSettingsStore()

const isAccountsRoute = computed(() => route.path === '/accounts')

const goHome = async () => {
  if (accounts.search) {
    accounts.search = ''
    await accounts.load()
  }
}

const toggleMask = async () => {
  if (!settings.settings) return
  await settings.save({
    ...settings.settings,
    showOtpAsDots: !settings.settings.showOtpAsDots
  })
}
</script>
