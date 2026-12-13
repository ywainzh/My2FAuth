<template>
  <div class="accounts-workspace">
    <ServiceFilterBar v-if="serviceFilters.length > 0" v-model="activeService" :filters="serviceFilters" />

    <section class="content-stack">
      <div v-if="initialLoading && accounts.accounts.length === 0" class="skeleton-grid" aria-busy="true" aria-label="正在加载账户">
        <div v-for="n in 6" :key="n" class="skeleton-card">
          <div class="skeleton-row">
            <div class="skeleton-avatar skeleton-shimmer"></div>
            <div class="skeleton-lines">
              <div class="skeleton-line short skeleton-shimmer"></div>
              <div class="skeleton-line long skeleton-shimmer"></div>
            </div>
          </div>
          <div class="skeleton-code skeleton-shimmer"></div>
          <div class="skeleton-footer skeleton-shimmer"></div>
        </div>
      </div>
      <AccountList
        v-else
        :accounts="filteredAccounts"
        :masked="settings.settings?.showOtpAsDots"
        @add="addMenuOpen = true"
        @refresh="refreshCode"
      />
    </section>

    <AccountAddMenu
      :open="addMenuOpen"
      :busy="importing"
      @toggle="addMenuOpen = !addMenuOpen"
      @close="addMenuOpen = false"
      @manual="openManualDialog"
      @import="importQrImage"
    />

    <AddAccountDialog :open="addDialogOpen" @close="addDialogOpen = false" />
    <ImportPreviewDialog
      v-if="importPreview"
      :open="true"
      :preview="importPreview"
      :saving="committingImport"
      :error="importCommitError"
      @cancel="cancelImport"
      @complete="completeImport"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import AccountAddMenu from '../components/accounts/AccountAddMenu.vue'
import AddAccountDialog from '../components/accounts/AddAccountDialog.vue'
import AccountList from '../components/accounts/AccountList.vue'
import ImportPreviewDialog from '../components/accounts/ImportPreviewDialog.vue'
import ServiceFilterBar from '../components/accounts/ServiceFilterBar.vue'
import { commitImport, parseImport, parseImportImageBytes, parseImportImages } from '../api/importExport'
import type { ImportPreview } from '../api/types'
import { pickQrImageFiles } from '../composables/useDialog'
import { useAccountStore } from '../stores/accountStore'
import { useBusStore } from '../stores/bus'
import { useIconStore } from '../stores/iconStore'
import { useSettingsStore } from '../stores/settingsStore'
import { displayService } from '../utils/format'
import { findProvider } from '../utils/providers'

const accounts = useAccountStore()
const settings = useSettingsStore()
const iconStore = useIconStore()
const bus = useBusStore()
const addDialogOpen = ref(false)
const addMenuOpen = ref(false)
const importing = ref(false)
const importPreview = ref<ImportPreview>()
const committingImport = ref(false)
const importCommitError = ref('')
const activeService = ref('all')
const initialLoading = ref(true)

const PINNED_SERVICE_ORDER = new Map([
  ['google', 0],
  ['chatgpt', 1],
  ['github', 2],
  ['anthropic', 3]
])

onMounted(async () => {
  window.addEventListener('paste', handleWindowPaste)
  try {
    await Promise.all([accounts.load(true), settings.load()])
  } finally {
    initialLoading.value = false
  }
})

onBeforeUnmount(() => {
  window.removeEventListener('paste', handleWindowPaste)
})

const serviceFilters = computed(() => {
  const counts = new Map<string, { key: string; label: string; count: number; logoUrl?: string }>()

  for (const account of accounts.accounts) {
    const serviceName = displayService(account.service)
    const provider = findProvider(serviceName)
    const label = provider?.name ?? serviceName
    const key = label.trim().toLowerCase()
    const current = counts.get(key)
    if (current) {
      current.count += 1
      if (!current.logoUrl) {
        current.logoUrl = iconStore.resolveProvider(serviceName, account.iconId).logoUrl
      }
    } else {
      const resolved = iconStore.resolveProvider(serviceName, account.iconId)
      counts.set(key, { key, label, count: 1, logoUrl: resolved.logoUrl })
    }
  }

  const filters = [...counts.values()].sort((a, b) => {
    const aPriority = PINNED_SERVICE_ORDER.get(a.key)
    const bPriority = PINNED_SERVICE_ORDER.get(b.key)

    if (aPriority !== undefined || bPriority !== undefined) {
      return (aPriority ?? Number.MAX_SAFE_INTEGER) - (bPriority ?? Number.MAX_SAFE_INTEGER)
    }

    return a.label.localeCompare(b.label, 'zh-CN')
  })
  return accounts.accounts.length > 0
    ? [{ key: 'all', label: '全部', count: accounts.accounts.length }, ...filters]
    : []
})

