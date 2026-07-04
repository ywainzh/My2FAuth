<template>
  <div class="page-grid settings-grid">
    <section class="content-stack">
      <EncryptionSettings :enabled="session.encryptionEnabled" @enable="enable" @disable="disable" />
      <BackupSettings :backups="settings.backups" @backup="backup" />
    </section>
    <aside class="right-rail" v-if="settings.settings">
      <DesktopSettings
        :settings="settings.settings"
        :autostart-enabled="autostart"
        @save="save"
        @autostart="setStartup"
      />
    </aside>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { isAutostartEnabled, setAutostart } from '../api/desktop'
import BackupSettings from '../components/settings/BackupSettings.vue'
import DesktopSettings from '../components/settings/DesktopSettings.vue'
import EncryptionSettings from '../components/settings/EncryptionSettings.vue'
import type { AppSettings } from '../api/types'
import { useBusStore } from '../stores/bus'
import { useSessionStore } from '../stores/sessionStore'
import { useSettingsStore } from '../stores/settingsStore'

const settings = useSettingsStore()
const session = useSessionStore()
const bus = useBusStore()
const autostart = ref(false)

onMounted(async () => {
  await settings.load()
  autostart.value = await isAutostartEnabled()
})

const enable = async (password: string) => {
  await settings.enable(password)
  await session.refreshStatus()
  bus.notify('Encryption enabled', 'success')
}

const disable = async (password: string) => {
  await settings.disable(password)
  await session.refreshStatus()
  bus.notify('Encryption disabled', 'success')
}

const backup = async () => {
  await settings.backup()
  bus.notify('Backup created', 'success')
}

const save = async (data: AppSettings) => {
  await settings.save(data)
}

const setStartup = async (enabled: boolean) => {
  autostart.value = await setAutostart(enabled)
}
</script>
