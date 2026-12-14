<template>
  <form class="account-form" @submit.prevent="submit" @paste="handlePaste">
    <div class="form-field-stack">
      <label>
        密钥 Secret（Base32 格式）
        <input v-model.trim="form.secret" required autocomplete="off" placeholder="例如：JBSWY3DPEHPK3PXP" />
      </label>

      <div class="provider-field">
        <div ref="providerComboRef" class="form-control-group">
          <span class="field-label">服务商（可选）</span>
          <div class="provider-combobox" :class="{ open: providerDropdownOpen }">
            <div class="provider-input-wrap">
              <div
                class="provider-inline-icon"
                :style="{ color: activeProviderMeta.color, background: activeProviderMeta.background }"
              >
                <img v-if="activeProviderMeta.logoUrl" :src="activeProviderMeta.logoUrl" :alt="activeProviderMeta.name" />
                <template v-else>{{ activeProviderMeta.logoText }}</template>
              </div>
              <input
                ref="providerInputRef"
                v-model="providerQuery"
                type="text"
                class="provider-search-input"
                autocomplete="off"
                role="combobox"
                aria-label="搜索或选择服务商"
                :aria-expanded="providerDropdownOpen"
                placeholder="搜索服务商（如 Google、阿里云、GitHub）或选自定义"
                @focus="openProviderDropdown"
                @input="handleProviderInput"
                @keydown="handleProviderKeydown"
              />
              <button
                v-if="providerQuery"
                type="button"
                class="provider-clear-btn"
                title="清空搜索"
                aria-label="清空搜索"
                @mousedown.prevent
                @click="clearProviderSearch"
              >
                <X :size="14" />
              </button>
              <button
                type="button"
                class="provider-toggle-btn"
                aria-label="展开服务商列表"
                @mousedown.prevent
                @click="toggleProviderDropdown"
              >
                <ChevronDown :size="15" :class="{ rotated: providerDropdownOpen }" />
              </button>
            </div>

            <div v-if="providerDropdownOpen" class="provider-dropdown" role="listbox">
              <button
                v-for="(provider, index) in filteredProviderOptions"
                :key="provider.id"
                type="button"
                role="option"
                class="provider-option"
                :class="{
                  selected: provider.id === selectedProvider,
                  highlighted: index === highlightedIndex
                }"
                :aria-selected="provider.id === selectedProvider"
                @mousedown.prevent
                @mouseenter="highlightedIndex = index"
                @click="selectProviderOption(provider.id)"
              >
                <span
                  class="provider-option-icon"
                  :style="{ color: provider.color, background: provider.background }"
                >
                  <img v-if="provider.logoUrl" :src="provider.logoUrl" :alt="provider.name" />
                  <template v-else>{{ provider.logoText }}</template>
                </span>
                <span class="provider-option-name">{{ provider.name }}</span>
                <Check v-if="provider.id === selectedProvider" :size="14" class="provider-option-check" />
              </button>

              <button
                v-if="showUseAsCustomAction"
                type="button"
                class="provider-option provider-option-custom"
                :class="{ highlighted: highlightedIndex === filteredProviderOptions.length }"
                @mousedown.prevent
                @mouseenter="highlightedIndex = filteredProviderOptions.length"
                @click="useQueryAsCustomService"
              >
                <span class="provider-option-icon custom-badge">+</span>
                <span class="provider-option-name">使用自定义服务「{{ providerQuery.trim() }}」</span>
              </button>

              <div v-if="filteredProviderOptions.length === 0 && !showUseAsCustomAction" class="provider-empty">
                未找到匹配的服务商
              </div>
            </div>
          </div>
        </div>

        <label v-if="isCustomProvider" class="custom-provider-input">
          自定义服务名称（issuer，可选）
          <input v-model.trim="form.service" autocomplete="off" placeholder="如：公司 VPN、内网系统" />
        </label>
      </div>

      <div class="form-control-group">
        <div class="field-label-row">
          <span class="field-label">账户头像</span>
          <span class="field-hint">支持上传、粘贴图片或按域名抓取</span>
        </div>
        <div class="avatar-row">
          <div
            class="account-icon avatar-preview"
            :class="{ custom: previewProvider.id === 'custom' }"
            :style="{ color: previewProvider.color, background: previewProvider.background }"
          >
            <img v-if="previewProvider.logoUrl" :src="previewProvider.logoUrl" :alt="previewProvider.name" />
            <template v-else>{{ previewProvider.logoText }}</template>
          </div>
          <select v-model="selectedIconIdValue" class="avatar-select" aria-label="选择自定义图标">
            <option value="">自动匹配（内置 / 图标库）</option>
            <option v-for="icon in iconStore.icons" :key="icon.id" :value="String(icon.id)">
              {{ icon.name }}（{{ sourceLabel(icon.source) }}）
            </option>
          </select>
          <button
            class="secondary-button avatar-action-btn"
            type="button"
            :disabled="uploading"
            title="上传本地图片"
            @click="triggerFileInput"
          >
            <Upload :size="14" />
            {{ uploading ? '上传中...' : '上传' }}
          </button>
          <button
            class="secondary-button avatar-action-btn"
            :class="{ active: showFaviconInput }"
            type="button"
            title="按网站域名抓取图标"
            @click="toggleFaviconInput"
          >
            <Globe :size="14" />
            抓取
          </button>
          <input
            ref="fileInputRef"
            type="file"
            accept="image/png,image/jpeg,image/webp,image/svg+xml,image/x-icon,image/gif"
            class="hidden-file-input"
            @change="handleFileChange"
          />
        </div>
        <div v-if="showFaviconInput" class="favicon-fetch-row">
          <input
            ref="faviconInputRef"
            v-model.trim="faviconDomain"
            class="favicon-domain-input"
            type="text"
            autocomplete="off"
            placeholder="输入网站域名，如 notion.so"
            @keydown.enter.prevent="handleFetchFavicon"
          />
          <button
            class="secondary-button avatar-action-btn"
            type="button"
            :disabled="fetchingFavicon || !faviconDomain"
            @click="handleFetchFavicon"
          >
            {{ fetchingFavicon ? '抓取中...' : '获取' }}
          </button>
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
import { Check, ChevronDown, Globe, Save, Upload, X } from 'lucide-vue-next'
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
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

