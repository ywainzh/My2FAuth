<template>
  <div class="app-shell">
    <main class="workspace">
      <TopBar />
      <section class="workspace-body">
        <slot />
      </section>
    </main>
  </div>
</template>

<script setup lang="ts">
import TopBar from './TopBar.vue'
</script>
