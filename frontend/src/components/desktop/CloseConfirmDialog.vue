<template>
  <div v-if="open" class="dialog-backdrop close-confirm-backdrop" @click.self="$emit('cancel')">
    <section class="close-confirm-dialog" role="dialog" aria-modal="true" aria-labelledby="close-confirm-title">
      <header class="close-confirm-header">
        <h2 id="close-confirm-title">关闭 My2FAuth</h2>
        <button class="icon-button" type="button" aria-label="取消关闭" @click="$emit('cancel')">
          <X :size="19" />
        </button>
      </header>

      <div class="close-confirm-options">
        <button class="close-confirm-option close-confirm-hide" type="button" @click="$emit('hide')">
          <span class="close-confirm-option-icon"><Minimize2 :size="18" /></span>
          <span>隐藏到托盘</span>
        </button>
        <button class="close-confirm-option close-confirm-quit" type="button" @click="$emit('quit')">
          <span class="close-confirm-option-icon"><Power :size="18" /></span>
          <span>退出应用</span>
        </button>
      </div>

      <button class="close-confirm-cancel" type="button" @click="$emit('cancel')">取消</button>
    </section>
  </div>
</template>

<script setup lang="ts">
import { Minimize2, Power, X } from 'lucide-vue-next'

defineProps<{
  open: boolean
}>()

defineEmits<{
  cancel: []
  hide: []
  quit: []
}>()
</script>
