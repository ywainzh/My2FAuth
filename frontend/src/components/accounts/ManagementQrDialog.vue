<template>
  <div v-if="open && account" class="dialog-backdrop management-qr-backdrop" @click.self="close">
    <section
      class="management-qr-dialog"
      role="dialog"
      aria-modal="true"
      :aria-label="`${displayService(account.service)} ${account.accountName} 二维码`"
    >
      <button class="icon-button management-qr-close" type="button" aria-label="关闭二维码弹窗" @click="close">
        <X :size="19" />
      </button>

      <div class="management-qr-dialog-body" aria-live="polite">
        <div class="management-qr-frame">
          <LoaderCircle v-if="loading" :size="28" class="spin-icon" />
          <img
            v-else-if="dataUrl"
            :src="dataUrl"
            :alt="`${displayService(account.service)} ${account.accountName} 二维码`"
          />
          <span v-else-if="error" class="error-text">{{ error }}</span>
        </div>

        <div class="management-qr-account">
          <div
            class="account-icon management-qr-account-icon"
            :class="{ custom: provider.id === 'custom' }"
            :style="{ color: provider.color, background: provider.background }"
          >
            <img v-if="provider.logoUrl" :src="provider.logoUrl" :alt="provider.name" />
            <template v-else>{{ provider.logoText }}</template>
          </div>
          <div class="management-qr-account-copy">
            <strong>{{ displayService(account.service) }}</strong>
            <span>{{ account.accountName }}</span>
          </div>
          <UiMono class="management-qr-type" variant="badge">{{ account.otpType.toUpperCase() }}</UiMono>
        </div>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { LoaderCircle, X } from 'lucide-vue-next'
import { computed, onBeforeUnmount, onMounted } from 'vue'
import type { AccountSummary } from '../../api/types'
import { useIconStore } from '../../stores/iconStore'
import { displayService } from '../../utils/format'
import UiMono from '../ui/UiMono.vue'

const props = defineProps<{
  open: boolean
  account?: AccountSummary
  loading: boolean
  error: string
  dataUrl: string
}>()

const emit = defineEmits<{
  close: []
}>()

const iconStore = useIconStore()
const provider = computed(() =>
  iconStore.resolveProvider(displayService(props.account?.service ?? ''), props.account?.iconId)
)

const close = () => emit('close')

const handleKeydown = (event: KeyboardEvent) => {
  if (event.key === 'Escape' && props.open) close()
}

onMounted(() => window.addEventListener('keydown', handleKeydown))
onBeforeUnmount(() => window.removeEventListener('keydown', handleKeydown))
</script>
