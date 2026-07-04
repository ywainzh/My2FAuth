<template>
  <section class="panel">
    <div class="panel-heading">
      <div>
        <span class="eyebrow">At rest</span>
        <h2>Encryption</h2>
      </div>
      <span class="pill" :class="{ active: enabled }">{{ enabled ? 'Enabled' : 'Off' }}</span>
    </div>
    <label>
      Master password
      <input v-model="password" type="password" autocomplete="current-password" />
    </label>
    <div class="button-row">
      <button class="primary-button" @click="$emit('enable', password)" type="button"><ShieldCheck :size="17" /> Enable</button>
      <button class="secondary-button" @click="$emit('disable', password)" type="button"><ShieldOff :size="17" /> Disable</button>
    </div>
  </section>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { ShieldCheck, ShieldOff } from 'lucide-vue-next'

defineProps<{ enabled: boolean }>()
defineEmits<{
  enable: [password: string]
  disable: [password: string]
}>()

const password = ref('')
</script>
