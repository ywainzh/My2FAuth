import { computed, onMounted, onUnmounted, ref } from 'vue'

export function useOtpTicker(period = 30) {
  const now = ref(Math.floor(Date.now() / 1000))
  let timer = 0

  onMounted(() => {
    timer = window.setInterval(() => {
      now.value = Math.floor(Date.now() / 1000)
    }, 1000)
  })

  onUnmounted(() => {
    window.clearInterval(timer)
  })

  const expiresIn = computed(() => period - (now.value % period))
  const progress = computed(() => expiresIn.value / period)

  return { now, expiresIn, progress }
}
