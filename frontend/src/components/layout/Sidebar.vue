<template>
  <aside class="sidebar">
    <div class="brand">
      <div class="brand-mark"><img :src="appLogo" alt="My2FAuth" /></div>
      <div>
        <strong>My2FAuth</strong>
        <span>本地保险库</span>
      </div>
    </div>
    <nav class="nav-list">
      <RouterLink to="/accounts"><KeyRound :size="18" /> 账户</RouterLink>
      <RouterLink to="/import"><Upload :size="18" /> 导入</RouterLink>
      <RouterLink to="/export"><Download :size="18" /> 导出</RouterLink>
      <RouterLink to="/groups"><Folders :size="18" /> 分组</RouterLink>
      <RouterLink to="/settings"><Settings :size="18" /> 设置</RouterLink>
    </nav>
  </aside>
</template>

<script setup lang="ts">
import { Download, Folders, KeyRound, Settings, Upload } from 'lucide-vue-next'
import appLogo from '../../assets/icons/app-logo.png'
</script>
