<template>
  <div class="accounts-workspace">
    <div v-if="serviceFilters.length > 0" class="account-filter-row" aria-label="账户服务筛选">
      <button
        v-for="filter in serviceFilters"
        :key="filter.key"
        class="filter-chip"
        :class="{ active: activeService === filter.key }"
        type="button"
        @click="activeService = filter.key"
      >
        {{ filter.label }}
        <span>{{ filter.count }}</span>
      </button>
    </div>

    <section class="content-stack">
      <AccountList
        :accounts="filteredAccounts"
        :masked="settings.settings?.showOtpAsDots"
        @add="addMenuOpen = true"
        @refresh="refreshCode"
        @reveal="reveal"
      />
    </section>

    <div v-if="secret" class="panel secret-panel account-secret-panel">
      <button class="icon-button" type="button" title="关闭密钥面板" aria-label="关闭密钥面板" @click="secret = undefined">
        <X :size="17" />
      </button>
      <span class="eyebrow">已显示密钥</span>
      <code>{{ secret.secret }}</code>
      <small>{{ secret.uri }}</small>
    </div>

    <AccountAddMenu
      :open="addMenuOpen"
      :busy="importing"
      @toggle="addMenuOpen = !addMenuOpen"
      @close="addMenuOpen = false"
      @manual="openManualDialog"
      @import="importQrImage"
    />

    <AddAccountDialog :open="addDialogOpen" @close="addDialogOpen = false" @saved="afterSaved" />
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
import { computed, onMounted, ref, watch } from 'vue'
import { X } from 'lucide-vue-next'
import AccountAddMenu from '../components/accounts/AccountAddMenu.vue'
import AddAccountDialog from '../components/accounts/AddAccountDialog.vue'
import AccountList from '../components/accounts/AccountList.vue'
import ImportPreviewDialog from '../components/accounts/ImportPreviewDialog.vue'
import { commitImport, parseImport } from '../api/importExport'
import type { ImportPreview } from '../api/types'
import { pickQrImageFile } from '../composables/useDialog'
import { useAccountStore } from '../stores/accountStore'
import { useBusStore } from '../stores/bus'
import { useSettingsStore } from '../stores/settingsStore'
import { displayService } from '../utils/format'
import { findProvider } from '../utils/providers'

const accounts = useAccountStore()
const settings = useSettingsStore()
const bus = useBusStore()
const secret = ref<{ secret: string; uri: string }>()
const addDialogOpen = ref(false)
const addMenuOpen = ref(false)
const importing = ref(false)
const importPreview = ref<ImportPreview>()
const committingImport = ref(false)
const importCommitError = ref('')
const activeService = ref('all')

const PINNED_SERVICE_ORDER = new Map([
  ['google', 0],
  ['chatgpt', 1],
  ['github', 2],
  ['anthropic', 3]
])

onMounted(async () => {
  await Promise.all([accounts.load(true), settings.load()])
})

const serviceFilters = computed(() => {
  const counts = new Map<string, { key: string; label: string; count: number }>()

  for (const account of accounts.accounts) {
    const label = serviceFilterLabel(account.service)
    const key = label.trim().toLowerCase()
    const current = counts.get(key)
    if (current) {
      current.count += 1
    } else {
      counts.set(key, { key, label, count: 1 })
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

const reveal = async (id: number) => {
  secret.value = await accounts.reveal(id)
}

const openManualDialog = () => {
  addMenuOpen.value = false
  addDialogOpen.value = true
}

const normalizePickedPath = (value: unknown) => {
  if (Array.isArray(value)) return value[0] as string | undefined
  return typeof value === 'string' ? value : undefined
}

const importQrImage = async () => {
  addMenuOpen.value = false
  try {
    const path = normalizePickedPath(await pickQrImageFile())
    if (!path) return

    importing.value = true
    importCommitError.value = ''
    importPreview.value = await parseImport({ path })
  } catch (err) {
    bus.notify(String(err), 'error')
  } finally {
    importing.value = false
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

const afterSaved = () => {
  secret.value = undefined
}
</script>
