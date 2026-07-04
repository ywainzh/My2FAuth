<template>
  <header class="topbar">
    <div class="topbar-title">
      <h1>{{ title }}</h1>
    </div>
    <div class="topbar-actions">
      <template v-if="isAccountsRoute">
        <div class="topbar-search">
          <Search :size="16" />
          <input v-model="accounts.search" placeholder="搜索服务或账户..." @input="accounts.load()" />
        </div>
        <div class="topbar-action-group">
          <button class="icon-button" title="刷新" aria-label="刷新" @click="accounts.load(true)">
            <RefreshCcw :size="16" />
          </button>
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
      <div class="topbar-action-group">
        <button class="icon-button" title="锁定" aria-label="锁定" @click="lockNow"><Lock :size="16" /></button>
        <button class="icon-button" title="隐藏到托盘" aria-label="隐藏到托盘" @click="hide"><Minus :size="16" /></button>
      </div>
    </div>
  </header>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import { Eye, EyeOff, Lock, Minus, RefreshCcw, Search } from 'lucide-vue-next'
import { hideToTray } from '../../api/desktop'
import { useAccountStore } from '../../stores/accountStore'
import { useSessionStore } from '../../stores/sessionStore'
import { useSettingsStore } from '../../stores/settingsStore'

const route = useRoute()
const accounts = useAccountStore()
const session = useSessionStore()
const settings = useSettingsStore()

const title = computed(() => {
  const map: Record<string, string> = {
    '/accounts': '账户',
    '/import': '导入',
    '/export': '导出',
    '/groups': '分组',
    '/settings': '设置'
  }
  return map[route.path] ?? 'My2FAuth'
})
const isAccountsRoute = computed(() => route.path === '/accounts')

const lockNow = () => session.lockNow()
const hide = () => hideToTray()

const toggleMask = async () => {
  if (!settings.settings) return
  await settings.save({
    ...settings.settings,
    showOtpAsDots: !settings.settings.showOtpAsDots
  })
}
</script>
