<template>
  <article class="account-card">
    <div class="account-card-progress" :class="{ warning: expiresIn <= 20 && expiresIn > 8 }" :style="{ transform: `scaleX(${progress})` }"></div>

    <header class="account-card-header">
      <div class="account-icon" :class="{ custom: provider.id === 'custom' }" :style="{ color: provider.color, background: provider.background }">
        <img v-if="provider.logoUrl" :src="provider.logoUrl" :alt="provider.name" />
        <template v-else>{{ provider.logoText }}</template>
      </div>
      <div class="account-heading">
        <strong>{{ serviceTitle }}</strong>
        <span>{{ account.accountName }}</span>
      </div>
    </header>

    <div class="account-card-body">
      <button class="otp-code account-code" type="button" title="复制验证码" @click="copyOtp">
        <UiMono variant="otp">{{ visibleCode }}</UiMono>
      </button>
    </div>

    <footer class="account-card-footer">
      <span>
        <UiMono variant="badge" as="span">{{ account.otpType.toUpperCase() }}</UiMono>
        ·
        <UiMono
          variant="metric"
          as="strong"
          :class="{ warning: expiresIn <= 20 && expiresIn > 8 }"
        >
          {{ expiresIn }}s
        </UiMono>
      </span>
      <div class="card-actions">
        <button class="icon-button" type="button" title="复制验证码" aria-label="复制验证码" @click="copyOtp">
          <Copy :size="15" />
        </button>
        <button
          class="icon-button"
          type="button"
          :title="codeMasked ? '显示验证码' : '隐藏验证码'"
          :aria-label="codeMasked ? '显示验证码' : '隐藏验证码'"
          @click="toggleCodeVisibility"
        >
          <Eye v-if="codeMasked" :size="15" />
          <EyeOff v-else :size="15" />
        </button>
      </div>
    </footer>
  </article>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Copy, Eye, EyeOff } from 'lucide-vue-next'
import type { AccountSummary } from '../../api/types'
import UiMono from '../ui/UiMono.vue'
import { useClipboard } from '../../composables/useClipboard'
import { useOtpTicker } from '../../composables/useOtpTicker'
import { useBusStore } from '../../stores/bus'
import { useIconStore } from '../../stores/iconStore'
import { displayService, formatCode, maskCode } from '../../utils/format'

const props = defineProps<{
  account: AccountSummary
  masked?: boolean
}>()

const emit = defineEmits<{
  refresh: [id: number]
}>()

const { copy } = useClipboard()
const bus = useBusStore()
const iconStore = useIconStore()
const period = computed(() => props.account.period ?? 30)
const { now, expiresIn, progress } = useOtpTicker(period.value)
const serviceTitle = computed(() => displayService(props.account.service))
const provider = computed(() => iconStore.resolveProvider(serviceTitle.value, props.account.iconId))
const timeStep = computed(() => Math.floor(now.value / period.value))
const codeMasked = ref(props.masked ?? false)

watch(
  () => props.masked,
  (masked) => {
    codeMasked.value = masked ?? false
  }
)

watch(timeStep, (_step, previousStep) => {
  if (previousStep === undefined || props.account.otpType === 'hotp') return
  emit('refresh', props.account.id)
})

const visibleCode = computed(() => {
  const code = props.account.otp?.code ?? '------'
  return codeMasked.value ? maskCode(code) : formatCode(code)
})

const toggleCodeVisibility = () => {
  codeMasked.value = !codeMasked.value
}

const copyOtp = async () => {
  if (!props.account.otp?.code) return
  await copy(props.account.otp.code)
  bus.notify('验证码已复制', 'success')
}
</script>
