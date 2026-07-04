<template>
  <section class="panel">
    <div class="panel-heading">
      <div>
        <span class="eyebrow">静态数据</span>
        <h2>加密</h2>
      </div>
      <span class="pill" :class="{ active: enabled }">{{ enabled ? '已启用' : '未启用' }}</span>
    </div>
    <label>
      主密码
      <input v-model="password" type="password" autocomplete="current-password" />
    </label>
    <div class="button-row">
      <button class="primary-button" @click="$emit('enable', password)" type="button"><ShieldCheck :size="17" /> 启用</button>
      <button class="secondary-button" @click="$emit('disable', password)" type="button"><ShieldOff :size="17" /> 关闭</button>
    </div>
  </section>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { ShieldCheck, ShieldOff } from 'lucide-vue-next'

defineProps<{ enabled: boolean }>()
defineEmits<{
  enable: [password: string]
  disable: [password: string]
}>()

const password = ref('')
</script>
