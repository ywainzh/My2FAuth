import { defineStore } from 'pinia'
import { getAppStatus, lock, setupProfile, unlock } from '../api/auth'
import type { AppStatus, SessionState } from '../api/types'

type SessionStoreState = {
  status?: AppStatus
  session?: SessionState
  loading: boolean
  error?: string
}

export const useSessionStore = defineStore('session', {
  state: (): SessionStoreState => ({
    loading: false
  }),
  getters: {
    initialized: (state) => state.status?.initialized ?? state.session?.initialized ?? false,
    locked: (state) => state.status?.locked ?? state.session?.locked ?? true,
    encryptionEnabled: (state) => state.status?.encryptionEnabled ?? state.session?.encryptionEnabled ?? false
  },
  actions: {
    async refreshStatus() {
      this.loading = true
      this.error = undefined
      try {
        this.status = await getAppStatus()
      } catch (error) {
        this.error = String(error)
      } finally {
        this.loading = false
      }
    },
    async setup(password: string, displayName: string) {
      this.loading = true
      this.error = undefined
      try {
        this.session = await setupProfile(password, displayName)
        await this.refreshStatus()
      } catch (error) {
        this.error = String(error)
        throw error
      } finally {
        this.loading = false
      }
    },
    async unlockWithPassword(password: string) {
      this.loading = true
      this.error = undefined
      try {
        this.session = await unlock(password)
        await this.refreshStatus()
      } catch (error) {
        this.error = String(error)
        throw error
      } finally {
        this.loading = false
      }
    },
    async lockNow() {
      await lock()
      await this.refreshStatus()
    }
  }
})
