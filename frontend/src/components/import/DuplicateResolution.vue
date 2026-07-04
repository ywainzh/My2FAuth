<template>
  <fieldset class="segmented">
    <label><input v-model="model" type="radio" value="skip" /> Skip</label>
    <label><input v-model="model" type="radio" value="replace" /> Replace</label>
    <label><input v-model="model" type="radio" value="keep_both" /> Keep both</label>
  </fieldset>
</template>

<script setup lang="ts">
const model = defineModel<'skip' | 'replace' | 'keep_both'>({ required: true })
</script>
