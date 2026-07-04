<template>
  <section class="panel">
    <div class="panel-heading">
      <div>
        <span class="eyebrow">Local copy</span>
        <h2>Backups</h2>
      </div>
      <button class="primary-button" @click="$emit('backup')"><Archive :size="17" /> Backup now</button>
    </div>
    <div class="backup-list">
      <div v-for="backup in backups" :key="backup.id" class="backup-row">
        <strong>{{ backup.reason }}</strong>
        <span>{{ backup.path }}</span>
      </div>
      <p v-if="backups.length === 0" class="muted">No backups recorded yet.</p>
    </div>
  </section>
</template>

<script setup lang="ts">
import { Archive } from 'lucide-vue-next'
import type { BackupRow } from '../../api/types'

defineProps<{ backups: BackupRow[] }>()
defineEmits<{ backup: [] }>()
</script>
