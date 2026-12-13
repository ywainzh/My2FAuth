<template>
  <form class="account-form" @submit.prevent="submit" @paste="handlePaste">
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

      <div class="icon-picker-panel">
        <div class="icon-picker-header">
          <div
            class="account-icon icon-picker-preview"
            :class="{ custom: previewProvider.id === 'custom' }"
            :style="{ color: previewProvider.color, background: previewProvider.background }"
          >
            <img v-if="previewProvider.logoUrl" :src="previewProvider.logoUrl" :alt="previewProvider.name" />
            <template v-else>{{ previewProvider.logoText }}</template>
          </div>
          <div class="icon-picker-controls">
            <span class="icon-picker-title">账户头像（支持上传、粘贴图片或按域名抓取）</span>
            <div class="icon-picker-row">
              <select v-model="selectedIconIdValue" class="icon-select" aria-label="选择自定义图标">
                <option value="">自动匹配（内置 / 图标库）</option>
                <option v-for="icon in iconStore.icons" :key="icon.id" :value="String(icon.id)">
                  {{ icon.name }}（{{ sourceLabel(icon.source) }}）
                </option>
              </select>
              <button class="secondary-button icon-action-btn" type="button" :disabled="uploading" @click="triggerFileInput">
                <Upload :size="15" />
                {{ uploading ? '上传中...' : '上传' }}
              </button>
              <input
                ref="fileInputRef"
                type="file"
                accept="image/png,image/jpeg,image/webp,image/svg+xml,image/x-icon,image/gif"
                class="hidden-file-input"
                @change="handleFileChange"
              />
            </div>
            <div class="icon-picker-row">
              <input
                v-model.trim="faviconDomain"
                class="favicon-domain-input"
                type="text"
                autocomplete="off"
                placeholder="输入域名抓取图标，如 notion.so"
                @keydown.enter.prevent="handleFetchFavicon"
              />
              <button
                class="secondary-button icon-action-btn"
                type="button"
                :disabled="fetchingFavicon || !faviconDomain"
                @click="handleFetchFavicon"
              >
                <Globe :size="15" />
                {{ fetchingFavicon ? '抓取中...' : '抓取' }}
              </button>
            </div>
          </div>
        </div>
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
import { Globe, Save, Upload } from 'lucide-vue-next'
import { computed, onMounted, reactive, ref, watch } from 'vue'
import type { AccountDraft, AccountUpsert } from '../../api/types'
import { useBusStore } from '../../stores/bus'
import { useIconStore } from '../../stores/iconStore'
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

const bus = useBusStore()
const iconStore = useIconStore()

const form = reactive<AccountUpsert>({
  service: '',
  accountName: '',
  otpType: 'totp',
  secret: '',
  algorithm: 'sha1',
  digits: 6,
  period: 30,
  counter: 0,
  groupIds: [],
  iconId: undefined
})
const selectedProvider = ref(CUSTOM_PROVIDER_ID)
const providerOptions = [...SERVICE_PROVIDERS, CUSTOM_PROVIDER]
const lastCustomService = ref('')
const isCustomProvider = computed(() => selectedProvider.value === CUSTOM_PROVIDER_ID)

const fileInputRef = ref<HTMLInputElement | null>(null)
const uploading = ref(false)
const fetchingFavicon = ref(false)
const faviconDomain = ref('')

const selectedIconIdValue = computed({
  get: () => (form.iconId ? String(form.iconId) : ''),
  set: (value: string) => {
    form.iconId = value ? Number(value) : undefined
  }
})

const previewProvider = computed(() => iconStore.resolveProvider(form.service, form.iconId))

const sourceLabel = (source: string) => {
  switch (source) {
    case 'custom':
      return '本地上传'
    case 'favicon':
      return '网站抓取'
    case 'remote':
      return '远端同步'
    case 'import':
      return '导入'
    default:
      return source
  }
}

onMounted(() => {
  void iconStore.ensureLoaded()
})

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

const triggerFileInput = () => {
  fileInputRef.value?.click()
}

const uploadImageFile = async (file: File) => {
  uploading.value = true
  try {
    const dataUrl = await new Promise<string>((resolve, reject) => {
      const reader = new FileReader()
      reader.onload = () => resolve(String(reader.result ?? ''))
      reader.onerror = () => reject(new Error('读取图片失败'))
      reader.readAsDataURL(file)
    })
    const defaultName = form.service.trim() || file.name.replace(/\.[^.]+$/, '') || '自定义图标'
    const aliases = form.service.trim() ? [form.service.trim()] : []
    const item = await iconStore.upload({
      name: defaultName,
      mime: file.type || 'image/png',
      base64Data: dataUrl,
      aliases
    })
    form.iconId = item.id
    bus.notify(`已保存图标「${item.name}」`, 'success')
  } catch (error) {
    bus.notify(String(error), 'error')
  } finally {
    uploading.value = false
  }
}

const handleFileChange = async (event: Event) => {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return
  await uploadImageFile(file)
}

const handlePaste = async (event: ClipboardEvent) => {
  const items = event.clipboardData?.items
  if (!items) return
  for (const item of items) {
    if (item.type.startsWith('image/')) {
      const file = item.getAsFile()
      if (file) {
        event.preventDefault()
        await uploadImageFile(file)
        return
      }
    }
  }
}

const handleFetchFavicon = async () => {
  if (!faviconDomain.value.trim()) return
  fetchingFavicon.value = true
  try {
    const aliases = form.service.trim() ? [form.service.trim()] : []
    const item = await iconStore.fetchByDomain({
      domain: faviconDomain.value.trim(),
      name: form.service.trim() || undefined,
      aliases
    })
    form.iconId = item.id
    faviconDomain.value = ''
    bus.notify(`已抓取图标「${item.name}」`, 'success')
  } catch (error) {
    bus.notify(String(error), 'error')
  } finally {
    fetchingFavicon.value = false
  }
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
    form.iconId = draft.iconId
    const matchedProvider = findProvider(draft.service)
    selectedProvider.value = matchedProvider?.id ?? CUSTOM_PROVIDER_ID
    lastCustomService.value = matchedProvider ? '' : draft.service
  },
  { immediate: true }
)

const submit = () => emit('save', { ...form })
</script>

<style scoped>
.icon-picker-panel {
  border: 1px solid var(--border-subtle, #e2e8f0);
  border-radius: 12px;
  padding: 12px;
  background: var(--surface-muted, #f8fafc);
}

.icon-picker-header {
  display: flex;
  gap: 12px;
  align-items: flex-start;
}

.icon-picker-preview {
  width: 44px;
  height: 44px;
  flex-shrink: 0;
  margin-top: 2px;
}

.icon-picker-controls {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.icon-picker-title {
  font-size: 12px;
  color: var(--text-muted, #64748b);
}

.icon-picker-row {
  display: flex;
  gap: 8px;
  align-items: center;
}

.icon-select,
.favicon-domain-input {
  flex: 1;
  min-width: 0;
}

.icon-action-btn {
  flex-shrink: 0;
  white-space: nowrap;
  padding: 6px 10px;
  font-size: 13px;
}

.hidden-file-input {
  display: none;
}
</style>
