<template>
  <div class="panel">
    <div class="panel-heading">
      <div>
        <span class="eyebrow">已识别</span>
        <h2>{{ preview.label }}</h2>
      </div>
      <button class="primary-button" @click="$emit('commit')"><Check :size="17" /> 导入可用项目</button>
    </div>
    <div class="preview-table">
      <div class="preview-row preview-head">
        <span>状态</span>
        <span>服务</span>
        <span>账户</span>
        <span>类型</span>
      </div>
      <div v-for="item in preview.items" :key="item.index" class="preview-row">
        <span :class="`status-${item.status}`">{{ importStatusLabel(item.status) }}</span>
        <span>{{ item.account?.service ?? item.message }}</span>
        <span>{{ item.account?.accountName ?? '—' }}</span>
        <span>{{ item.account ? otpTypeLabel(item.account.otpType) : '—' }}</span>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { Check } from 'lucide-vue-next'
import type { ImportPreview } from '../../api/types'
import { importStatusLabel, otpTypeLabel } from '../../utils/labels'

defineProps<{ preview: ImportPreview }>()
defineEmits<{ commit: [] }>()
</script>
