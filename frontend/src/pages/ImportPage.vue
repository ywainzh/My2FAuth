<template>
  <div class="page-grid">
    <section class="content-stack">
      <ImportSourcePicker @parse="parse" />
      <DuplicateResolution v-model="duplicateStrategy" />
      <ImportPreview v-if="previewResult" :preview="previewResult" @commit="commit" />
    </section>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import DuplicateResolution from '../components/import/DuplicateResolution.vue'
import ImportPreview from '../components/import/ImportPreview.vue'
import ImportSourcePicker from '../components/import/ImportSourcePicker.vue'
import { commitImport, parseImport } from '../api/importExport'
import type { ImportPreview as ImportPreviewType } from '../api/types'
import { useBusStore } from '../stores/bus'

const previewResult = ref<ImportPreviewType>()
const duplicateStrategy = ref<'skip' | 'replace' | 'keep_both'>('skip')
const bus = useBusStore()

const parse = async (input: { payload?: string; path?: string }) => {
  previewResult.value = await parseImport(input)
}

const commit = async () => {
  if (!previewResult.value) return
  const result = await commitImport(previewResult.value.items, duplicateStrategy.value)
  bus.notify(`Imported ${result.inserted}, skipped ${result.skipped}, replaced ${result.replaced}`, 'success')
}
</script>
