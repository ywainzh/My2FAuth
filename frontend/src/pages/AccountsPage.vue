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
        @add="openAddDialog"
        @refresh="refreshCode"
        @reveal="reveal"
        @delete="remove"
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

    <button class="floating-add-button" type="button" aria-label="添加账户" @click="openAddDialog">
      <Plus :size="28" />
    </button>

    <AddAccountDialog :open="addDialogOpen" @close="addDialogOpen = false" @saved="afterSaved" />
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { Plus, X } from 'lucide-vue-next'
import AddAccountDialog from '../components/accounts/AddAccountDialog.vue'
import AccountList from '../components/accounts/AccountList.vue'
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
const activeService = ref('all')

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

  const filters = [...counts.values()].sort((a, b) => a.label.localeCompare(b.label, 'zh-CN'))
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

const remove = async (id: number) => {
  await accounts.remove(id)
  bus.notify('账户已删除', 'success')
}

const openAddDialog = () => {
  addDialogOpen.value = true
}

const afterSaved = () => {
  secret.value = undefined
}
</script>
