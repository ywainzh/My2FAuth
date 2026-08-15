import { invoke } from '@tauri-apps/api/core'
import type {
  AccountDetail,
  AccountDraft,
  AccountQrFormat,
  AccountQrResult,
  AccountSummary,
  AccountUpsert,
  OtpCode
} from './types'

export const listAccounts = (params: { search?: string; includeOtp?: boolean }) =>
  invoke<AccountSummary[]>('list_accounts', params)

export const getAccount = (id: number, includeSecret = false) =>
  invoke<AccountDetail>('get_account', { id, includeSecret })

export const previewAccountUri = (uri: string, otpTypeOverride?: string) =>
  invoke<AccountDraft>('preview_account_uri', { uri, otpTypeOverride })

export const createAccount = (data: AccountUpsert) =>
  invoke<AccountDetail>('create_account', { data })

export const updateAccount = (id: number, data: AccountUpsert) =>
  invoke<AccountDetail>('update_account', { id, data })

export const deleteAccounts = (ids: number[]) => invoke<void>('delete_accounts', { ids })

export const reorderAccounts = (orderedIds: number[]) => invoke<void>('reorder_accounts', { orderedIds })

export const generateCode = (accountId: number) =>
  invoke<OtpCode>('generate_code', { accountId })

export const revealSecret = (id: number) =>
  invoke<{ secret: string; uri: string }>('reveal_secret', { id })

export const getAccountQr = (id: number, format: AccountQrFormat) =>
  invoke<AccountQrResult>('get_account_qr', { id, format })
