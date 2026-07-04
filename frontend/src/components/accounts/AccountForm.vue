<template>
  <form class="account-form" @submit.prevent="submit">
    <div class="form-field-stack">
      <label>
        密钥 Secret（Base32 格式）
        <input v-model.trim="form.secret" required autocomplete="off" placeholder="例如：JBSWY3DPEHPK3PXP" />
      </label>
      <div class="provider-field">
        <label>
          服务商（可选）
          <select
            v-model="selectedProvider"
            class="provider-select"
            aria-label="选择服务商"
            @change="chooseProvider(selectedProvider)"
          >
            <option v-for="provider in providerOptions" :key="provider.id" :value="provider.id">
              {{ provider.name }}
            </option>
          </select>
        </label>
        <label v-if="isCustomProvider" class="custom-provider-input">
          自定义服务名称（issuer，可选）
          <input v-model.trim="form.service" autocomplete="off" placeholder="如：公司 VPN、内网系统" />
        </label>
      </div>
      <label>
        账户
        <input v-model.trim="form.accountName" required autocomplete="off" placeholder="如：me@example.com" />
      </label>
      <label>
        类型
        <select v-model="form.otpType">
          <option value="totp">TOTP</option>
          <option value="hotp">HOTP</option>
          <option value="steam">Steam</option>
        </select>
      </label>
    </div>

    <details class="advanced-options">
      <summary>高级选项（算法 / 位数 / 周期 / HOTP）</summary>
      <div class="advanced-grid">
        <label>
          算法
          <select v-model="form.algorithm">
            <option value="sha1">SHA1</option>
            <option value="sha256">SHA256</option>
            <option value="sha512">SHA512</option>
          </select>
        </label>
        <label>
          位数
          <input v-model.number="form.digits" type="number" min="1" max="10" />
        </label>
        <label>
          周期
          <input v-model.number="form.period" type="number" min="1" />
        </label>
        <label v-if="form.otpType === 'hotp'">
          计数器
          <input v-model.number="form.counter" type="number" min="0" />
        </label>
      </div>
    </details>

    <div class="dialog-actions">
      <button class="secondary-button" type="button" :disabled="saving" @click="$emit('cancel')">取消</button>
      <button class="primary-button" type="submit" :disabled="saving">
        <Save :size="17" />
        {{ saving ? '保存中...' : submitLabel }}
      </button>
    </div>
  </form>
</template>

<script setup lang="ts">
import { Save } from 'lucide-vue-next'
import { computed, reactive, ref, watch } from 'vue'
import type { AccountDraft, AccountUpsert } from '../../api/types'
import { CUSTOM_PROVIDER, CUSTOM_PROVIDER_ID, SERVICE_PROVIDERS, findProvider } from '../../utils/providers'

const props = defineProps<{
  draft?: AccountDraft
  saving?: boolean
  submitLabel?: string
}>()

const emit = defineEmits<{
  cancel: []
  save: [data: AccountUpsert]
}>()

const form = reactive<AccountUpsert>({
  service: '',
  accountName: '',
  otpType: 'totp',
  secret: '',
  algorithm: 'sha1',
  digits: 6,
  period: 30,
  counter: 0,
  groupIds: []
})
const selectedProvider = ref(CUSTOM_PROVIDER_ID)
const providerOptions = [...SERVICE_PROVIDERS, CUSTOM_PROVIDER]
const lastCustomService = ref('')
const isCustomProvider = computed(() => selectedProvider.value === CUSTOM_PROVIDER_ID)

const chooseProvider = (providerId: string) => {
  selectedProvider.value = providerId
  if (form.service.trim() && !findProvider(form.service)) {
    lastCustomService.value = form.service
  }

  if (providerId === CUSTOM_PROVIDER_ID) {
    form.service = lastCustomService.value
    return
  }

  const provider = SERVICE_PROVIDERS.find((item) => item.id === providerId)
  if (provider) form.service = provider.name
}

watch(
  () => props.draft,
  (draft) => {
    if (!draft) return
    form.service = draft.service
    form.accountName = draft.accountName
    form.otpType = draft.otpType
    form.secret = draft.secret
    form.algorithm = draft.algorithm
    form.digits = draft.digits
    form.period = draft.period ?? 30
    form.counter = draft.counter ?? 0
    const matchedProvider = findProvider(draft.service)
    selectedProvider.value = matchedProvider?.id ?? CUSTOM_PROVIDER_ID
    lastCustomService.value = matchedProvider ? '' : draft.service
  },
  { immediate: true }
)

const submit = () => emit('save', { ...form })
</script>
