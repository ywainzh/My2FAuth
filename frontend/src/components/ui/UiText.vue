<template>
  <component :is="props.as" class="ui-text" :class="classes" v-bind="$attrs">
    <slot />
  </component>
</template>

<script setup lang="ts">
import { computed } from 'vue'

defineOptions({ inheritAttrs: false })

const props = withDefaults(
  defineProps<{
    as?: string
    variant?: 'body' | 'label' | 'caption' | 'eyebrow'
    tone?: 'default' | 'muted' | 'main'
    weight?: 'regular' | 'medium' | 'semibold' | 'bold'
  }>(),
  {
    as: 'span',
    variant: 'body',
    tone: 'default',
    weight: 'regular'
  }
)

const classes = computed(() => [
  `ui-text--${props.variant}`,
  props.tone !== 'default' && `ui-text--tone-${props.tone}`,
  props.weight !== 'regular' && `ui-text--weight-${props.weight}`
])
</script>
