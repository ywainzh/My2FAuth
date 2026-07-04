<template>
  <RouterView v-if="route.path === '/unlock'" />
  <AppShell v-else>
    <RouterView />
  </AppShell>
  <div v-if="bus.message" class="toast" :class="`toast-${bus.tone}`">{{ bus.message }}</div>
</template>

<script setup lang="ts">
import { onMounted, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import AppShell from './components/layout/AppShell.vue'
import { useBusStore } from './stores/bus'
import { useSessionStore } from './stores/sessionStore'

const route = useRoute()
const router = useRouter()
const session = useSessionStore()
const bus = useBusStore()

onMounted(async () => {
  await session.refreshStatus()
  if (!session.initialized || session.locked) router.replace('/unlock')
})

watch(
  () => [session.initialized, session.locked],
  () => {
    if (!session.initialized || session.locked) router.replace('/unlock')
  }
)
</script>