const providerComboRef = ref<HTMLElement | null>(null)
const providerInputRef = ref<HTMLInputElement | null>(null)
const providerDropdownOpen = ref(false)
const providerQuery = ref(CUSTOM_PROVIDER.name)
const isFilteringProviders = ref(false)
const highlightedIndex = ref(0)

const fileInputRef = ref<HTMLInputElement | null>(null)
const faviconInputRef = ref<HTMLInputElement | null>(null)
const uploading = ref(false)
const fetchingFavicon = ref(false)
const faviconDomain = ref('')
const showFaviconInput = ref(false)

const activeProviderMeta = computed(() => {
  if (selectedProvider.value === CUSTOM_PROVIDER_ID) return CUSTOM_PROVIDER
  return SERVICE_PROVIDERS.find((item) => item.id === selectedProvider.value) ?? CUSTOM_PROVIDER
})

const filteredProviderOptions = computed(() => {
  const keyword = isFilteringProviders.value ? providerQuery.value.trim().toLowerCase() : ''
  if (!keyword) return providerOptions
  return providerOptions.filter((provider) => {
    if (provider.name.toLowerCase().includes(keyword)) return true
    if (provider.id.toLowerCase().includes(keyword)) return true
    return provider.aliases.some((alias) => alias.toLowerCase().includes(keyword))
  })
})

const showUseAsCustomAction = computed(() => {
  const keyword = providerQuery.value.trim()
  if (!isFilteringProviders.value || !keyword) return false
  const normalized = keyword.toLowerCase()
  return !providerOptions.some(
    (provider) => provider.name.toLowerCase() === normalized || provider.id.toLowerCase() === normalized
  )
})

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

const syncProviderQuery = () => {
  providerQuery.value = activeProviderMeta.value.name
  isFilteringProviders.value = false
}

