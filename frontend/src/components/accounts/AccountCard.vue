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
        {{ visibleCode }}
      </button>
    </div>

    <footer class="account-card-footer">
      <span>
        {{ account.otpType.toUpperCase() }} ·
        <strong :class="{ warning: expiresIn <= 20 && expiresIn > 8 }">{{ expiresIn }}s</strong>
      </span>
      <div class="card-actions">
        <button class="icon-button" type="button" title="复制验证码" aria-label="复制验证码" @click="copyOtp">
          <Copy :size="15" />
        </button>
        <button class="icon-button" type="button" title="显示密钥" aria-label="显示密钥" @click="$emit('reveal', account.id)">
          <Eye :size="15" />
        </button>
        <button class="icon-button danger" type="button" title="删除账户" aria-label="删除账户" @click="$emit('delete', account.id)">
          <Trash2 :size="15" />
        </button>
      </div>
    </footer>
  </article>
</template>

<script setup lang="ts">
import { computed, watch } from 'vue'
import { Copy, Eye, Trash2 } from 'lucide-vue-next'
import type { AccountSummary } from '../../api/types'
import { useClipboard } from '../../composables/useClipboard'
import { useOtpTicker } from '../../composables/useOtpTicker'
import { useBusStore } from '../../stores/bus'
import { displayService, formatCode, maskCode } from '../../utils/format'
import { providerForService } from '../../utils/providers'

const props = defineProps<{
  account: AccountSummary
  masked?: boolean
}>()

const emit = defineEmits<{
  refresh: [id: number]
  reveal: [id: number]
  delete: [id: number]
}>()

const { copy } = useClipboard()
const bus = useBusStore()
const period = computed(() => props.account.period ?? 30)
const { now, expiresIn, progress } = useOtpTicker(period.value)
const serviceTitle = computed(() => displayService(props.account.service))
const provider = computed(() => providerForService(serviceTitle.value))
const timeStep = computed(() => Math.floor(now.value / period.value))

watch(timeStep, (_step, previousStep) => {
  if (previousStep === undefined || props.account.otpType === 'hotp') return
  emit('refresh', props.account.id)
})

const visibleCode = computed(() => {
  const code = props.account.otp?.code ?? '------'
  return props.masked ? maskCode(code) : formatCode(code)
})

const copyOtp = async () => {
  if (!props.account.otp?.code) return
  await copy(props.account.otp.code)
  bus.notify('验证码已复制', 'success')
}
</script>
