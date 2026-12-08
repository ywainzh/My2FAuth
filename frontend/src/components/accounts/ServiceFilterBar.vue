<template>
  <div ref="filterRow" class="account-filter-row" aria-label="账户服务筛选">
    <button
      v-for="filter in visibleFilters"
      :key="filter.key"
      class="filter-chip"
      :class="{ active: modelValue === filter.key }"
      type="button"
      :aria-pressed="modelValue === filter.key"
      @click="selectFilter(filter.key)"
    >
      <span v-if="filter.logoUrl" class="filter-chip-icon" aria-hidden="true">
        <img :src="filter.logoUrl" alt="" />
      </span>
      {{ filter.label }}
      <span class="filter-chip-count">{{ filter.count }}</span>
    </button>

    <div v-if="hiddenFilters.length > 0" class="service-filter-more">
      <button
        ref="moreButton"
        class="filter-chip service-filter-more-button"
        :class="{ active: hiddenFilterIsActive, open: menuOpen }"
        type="button"
        title="更多服务"
        aria-label="更多服务"
        aria-haspopup="menu"
        :aria-expanded="menuOpen"
        @click="menuOpen = !menuOpen"
      >
        <svg class="service-filter-more-icon" viewBox="0 0 24 24" aria-hidden="true">
          <rect x="3" y="3" width="7" height="7" rx="1.5" />
          <rect x="14" y="3" width="7" height="7" rx="1.5" />
          <rect x="3" y="14" width="7" height="7" rx="1.5" />
          <circle cx="17.5" cy="17.5" r="3.5" />
        </svg>
      </button>

      <div
        v-if="menuOpen"
        ref="menu"
        class="service-filter-menu"
        role="menu"
        aria-label="更多服务"
        @keydown="handleMenuKeydown"
      >
        <button
          v-for="filter in hiddenFilters"
          :key="filter.key"
          class="service-filter-menu-item"
          :class="{ active: modelValue === filter.key }"
          type="button"
          role="menuitemradio"
          :aria-checked="modelValue === filter.key"
          :data-filter-key="filter.key"
          @click="selectHiddenFilter(filter.key)"
        >
          <span class="service-filter-menu-main">
            <span v-if="filter.logoUrl" class="filter-chip-icon" aria-hidden="true">
              <img :src="filter.logoUrl" alt="" />
            </span>
            <span class="service-filter-menu-label">{{ filter.label }}</span>
          </span>
          <span class="service-filter-menu-count">{{ filter.count }}</span>
        </button>
      </div>
    </div>

    <div ref="measureRow" class="service-filter-measure" aria-hidden="true">
      <button
        v-for="filter in filters"
        :key="filter.key"
        class="filter-chip"
        type="button"
        tabindex="-1"
        data-measure-chip
      >
        <span v-if="filter.logoUrl" class="filter-chip-icon" aria-hidden="true"></span>
        {{ filter.label }}
        <span class="filter-chip-count">{{ filter.count }}</span>
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'

type ServiceFilter = {
  key: string
  label: string
  count: number
  logoUrl?: string
}

const MORE_BUTTON_WIDTH = 42
const DEFAULT_GAP = 8
const LAYOUT_SAFETY_MARGIN = 2

const props = defineProps<{
  filters: ServiceFilter[]
  modelValue: string
}>()

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

const filterRow = ref<HTMLElement>()
const measureRow = ref<HTMLElement>()
const moreButton = ref<HTMLButtonElement>()
const menu = ref<HTMLElement>()
const menuOpen = ref(false)
const visibleCount = ref(props.filters.length <= 1 ? props.filters.length : 1)

let resizeObserver: ResizeObserver | undefined
let animationFrameId: number | undefined

const visibleFilters = computed(() => props.filters.slice(0, visibleCount.value))
const hiddenFilters = computed(() => props.filters.slice(visibleCount.value))
const hiddenFilterIsActive = computed(() => hiddenFilters.value.some((filter) => filter.key === props.modelValue))
const filterSignature = computed(() =>
  props.filters.map((filter) => `${filter.key}\u0000${filter.label}\u0000${filter.count}\u0000${filter.logoUrl ?? ''}`).join('\u0001')
)

const parsePixels = (value: string) => {
  const parsed = Number.parseFloat(value)
  return Number.isFinite(parsed) ? parsed : 0
}

