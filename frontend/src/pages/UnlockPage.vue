<template>
  <main class="unlock-screen">
    <section class="unlock-panel">
      <div class="brand-mark large">2F</div>
      <h1>{{ initialized ? 'Unlock My2FAuth' : 'Create local vault' }}</h1>
      <p>{{ initialized ? 'Enter your master password to open this local vault.' : 'Your data stays in one SQLite file on this Windows account.' }}</p>
      <form @submit.prevent="submit">
        <label v-if="!initialized">
          Display name
          <input v-model="displayName" autocomplete="name" />
        </label>
        <label>
          Password
          <input v-model="password" type="password" autocomplete="current-password" required />
        </label>
        <button class="primary-button full" type="submit">{{ initialized ? 'Unlock' : 'Create vault' }}</button>
      </form>
      <p v-if="session.error" class="error-text">{{ session.error }}</p>
    </section>
  </main>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useSessionStore } from '../stores/sessionStore'

const router = useRouter()
const session = useSessionStore()
const password = ref('')
const displayName = ref('Owner')
const initialized = computed(() => session.initialized)

onMounted(() => session.refreshStatus())

const submit = async () => {
  if (initialized.value) await session.unlockWithPassword(password.value)
  else await session.setup(password.value, displayName.value)
  router.replace('/accounts')
}
</script>