const openProviderDropdown = () => {
  providerDropdownOpen.value = true
  isFilteringProviders.value = false
  const currentIdx = filteredProviderOptions.value.findIndex((item) => item.id === selectedProvider.value)
  highlightedIndex.value = currentIdx >= 0 ? currentIdx : 0
  nextTick(() => {
    providerInputRef.value?.select()
  })
}

const closeProviderDropdown = () => {
  providerDropdownOpen.value = false
  syncProviderQuery()
}

const toggleProviderDropdown = () => {
  if (providerDropdownOpen.value) {
    closeProviderDropdown()
  } else {
    providerInputRef.value?.focus()
    openProviderDropdown()
  }
}

const handleProviderInput = () => {
  providerDropdownOpen.value = true
  isFilteringProviders.value = true
  highlightedIndex.value = 0
}

const clearProviderSearch = () => {
  providerQuery.value = ''
  isFilteringProviders.value = true
  providerDropdownOpen.value = true
  highlightedIndex.value = 0
  providerInputRef.value?.focus()
}

const chooseProvider = (providerId: string) => {
  selectedProvider.value = providerId
  if (form.service.trim() && !findProvider(form.service)) {
    lastCustomService.value = form.service
  }

  if (providerId === CUSTOM_PROVIDER_ID) {
    form.service = lastCustomService.value
    syncProviderQuery()
    return
  }

  const provider = SERVICE_PROVIDERS.find((item) => item.id === providerId)
  if (provider) form.service = provider.name
  syncProviderQuery()
}

const selectProviderOption = (providerId: string) => {
  chooseProvider(providerId)
  providerDropdownOpen.value = false
}

const useQueryAsCustomService = () => {
  const customName = providerQuery.value.trim()
  selectedProvider.value = CUSTOM_PROVIDER_ID
  lastCustomService.value = customName
  form.service = customName
  providerDropdownOpen.value = false
  syncProviderQuery()
}

const handleProviderKeydown = (event: KeyboardEvent) => {
  const totalOptions = filteredProviderOptions.value.length + (showUseAsCustomAction.value ? 1 : 0)

  if (event.key === 'ArrowDown') {
    event.preventDefault()
    if (!providerDropdownOpen.value) {
      openProviderDropdown()
      return
    }
    if (totalOptions > 0) {
      highlightedIndex.value = (highlightedIndex.value + 1) % totalOptions
    }
  } else if (event.key === 'ArrowUp') {
    event.preventDefault()
    if (!providerDropdownOpen.value) {
      openProviderDropdown()
      return
    }
    if (totalOptions > 0) {
      highlightedIndex.value = (highlightedIndex.value - 1 + totalOptions) % totalOptions
    }
  } else if (event.key === 'Enter' && providerDropdownOpen.value) {
    event.preventDefault()
    if (highlightedIndex.value < filteredProviderOptions.value.length) {
      selectProviderOption(filteredProviderOptions.value[highlightedIndex.value].id)
    } else if (showUseAsCustomAction.value) {
      useQueryAsCustomService()
    }
  } else if (event.key === 'Escape' && providerDropdownOpen.value) {
    event.preventDefault()
    closeProviderDropdown()
  }
}

const handleDocumentPointerDown = (event: MouseEvent) => {
  if (!providerDropdownOpen.value) return
  if (providerComboRef.value && !providerComboRef.value.contains(event.target as Node)) {
    closeProviderDropdown()
  }
}

onMounted(() => {
  void iconStore.ensureLoaded()
  document.addEventListener('mousedown', handleDocumentPointerDown)
})

onBeforeUnmount(() => {
  document.removeEventListener('mousedown', handleDocumentPointerDown)
})

const triggerFileInput = () => {
  fileInputRef.value?.click()
}

const toggleFaviconInput = () => {
  showFaviconInput.value = !showFaviconInput.value
  if (showFaviconInput.value) {
    nextTick(() => faviconInputRef.value?.focus())
  }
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
    showFaviconInput.value = false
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
    if (!draft) {
      syncProviderQuery()
      return
    }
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
    syncProviderQuery()
  },
  { immediate: true }
)

const submit = () => emit('save', { ...form })
</script>

