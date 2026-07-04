<template>
  <div class="panel import-source">
    <label>
      Import payload
      <textarea v-model="payload" rows="9" placeholder="Paste otpauth://, otpauth-migration://, or JSON export"></textarea>
    </label>
    <div class="button-row">
      <button class="secondary-button" @click="chooseFile" type="button"><FolderOpen :size="17" /> Choose file</button>
      <button class="primary-button" @click="$emit('parse', { payload, path })" type="button"><ScanLine :size="17" /> Preview import</button>
    </div>
    <p v-if="path" class="muted">Selected: {{ path }}</p>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { FolderOpen, ScanLine } from 'lucide-vue-next'
import { pickFile } from '../../composables/useDialog'

defineEmits<{ parse: [input: { payload?: string; path?: string }] }>()

const payload = ref('')
const path = ref<string>()

const chooseFile = async () => {
  const selected = await pickFile()
  if (typeof selected === 'string') path.value = selected
}
</script>
