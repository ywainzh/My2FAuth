<template>
  <main class="unlock-screen">
    <section class="unlock-panel">
      <div class="brand-mark large"><img :src="appLogo" alt="My2FAuth" /></div>
      <h1>{{ initialized ? '解锁 My2FAuth' : '创建本地保险库' }}</h1>
      <p>{{ initialized ? '输入主密码以打开此本地保险库。' : '你的数据会保存在当前 Windows 账户下的单个 SQLite 文件中。' }}</p>
      <form @submit.prevent="submit">
        <label v-if="!initialized">
          显示名称
          <input v-model="displayName" autocomplete="name" />
        </label>
        <label>
          密码
          <input v-model="password" type="password" autocomplete="current-password" required />
        </label>
        <button class="primary-button full" type="submit">{{ initialized ? '解锁' : '创建保险库' }}</button>
      </form>
      <p v-if="session.error" class="error-text">{{ session.error }}</p>
    </section>
  </main>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import appLogo from '../assets/icons/app-logo.png'
import { useSessionStore } from '../stores/sessionStore'

const router = useRouter()
const session = useSessionStore()
const password = ref('')
const displayName = ref('所有者')
const initialized = computed(() => session.initialized)

onMounted(() => session.refreshStatus())

const submit = async () => {
  if (initialized.value) await session.unlockWithPassword(password.value)
  else await session.setup(password.value, displayName.value)
  router.replace('/accounts')
}
</script>