<style scoped>
.form-control-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.field-label-row {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 8px;
}

.field-label {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-main);
}

.field-hint {
  font-size: 12px;
  color: var(--text-muted);
}

/* 可搜索服务商下拉选择器 */
.provider-combobox {
  position: relative;
}

.provider-input-wrap {
  position: relative;
  display: flex;
  align-items: center;
  background: var(--bg-input);
  border: 1px solid var(--border-color);
  border-radius: 10px;
  transition: border-color 0.16s ease, box-shadow 0.16s ease;
}

.provider-input-wrap:focus-within,
.provider-combobox.open .provider-input-wrap {
  border-color: var(--primary);
  box-shadow: 0 0 0 3px var(--focus-ring);
}

.provider-inline-icon {
  width: 22px;
  height: 22px;
  margin-left: 10px;
  border-radius: 6px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 10px;
  font-weight: 700;
  flex-shrink: 0;
  overflow: hidden;
}

.provider-inline-icon img {
  width: 15px;
  height: 15px;
  object-fit: contain;
}

.provider-search-input {
  flex: 1;
  min-width: 0;
  border: none !important;
  background: transparent !important;
  box-shadow: none !important;
  padding: 9px 6px 9px 8px;
  font-size: 14px;
  color: var(--text-main);
}

.provider-search-input:focus {
  outline: none;
}

.provider-clear-btn,
.provider-toggle-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  border: none;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
  border-radius: 6px;
  flex-shrink: 0;
  padding: 0;
}

.provider-toggle-btn {
  margin-right: 4px;
}

.provider-clear-btn:hover,
.provider-toggle-btn:hover {
  color: var(--text-main);
  background: var(--bg-subtle);
}

.provider-toggle-btn svg {
  transition: transform 0.16s ease;
}

.provider-toggle-btn svg.rotated {
  transform: rotate(180deg);
}

.provider-dropdown {
  position: absolute;
  top: calc(100% + 6px);
  left: 0;
  right: 0;
  max-height: 240px;
  overflow-y: auto;
  background: var(--bg-card);
  border: 1px solid var(--border-color);
  border-radius: 12px;
  box-shadow: var(--shadow-popover);
  padding: 4px;
  z-index: 30;
}

.provider-option {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 10px;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: var(--text-main);
  font-size: 13.5px;
  text-align: left;
  cursor: pointer;
  transition: background 0.12s ease;
}

.provider-option.highlighted,
.provider-option:hover {
  background: var(--bg-subtle);
}

.provider-option.selected {
  background: var(--primary-soft);
  color: var(--primary-bright);
  font-weight: 600;
}

.provider-option-icon {
  width: 24px;
  height: 24px;
  border-radius: 6px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 10px;
  font-weight: 700;
  flex-shrink: 0;
  overflow: hidden;
}

.provider-option-icon img {
  width: 16px;
  height: 16px;
  object-fit: contain;
}

.provider-option-icon.custom-badge {
  background: var(--primary-soft);
  color: var(--primary-bright);
  font-size: 14px;
}

.provider-option-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.provider-option-check {
  flex-shrink: 0;
  color: var(--primary-bright);
}

.provider-option-custom {
  border-top: 1px solid var(--border-subtle);
  margin-top: 4px;
  padding-top: 9px;
}

.provider-empty {
  padding: 14px 12px;
  text-align: center;
  font-size: 13px;
  color: var(--text-muted);
}

/* 账户头像行（与表单字段风格统一） */
.avatar-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.avatar-preview {
  width: 38px;
  height: 38px;
  border-radius: 10px;
  flex-shrink: 0;
}

.avatar-select {
  flex: 1;
  min-width: 0;
}

.avatar-action-btn {
  flex-shrink: 0;
  white-space: nowrap;
  height: 38px;
  padding: 0 11px;
  font-size: 13px;
  gap: 5px;
}

.avatar-action-btn.active {
  border-color: var(--primary-border);
  background: var(--primary-soft);
  color: var(--primary-bright);
}

.favicon-fetch-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.favicon-domain-input {
  flex: 1;
  min-width: 0;
}

.hidden-file-input {
  display: none;
}
</style>
