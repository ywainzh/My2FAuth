<template>
  <div v-if="open" class="account-add-scrim" @click="$emit('close')"></div>
  <div class="account-add-actions" :class="{ open }">
    <div v-if="open" class="account-add-menu" role="menu" aria-label="添加账户方式">
      <button ref="firstAction" type="button" role="menuitem" @click="$emit('manual')">
        <span class="account-add-option-icon"><KeyRound :size="19" /></span>
        <span>
          <strong>输入设置密钥</strong>
          <small>手动填写密钥与账户信息</small>
        </span>
      </button>
      <button type="button" role="menuitem" @click="$emit('import')">
        <span class="account-add-option-icon"><ImagePlus :size="19" /></span>
        <span>
          <strong>导入二维码</strong>
          <small>支持多选图片，或直接 Ctrl+V 粘贴截图</small>
        </span>
      </button>
    </div>

    <button
      class="floating-add-button"
      :class="{ active: open }"
      type="button"
      aria-label="添加账户"
      aria-haspopup="menu"
      :aria-expanded="open"
      :disabled="busy"
      @click="$emit('toggle')"
    >
      <LoaderCircle v-if="busy" :size="25" class="spin-icon" />
      <Plus v-else :size="28" />
    </button>
  </div>
</template>

<script setup lang="ts">
import { ImagePlus, KeyRound, LoaderCircle, Plus } from 'lucide-vue-next'
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'

const props = defineProps<{
  open: boolean
  busy: boolean
}>()

const emit = defineEmits<{
  toggle: []
  close: []
  manual: []
  import: []
}>()

const firstAction = ref<HTMLButtonElement>()

const handleKeydown = (event: KeyboardEvent) => {
  if (event.key === 'Escape' && props.open) emit('close')
}

watch(
  () => props.open,
  async (open) => {
    if (!open) return
    await nextTick()
    firstAction.value?.focus()
  }
)

onMounted(() => window.addEventListener('keydown', handleKeydown))
onBeforeUnmount(() => window.removeEventListener('keydown', handleKeydown))
</script>
