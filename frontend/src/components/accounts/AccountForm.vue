<template>
  <form class="panel form-grid" @submit.prevent="submit">
    <label>
      Service
      <input v-model="form.service" required />
    </label>
    <label>
      Account
      <input v-model="form.accountName" required />
    </label>
    <label>
      Type
      <select v-model="form.otpType">
        <option value="totp">TOTP</option>
        <option value="hotp">HOTP</option>
        <option value="steam">Steam</option>
      </select>
    </label>
    <label>
      Secret
      <input v-model="form.secret" required />
    </label>
    <label>
      Algorithm
      <select v-model="form.algorithm">
        <option value="sha1">SHA1</option>
        <option value="sha256">SHA256</option>
        <option value="sha512">SHA512</option>
      </select>
    </label>
    <label>
      Digits
      <input v-model.number="form.digits" type="number" min="1" max="10" />
    </label>
    <label>
      Period
      <input v-model.number="form.period" type="number" min="1" />
    </label>
    <label>
      Counter
      <input v-model.number="form.counter" type="number" min="0" />
    </label>
    <div class="form-actions">
      <button class="primary-button" type="submit"><Save :size="17" /> Save account</button>
    </div>
  </form>
</template>

<script setup lang="ts">
import { reactive, watch } from 'vue'
import { Save } from 'lucide-vue-next'
import type { AccountDraft, AccountUpsert } from '../../api/types'

const props = defineProps<{
  draft?: AccountDraft
}>()

const emit = defineEmits<{ save: [data: AccountUpsert] }>()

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
  },
  { immediate: true }
)

const submit = () => emit('save', { ...form })
</script>
