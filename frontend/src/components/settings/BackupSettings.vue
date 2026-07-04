<template>
  <section class="panel">
    <div class="panel-heading">
      <div>
        <span class="eyebrow">本地副本</span>
        <h2>备份</h2>
      </div>
      <button class="primary-button" @click="$emit('backup')"><Archive :size="17" /> 立即备份</button>
    </div>
    <div class="backup-list">
      <div v-for="backup in backups" :key="backup.id" class="backup-row">
        <strong>{{ backupReasonLabel(backup.reason) }}</strong>
        <span>{{ backup.path }}</span>
      </div>
      <p v-if="backups.length === 0" class="muted">暂无备份记录。</p>
    </div>
  </section>
</template>

<script setup lang="ts">
import { Archive } from 'lucide-vue-next'
import type { BackupRow } from '../../api/types'
import { backupReasonLabel } from '../../utils/labels'

defineProps<{ backups: BackupRow[] }>()
defineEmits<{ backup: [] }>()
</script>