const recalculateLayout = () => {
  animationFrameId = undefined

  const row = filterRow.value
  const measurement = measureRow.value
  const filterCount = props.filters.length

  if (!row || !measurement) return
  if (filterCount <= 1) {
    visibleCount.value = filterCount
    menuOpen.value = false
    return
  }

  const measuredChips = Array.from(measurement.querySelectorAll<HTMLElement>('[data-measure-chip]'))
  if (measuredChips.length !== filterCount) {
    scheduleLayout()
    return
  }

  const rowStyles = window.getComputedStyle(row)
  const gap = parsePixels(rowStyles.columnGap) || DEFAULT_GAP
  const availableWidth = Math.max(
    0,
    row.clientWidth -
      parsePixels(rowStyles.paddingLeft) -
      parsePixels(rowStyles.paddingRight) -
      LAYOUT_SAFETY_MARGIN
  )
  const chipWidths = measuredChips.map((chip) => chip.getBoundingClientRect().width)
  const allChipsWidth = chipWidths.reduce((total, width) => total + width, 0) + gap * (filterCount - 1)

  if (allChipsWidth <= availableWidth) {
    visibleCount.value = filterCount
    menuOpen.value = false
    return
  }

  const availableForChips = Math.max(0, availableWidth - MORE_BUTTON_WIDTH - gap)
  let usedWidth = 0
  let nextVisibleCount = 0

  for (const chipWidth of chipWidths) {
    const requiredWidth = chipWidth + (nextVisibleCount > 0 ? gap : 0)
    if (nextVisibleCount > 0 && usedWidth + requiredWidth > availableForChips) break

    usedWidth += requiredWidth
    nextVisibleCount += 1
  }

  visibleCount.value = Math.min(Math.max(nextVisibleCount, 1), filterCount - 1)
}

const scheduleLayout = () => {
  if (animationFrameId !== undefined) window.cancelAnimationFrame(animationFrameId)
  animationFrameId = window.requestAnimationFrame(recalculateLayout)
}

const closeMenu = (restoreFocus = false) => {
  if (!menuOpen.value) return
  menuOpen.value = false
  if (restoreFocus) void nextTick(() => moreButton.value?.focus())
}

const selectFilter = (key: string) => {
  emit('update:modelValue', key)
  closeMenu()
}

const selectHiddenFilter = (key: string) => {
  emit('update:modelValue', key)
  closeMenu(true)
}

const menuButtons = () =>
  Array.from(menu.value?.querySelectorAll<HTMLButtonElement>('.service-filter-menu-item') ?? [])

const handleMenuKeydown = (event: KeyboardEvent) => {
  if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return

  const buttons = menuButtons()
  if (buttons.length === 0) return

  event.preventDefault()
  const currentIndex = buttons.indexOf(document.activeElement as HTMLButtonElement)
  let targetIndex = 0

  if (event.key === 'End') targetIndex = buttons.length - 1
  else if (event.key === 'ArrowDown') targetIndex = currentIndex < 0 ? 0 : (currentIndex + 1) % buttons.length
  else if (event.key === 'ArrowUp') targetIndex = currentIndex < 0 ? buttons.length - 1 : (currentIndex - 1 + buttons.length) % buttons.length

  buttons[targetIndex]?.focus()
}

const handlePointerDown = (event: PointerEvent) => {
  const target = event.target
  if (menuOpen.value && target instanceof Node && !filterRow.value?.contains(target)) closeMenu()
}

const handleKeydown = (event: KeyboardEvent) => {
  if (event.key === 'Escape' && menuOpen.value) {
    event.preventDefault()
    closeMenu(true)
  }
}

watch(filterSignature, scheduleLayout, { flush: 'post' })
watch(
  () => hiddenFilters.value.length,
  (length) => {
    if (length === 0) menuOpen.value = false
  }
)
watch(menuOpen, async (open) => {
  if (!open) return

  await nextTick()
  const buttons = menuButtons()
  const activeButton = buttons.find((button) => button.dataset.filterKey === props.modelValue)
  const buttonToFocus = activeButton ?? buttons[0]
  buttonToFocus?.focus()
})

onMounted(() => {
  resizeObserver = new ResizeObserver(scheduleLayout)
  if (filterRow.value) resizeObserver.observe(filterRow.value)
  document.addEventListener('pointerdown', handlePointerDown)
  window.addEventListener('keydown', handleKeydown)
  scheduleLayout()
})

onBeforeUnmount(() => {
  resizeObserver?.disconnect()
  document.removeEventListener('pointerdown', handlePointerDown)
  window.removeEventListener('keydown', handleKeydown)
  if (animationFrameId !== undefined) window.cancelAnimationFrame(animationFrameId)
})
</script>
