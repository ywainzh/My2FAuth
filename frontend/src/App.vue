<template>
  <RouterView v-if="route.path === '/unlock'" />
  <AppShell v-else>
    <RouterView />
  </AppShell>
  <CloseConfirmDialog
    :open="closeDialogOpen"
    @cancel="closeDialogOpen = false"
    @hide="hideInsteadOfClose"
    @quit="quitNow"
  />
  <UpdateDialog />
  <div v-if="bus.message" class="toast" :class="`toast-${bus.tone}`">{{ bus.message }}</div>
</template>

<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { useRoute, useRouter } from 'vue-router'
import { hideToTray, quitApp } from './api/desktop'
import CloseConfirmDialog from './components/desktop/CloseConfirmDialog.vue'
import AppShell from './components/layout/AppShell.vue'
import UpdateDialog from './components/update/UpdateDialog.vue'
import { useBusStore } from './stores/bus'
import { useSessionStore } from './stores/sessionStore'
import { useUpdateStore } from './stores/updateStore'

const route = useRoute()
const router = useRouter()
const session = useSessionStore()
const bus = useBusStore()
const updates = useUpdateStore()
const closeDialogOpen = ref(false)
let unlistenClose: (() => void) | undefined

onMounted(async () => {
  await session.refreshStatus()
  if (!session.initialized || session.locked) router.replace('/unlock')
  await updates.loadCurrentVersion()
  await updates.autoCheck()
  unlistenClose = await getCurrentWindow().onCloseRequested((event) => {
    event.preventDefault()
    closeDialogOpen.value = true
  })
})

onUnmounted(() => {
  unlistenClose?.()
})

watch(
  () => [session.initialized, session.locked],
  () => {
    if (!session.initialized || session.locked) router.replace('/unlock')
  }
)

const hideInsteadOfClose = async () => {
  closeDialogOpen.value = false
  await hideToTray()
}

const quitNow = async () => {
  closeDialogOpen.value = false
  await quitApp()
}
</script>
