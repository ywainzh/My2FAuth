<template>
  <component :is="props.as" class="ui-mono" :class="`ui-mono--${props.variant}`" v-bind="$attrs">
    <slot />
  </component>
</template>

<script setup lang="ts">
defineOptions({ inheritAttrs: false })

const props = withDefaults(
  defineProps<{
    as?: string
    variant?: 'otp' | 'metric' | 'badge' | 'code'
  }>(),
  {
    as: 'span',
    variant: 'code'
  }
)
</script>
