<template>
  <div class="accounts-workspace">
    <div class="account-filter-row" aria-label="账户分组筛选">
      <button class="filter-chip active" type="button">全部</button>
    </div>

    <section class="content-stack">
      <AccountList
        :accounts="accounts.accounts"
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
import { onMounted, ref } from 'vue'
import { Plus, X } from 'lucide-vue-next'
import AddAccountDialog from '../components/accounts/AddAccountDialog.vue'
import AccountList from '../components/accounts/AccountList.vue'
import { useAccountStore } from '../stores/accountStore'
import { useBusStore } from '../stores/bus'
import { useSettingsStore } from '../stores/settingsStore'

const accounts = useAccountStore()
const settings = useSettingsStore()
const bus = useBusStore()
const secret = ref<{ secret: string; uri: string }>()
const addDialogOpen = ref(false)

onMounted(async () => {
  await Promise.all([accounts.load(true), settings.load()])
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
