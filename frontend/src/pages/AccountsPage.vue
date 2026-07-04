<template>
  <div class="page-grid accounts-page">
    <section class="content-stack">
      <div class="toolbar panel">
        <div class="search-box">
          <Search :size="18" />
          <input v-model="accounts.search" placeholder="Search service or account" @input="accounts.load()" />
        </div>
        <button class="secondary-button" @click="accounts.load(true)"><RefreshCcw :size="17" /> Refresh</button>
      </div>
      <AccountList
        :accounts="accounts.accounts"
        :masked="settings.settings?.showOtpAsDots"
        @refresh="refreshCode"
        @reveal="reveal"
        @delete="remove"
      />
    </section>
    <aside class="right-rail">
      <div class="panel">
        <span class="eyebrow">Quick add</span>
        <label>
          otpauth URI
          <textarea v-model="uri" rows="4"></textarea>
        </label>
        <button class="primary-button" @click="preview"><ScanLine :size="17" /> Parse URI</button>
      </div>
      <AccountForm :draft="draft" @save="save" />
      <div v-if="secret" class="panel secret-panel">
        <span class="eyebrow">Revealed</span>
        <code>{{ secret.secret }}</code>
        <small>{{ secret.uri }}</small>
      </div>
    </aside>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { RefreshCcw, ScanLine, Search } from 'lucide-vue-next'
import AccountForm from '../components/accounts/AccountForm.vue'
import AccountList from '../components/accounts/AccountList.vue'
import type { AccountDraft, AccountUpsert } from '../api/types'
import { useAccountStore } from '../stores/accountStore'
import { useBusStore } from '../stores/bus'
import { useSettingsStore } from '../stores/settingsStore'

const accounts = useAccountStore()
const settings = useSettingsStore()
const bus = useBusStore()
const uri = ref('')
const draft = ref<AccountDraft>()
const secret = ref<{ secret: string; uri: string }>()

onMounted(async () => {
  await Promise.all([accounts.load(true), settings.load()])
})

const preview = async () => {
  draft.value = await accounts.previewUri(uri.value)
}

const save = async (data: AccountUpsert) => {
  await accounts.save(data)
  bus.notify('Account saved', 'success')
}

const refreshCode = (id: number) => accounts.codeFor(id)

const reveal = async (id: number) => {
  secret.value = await accounts.reveal(id)
}

const remove = async (id: number) => {
  await accounts.remove(id)
  bus.notify('Account deleted', 'success')
}
</script>
