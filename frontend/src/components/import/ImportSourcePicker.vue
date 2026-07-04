<template>
  <div class="panel import-source">
    <label>
      导入内容
      <textarea v-model="payload" rows="9" placeholder="粘贴 otpauth://、otpauth-migration:// 或 JSON 导出内容"></textarea>
    </label>
    <div class="button-row">
      <button class="secondary-button" @click="chooseFile" type="button"><FolderOpen :size="17" /> 选择文件</button>
      <button class="primary-button" @click="$emit('parse', { payload, path })" type="button"><ScanLine :size="17" /> 预览导入</button>
    </div>
    <p v-if="path" class="muted">已选择：{{ path }}</p>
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
