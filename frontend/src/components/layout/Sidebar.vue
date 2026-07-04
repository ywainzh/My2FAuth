<template>
  <aside class="sidebar">
    <div class="brand">
      <div class="brand-mark">2F</div>
      <div>
        <strong>My2FAuth</strong>
        <span>Local vault</span>
      </div>
    </div>
    <nav class="nav-list">
      <RouterLink to="/accounts"><KeyRound :size="18" /> Accounts</RouterLink>
      <RouterLink to="/import"><Upload :size="18" /> Import</RouterLink>
      <RouterLink to="/export"><Download :size="18" /> Export</RouterLink>
      <RouterLink to="/groups"><Folders :size="18" /> Groups</RouterLink>
      <RouterLink to="/settings"><Settings :size="18" /> Settings</RouterLink>
    </nav>
  </aside>
</template>

<script setup lang="ts">
import { Download, Folders, KeyRound, Settings, Upload } from 'lucide-vue-next'
</script>
