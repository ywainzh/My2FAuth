import { defineStore } from 'pinia'
import {
  createAccount,
  deleteAccounts,
  generateCode,
  listAccounts,
  previewAccountUri,
  revealSecret,
  updateAccount
} from '../api/accounts'
import type { AccountDraft, AccountSummary, AccountUpsert, OtpCode } from '../api/types'

type AccountStoreState = {
  accounts: AccountSummary[]
  activeGroupId?: number
  search: string
  loading: boolean
  error?: string
}

export const useAccountStore = defineStore('accounts', {
  state: (): AccountStoreState => ({
    accounts: [],
    search: '',
    loading: false
  }),
  actions: {
    async load(includeOtp = true) {
      this.loading = true
      this.error = undefined
      try {
        this.accounts = await listAccounts({
          groupId: this.activeGroupId,
          search: this.search || undefined,
          includeOtp
        })
      } catch (error) {
        this.error = String(error)
      } finally {
        this.loading = false
      }
    },
    async save(data: AccountUpsert, id?: number) {
      if (id) {
        await updateAccount(id, data)
      } else {
        await createAccount(data)
      }
      await this.load()
    },
    async remove(id: number) {
      await deleteAccounts([id])
      await this.load()
    },
    async codeFor(id: number): Promise<OtpCode> {
      const code = await generateCode(id)
      const account = this.accounts.find((item) => item.id === id)
      if (account) account.otp = code
      return code
    },
    async previewUri(uri: string): Promise<AccountDraft> {
      return previewAccountUri(uri)
    },
    async reveal(id: number) {
      return revealSecret(id)
    }
  }
})
