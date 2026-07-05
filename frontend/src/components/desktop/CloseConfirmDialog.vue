<template>
  <div v-if="open" class="dialog-backdrop close-confirm-backdrop" @click.self="$emit('cancel')">
    <section class="close-confirm-dialog" role="dialog" aria-modal="true" aria-labelledby="close-confirm-title">
      <header class="dialog-header">
        <div>
          <span class="eyebrow">关闭 My2FAuth</span>
          <h2 id="close-confirm-title">要关闭应用吗？</h2>
        </div>
        <button class="icon-button" type="button" aria-label="取消关闭" @click="$emit('cancel')">
          <X :size="19" />
        </button>
      </header>

      <p>你可以直接退出应用，也可以隐藏到系统托盘，稍后从托盘图标恢复窗口。</p>

      <div class="dialog-actions close-confirm-actions">
        <button class="secondary-button" type="button" @click="$emit('cancel')">取消</button>
        <button class="secondary-button" type="button" @click="$emit('hide')">隐藏到托盘</button>
        <button class="primary-button danger-button" type="button" @click="$emit('quit')">关闭应用</button>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { X } from 'lucide-vue-next'

defineProps<{
  open: boolean
}>()

defineEmits<{
  cancel: []
  hide: []
  quit: []
}>()
</script>
