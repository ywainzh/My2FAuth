<template>
  <section class="panel">
    <div class="panel-heading">
      <div>
        <span class="eyebrow">Windows</span>
        <h2>Desktop</h2>
      </div>
    </div>
    <label class="toggle-line">
      <input v-model="localAutostart" type="checkbox" @change="$emit('autostart', localAutostart)" />
      Launch at startup
    </label>
    <label class="toggle-line">
      <input v-model="settings.minimizeToTray" type="checkbox" @change="$emit('save', settings)" />
      Minimize to tray
    </label>
  </section>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue'
import type { AppSettings } from '../../api/types'

const props = defineProps<{ settings: AppSettings; autostartEnabled: boolean }>()
defineEmits<{
  save: [settings: AppSettings]
  autostart: [enabled: boolean]
}>()

const localAutostart = ref(props.autostartEnabled)
watch(
  () => props.autostartEnabled,
  (value) => {
    localAutostart.value = value
  }
)
</script>
