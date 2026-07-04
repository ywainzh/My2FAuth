<template>
  <section class="panel">
    <div class="panel-heading">
      <div>
        <span class="eyebrow">Windows</span>
        <h2>桌面</h2>
      </div>
    </div>
    <label class="toggle-line">
      <input v-model="localAutostart" type="checkbox" @change="$emit('autostart', localAutostart)" />
      开机自启
    </label>
    <label class="toggle-line">
      <input v-model="settings.minimizeToTray" type="checkbox" @change="$emit('save', settings)" />
      最小化到托盘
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
