<template>
  <component :is="props.as" class="ui-heading" :class="`ui-heading--${props.variant}`" v-bind="$attrs">
    <slot />
  </component>
</template>

<script setup lang="ts">
defineOptions({ inheritAttrs: false })

const props = withDefaults(
  defineProps<{
    as?: string
    variant?: 'page' | 'section' | 'card' | 'brand'
  }>(),
  {
    as: 'h2',
    variant: 'section'
  }
)
</script>
