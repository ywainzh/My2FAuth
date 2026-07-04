import { defineStore } from 'pinia'

export const useBusStore = defineStore('bus', {
  state: () => ({
    message: '',
    tone: 'neutral' as 'neutral' | 'success' | 'error'
  }),
  actions: {
    notify(message: string, tone: 'neutral' | 'success' | 'error' = 'neutral') {
      this.message = message
      this.tone = tone
      window.setTimeout(() => {
        if (this.message === message) this.message = ''
      }, 3600)
    }
  }
})
