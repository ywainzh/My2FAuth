<template>
  <div class="panel">
    <div class="panel-heading">
      <div>
        <span class="eyebrow">Detected</span>
        <h2>{{ preview.label }}</h2>
      </div>
      <button class="primary-button" @click="$emit('commit')"><Check :size="17" /> Import ready items</button>
    </div>
    <div class="preview-table">
      <div class="preview-row preview-head">
        <span>Status</span>
        <span>Service</span>
        <span>Account</span>
        <span>Type</span>
      </div>
      <div v-for="item in preview.items" :key="item.index" class="preview-row">
        <span :class="`status-${item.status}`">{{ item.status }}</span>
        <span>{{ item.account?.service ?? item.message }}</span>
        <span>{{ item.account?.accountName ?? '—' }}</span>
        <span>{{ item.account?.otpType ?? '—' }}</span>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { Check } from 'lucide-vue-next'
import type { ImportPreview } from '../../api/types'

defineProps<{ preview: ImportPreview }>()
defineEmits<{ commit: [] }>()
</script>