const filteredAccounts = computed(() => {
  if (activeService.value === 'all') return accounts.accounts
  return accounts.accounts.filter((account) => {
    const label = serviceFilterLabel(account.service)
    return label.trim().toLowerCase() === activeService.value
  })
})

const serviceFilterLabel = (service: string) => {
  const serviceName = displayService(service)
  return findProvider(serviceName)?.name ?? serviceName
}

watch(serviceFilters, (filters) => {
  if (!filters.some((filter) => filter.key === activeService.value)) {
    activeService.value = 'all'
  }
})

const refreshCode = (id: number) => accounts.codeFor(id)

const openManualDialog = () => {
  addMenuOpen.value = false
  addDialogOpen.value = true
}

const normalizePickedPaths = (value: unknown): string[] => {
  if (Array.isArray(value)) {
    return value.filter((item): item is string => typeof item === 'string' && item.trim().length > 0)
  }
  return typeof value === 'string' && value.trim().length > 0 ? [value] : []
}

const importQrImage = async () => {
  addMenuOpen.value = false
  try {
    const paths = normalizePickedPaths(await pickQrImageFiles())
    if (paths.length === 0) return

    importing.value = true
    importCommitError.value = ''
    importPreview.value = await parseImportImages(paths)
  } catch (err) {
    bus.notify(String(err), 'error')
  } finally {
    importing.value = false
  }
}

const isEditableElement = (target: EventTarget | null) => {
  if (!(target instanceof HTMLElement)) return false
  const tag = target.tagName
  return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target.isContentEditable
}

const handleWindowPaste = async (event: ClipboardEvent) => {
  if (importing.value || addDialogOpen.value || importPreview.value) return
  if (isEditableElement(event.target) || isEditableElement(document.activeElement)) return

  const clipboard = event.clipboardData
  if (!clipboard) return

  const imageItem = Array.from(clipboard.items).find((item) => item.type.startsWith('image/'))
  if (imageItem) {
    const file = imageItem.getAsFile()
    if (!file) return
    event.preventDefault()
    addMenuOpen.value = false
    importing.value = true
    importCommitError.value = ''
    try {
      const buffer = await file.arrayBuffer()
      const bytes = Array.from(new Uint8Array(buffer))
      importPreview.value = await parseImportImageBytes(bytes)
    } catch (err) {
      bus.notify(String(err), 'error')
    } finally {
      importing.value = false
    }
    return
  }

  const text = clipboard.getData('text/plain').trim()
  if (/^(otpauth(-migration)?:\/\/|steam:\/\/)/i.test(text)) {
    event.preventDefault()
    addMenuOpen.value = false
    importing.value = true
    importCommitError.value = ''
    try {
      importPreview.value = await parseImport({ payload: text })
    } catch (err) {
      bus.notify(String(err), 'error')
    } finally {
      importing.value = false
    }
  }
}

const cancelImport = () => {
  if (committingImport.value) return
  importPreview.value = undefined
  importCommitError.value = ''
}

const completeImport = async () => {
  if (!importPreview.value) return
  committingImport.value = true
  importCommitError.value = ''
  try {
    const result = await commitImport(importPreview.value.items, 'skip')
    await accounts.load(true)
    importPreview.value = undefined
    bus.notify(`已添加 ${result.inserted} 个账户，跳过 ${result.skipped} 个重复项`, 'success')
  } catch (err) {
    importCommitError.value = String(err)
  } finally {
    committingImport.value = false
  }
}

</script>
