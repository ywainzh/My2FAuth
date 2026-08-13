<template>
  <div v-if="open" class="dialog-backdrop" @click.self="close">
    <section class="account-dialog" role="dialog" aria-modal="true" aria-labelledby="add-account-title">
      <header class="dialog-header">
        <div>
          <span class="eyebrow">手动添加</span>
          <h2 id="add-account-title">输入设置密钥</h2>
          <p>填写验证器提供的密钥和账户信息。</p>
        </div>
        <button class="icon-button" type="button" aria-label="关闭添加账户弹框" @click="close">
          <X :size="19" />
        </button>
      </header>

      <div class="dialog-scroll-area">
        <p v-if="error" class="error-text dialog-error">{{ error }}</p>

        <AccountForm
          :saving="saving"
          submit-label="添加账户"
          @cancel="close"
          @save="save"
        />
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { X } from 'lucide-vue-next'
import { computed, ref, watch } from 'vue'
import type { AccountUpsert } from '../../api/types'
import { useAccountStore } from '../../stores/accountStore'
import { useBusStore } from '../../stores/bus'
import AccountForm from './AccountForm.vue'

const props = defineProps<{
  open: boolean
}>()

const emit = defineEmits<{
  close: []
  saved: []
}>()

const accounts = useAccountStore()
const bus = useBusStore()

const error = ref('')
const saving = ref(false)
const busy = computed(() => saving.value)

watch(
  () => props.open,
  (open) => {
    if (open) resetDialog()
  }
)

const resetDialog = () => {
  error.value = ''
  saving.value = false
}

const save = async (data: AccountUpsert) => {
  saving.value = true
  error.value = ''
  try {
    await accounts.save(data)
    bus.notify('账户已保存', 'success')
    emit('saved')
    emit('close')
  } catch (err) {
    error.value = String(err)
  } finally {
    saving.value = false
  }
}

const close = () => {
  if (busy.value) return
  emit('close')
}
</script>
