<template>
  <div class="otp-display">
    <svg viewBox="0 0 36 36" class="time-ring" aria-hidden="true">
      <path class="time-ring-bg" d="M18 2a16 16 0 1 1 0 32a16 16 0 0 1 0-32" />
      <path class="time-ring-fg" :stroke-dasharray="`${progress * 100}, 100`" d="M18 2a16 16 0 1 1 0 32a16 16 0 0 1 0-32" />
    </svg>
    <button class="otp-code" @click="$emit('copy')">{{ visibleCode }}</button>
    <span class="otp-meta">{{ expiresIn }}s</span>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { OtpCode } from '../../api/types'
import { useOtpTicker } from '../../composables/useOtpTicker'
import { formatCode, maskCode } from '../../utils/format'

const props = defineProps<{
  otp?: OtpCode
  period?: number
  masked?: boolean
}>()

defineEmits<{ copy: [] }>()

const { expiresIn, progress } = useOtpTicker(props.period ?? 30)
const visibleCode = computed(() => {
  const code = props.otp?.code ?? '------'
  return props.masked ? maskCode(code) : formatCode(code)
})
</script>
