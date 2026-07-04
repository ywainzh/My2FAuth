<template>
  <div class="app-shell">
    <Sidebar />
    <main class="workspace">
      <TopBar />
      <section class="workspace-body">
        <slot />
      </section>
    </main>
  </div>
</template>

<script setup lang="ts">
import Sidebar from './Sidebar.vue'
import TopBar from './TopBar.vue'
</script>
