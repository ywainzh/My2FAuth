<template>
  <div v-if="open" class="dialog-backdrop" @click.self="close">
    <section class="account-dialog" role="dialog" aria-modal="true" aria-labelledby="add-account-title">
      <header class="dialog-header">
        <div>
          <span class="eyebrow">本地添加</span>
          <h2 id="add-account-title">添加 2FA 账户</h2>
        </div>
        <button class="icon-button" type="button" aria-label="关闭添加账户弹框" @click="close">
          <X :size="19" />
        </button>
      </header>

      <div class="add-mode-tabs" role="tablist" aria-label="添加方式">
        <button
          v-for="mode in modes"
          :key="mode.id"
          type="button"
          role="tab"
          :aria-selected="activeMode === mode.id"
          :class="{ active: activeMode === mode.id }"
          @click="switchMode(mode.id)"
        >
          <component :is="mode.icon" :size="17" />
          {{ mode.label }}
        </button>
      </div>

      <div class="dialog-scroll-area">
        <div v-if="activeMode === 'uri'" class="dialog-tool-panel">
          <label>
            otpauth:// 链接
            <textarea v-model="uri" rows="4" placeholder="粘贴 otpauth://totp/... 链接"></textarea>
          </label>
          <button class="secondary-button" type="button" :disabled="busy" @click="parseUri">
            <ScanLine :size="17" />
            解析链接
          </button>
        </div>

        <div v-if="activeMode === 'qr'" class="dialog-tool-panel">
          <div class="qr-drop">
            <QrCode :size="30" />
            <strong>选择二维码图片</strong>
            <span>支持 PNG、JPG、JPEG 图片，解析后会自动填入账户信息。</span>
            <button class="secondary-button" type="button" :disabled="busy" @click="pickQrImage">
              <Upload :size="17" />
              选择图片
            </button>
          </div>
          <label v-if="decodedText">
            已识别内容
            <textarea :value="decodedText" rows="3" readonly></textarea>
          </label>
        </div>

        <p v-if="error" class="error-text dialog-error">{{ error }}</p>

        <AccountForm
          :key="formKey"
          :draft="draft"
          :saving="saving"
          submit-label="添加"
          @cancel="close"
          @save="save"
        />
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { Link2, KeyRound, QrCode, ScanLine, Upload, X } from 'lucide-vue-next'
import { computed, ref, watch } from 'vue'
import { decodeQrImage } from '../../api/importExport'
import type { AccountDraft, AccountUpsert } from '../../api/types'
import { pickQrImageFile } from '../../composables/useDialog'
import { useAccountStore } from '../../stores/accountStore'
import { useBusStore } from '../../stores/bus'
import AccountForm from './AccountForm.vue'

type AddMode = 'secret' | 'qr' | 'uri'

const props = defineProps<{
  open: boolean
}>()

const emit = defineEmits<{
  close: []
  saved: []
}>()

const accounts = useAccountStore()
const bus = useBusStore()

const modes = [
  { id: 'secret' as const, label: '粘贴密钥', icon: KeyRound },
  { id: 'qr' as const, label: '扫描二维码', icon: QrCode },
  { id: 'uri' as const, label: '从链接', icon: Link2 }
]

const activeMode = ref<AddMode>('secret')
const draft = ref<AccountDraft>()
const uri = ref('')
const decodedText = ref('')
const error = ref('')
const saving = ref(false)
const parsing = ref(false)
const formKey = ref(0)
const busy = computed(() => saving.value || parsing.value)

watch(
  () => props.open,
  (open) => {
    if (open) resetDialog()
  }
)

const resetDialog = () => {
  activeMode.value = 'secret'
  draft.value = undefined
  uri.value = ''
  decodedText.value = ''
  error.value = ''
  saving.value = false
  parsing.value = false
  formKey.value += 1
}

const switchMode = (mode: AddMode) => {
  activeMode.value = mode
  error.value = ''
}

const normalizePickedPath = (value: unknown) => {
  if (Array.isArray(value)) return value[0] as string | undefined
  return typeof value === 'string' ? value : undefined
}

const parseUri = async () => {
  const text = uri.value.trim()
  if (!text) {
    error.value = '请先粘贴 otpauth:// 链接'
    return
  }

  parsing.value = true
  error.value = ''
  try {
    draft.value = await accounts.previewUri(text)
    formKey.value += 1
    bus.notify('链接已解析', 'success')
  } catch (err) {
    error.value = String(err)
  } finally {
    parsing.value = false
  }
}

const pickQrImage = async () => {
  parsing.value = true
  error.value = ''
  try {
    const path = normalizePickedPath(await pickQrImageFile())
    if (!path) return

    const decoded = await decodeQrImage(path)
    decodedText.value = decoded.text
    uri.value = decoded.text
    draft.value = await accounts.previewUri(decoded.text)
    formKey.value += 1
    bus.notify('二维码已解析', 'success')
  } catch (err) {
    error.value = String(err)
  } finally {
    parsing.value = false
  }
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
