<template>
  <header class="topbar">
    <div>
      <div class="eyebrow">Windows desktop authenticator</div>
      <h1>{{ title }}</h1>
    </div>
    <div class="topbar-actions">
      <button class="icon-button" title="Lock" @click="lockNow"><Lock :size="18" /></button>
      <button class="icon-button" title="Hide to tray" @click="hide"><Minus :size="18" /></button>
    </div>
  </header>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useRoute } from 'vue-router'
import { Lock, Minus } from 'lucide-vue-next'
import { hideToTray } from '../../api/desktop'
import { useSessionStore } from '../../stores/sessionStore'

const route = useRoute()
const session = useSessionStore()

const title = computed(() => {
  const map: Record<string, string> = {
    '/accounts': 'Accounts',
    '/import': 'Import',
    '/export': 'Export',
    '/groups': 'Groups',
    '/settings': 'Settings'
  }
  return map[route.path] ?? 'My2FAuth'
})

const lockNow = () => session.lockNow()
const hide = () => hideToTray()
</script>
