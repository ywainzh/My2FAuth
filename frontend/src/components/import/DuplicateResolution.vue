<template>
  <fieldset class="segmented">
    <label><input v-model="model" type="radio" value="skip" /> 跳过</label>
    <label><input v-model="model" type="radio" value="replace" /> 替换</label>
    <label><input v-model="model" type="radio" value="keep_both" /> 全部保留</label>
  </fieldset>
</template>

<script setup lang="ts">
const model = defineModel<'skip' | 'replace' | 'keep_both'>({ required: true })
</script>
