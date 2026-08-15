<template>
  <aside class="sidebar">
    <div class="brand">
      <div class="brand-mark"><img :src="appLogo" alt="My2FAuth" /></div>
      <div>
        <UiHeading as="strong" variant="brand">My2FAuth</UiHeading>
        <UiText as="span" variant="caption" tone="muted">本地保险库</UiText>
      </div>
    </div>
    <nav class="nav-list">
      <RouterLink to="/accounts"><KeyRound :size="18" /> 账户</RouterLink>
      <RouterLink to="/manage"><ListChecks :size="18" /> 账号管理</RouterLink>
      <RouterLink to="/settings"><Settings :size="18" /> 设置</RouterLink>
    </nav>
  </aside>
</template>

<script setup lang="ts">
import { KeyRound, ListChecks, Settings } from 'lucide-vue-next'
import appLogo from '../../assets/icons/app-logo.png'
import UiHeading from '../ui/UiHeading.vue'
import UiText from '../ui/UiText.vue'
</script>
