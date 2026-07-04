<template>
  <div class="page-grid">
    <section class="panel export-panel">
      <div class="panel-heading">
        <div>
          <span class="eyebrow">可迁移数据</span>
          <h2>导出账户</h2>
        </div>
      </div>
      <fieldset class="segmented">
        <label><input v-model="format" type="radio" value="two_f_auth_json" /> 2FAuth JSON</label>
        <label><input v-model="format" type="radio" value="otp_auth" /> otpauth 列表</label>
      </fieldset>
      <div class="select-list">
        <label v-for="account in accounts.accounts" :key="account.id" class="toggle-line">
          <input v-model="selected" type="checkbox" :value="account.id" />
          {{ accountLabel(account.service, account.accountName) }}
        </label>
      </div>
      <button class="primary-button" @click="runExport"><Download :size="17" /> 导出选中项</button>
    </section>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { Download } from 'lucide-vue-next'
import { exportAccounts } from '../api/importExport'
import { pickExportPath } from '../composables/useDialog'
import { useAccountStore } from '../stores/accountStore'
import { useBusStore } from '../stores/bus'
import { displayService } from '../utils/format'

const accounts = useAccountStore()
const bus = useBusStore()
const selected = ref<number[]>([])
const format = ref<'two_f_auth_json' | 'otp_auth'>('two_f_auth_json')

onMounted(() => accounts.load(false))

const accountLabel = (service: string, accountName: string) => {
  const serviceName = displayService(service, '')
  return serviceName ? `${serviceName} · ${accountName}` : accountName
}

const runExport = async () => {
  const destination = await pickExportPath(format.value === 'two_f_auth_json' ? 'my2fauth-export.json' : 'my2fauth-otpauth.txt')
  if (!destination) return
  const result = await exportAccounts({
    ids: selected.value,
    format: format.value,
    destination,
    includeIcons: true
  })
  bus.notify(`已导出 ${result.count} 个账户`, 'success')
}
</script>
