import { invoke } from '@tauri-apps/api/core'
import type { ImportDetection, ImportPreview, ImportPreviewItem, ImportResult } from './types'

export const decodeQrImage = (path: string) =>
  invoke<{ text: string; detectedFormat: string }>('decode_qr_image', { path })

export const detectImport = (input: { path?: string; payload?: string }) =>
  invoke<ImportDetection>('detect_import', { input })

export const parseImport = (input: { path?: string; payload?: string }, password?: string) =>
  invoke<ImportPreview>('parse_import', { input, password })

export const commitImport = (items: ImportPreviewItem[], duplicateStrategy: 'skip' | 'replace' | 'keep_both') =>
  invoke<ImportResult>('commit_import', { request: { items, duplicateStrategy } })

export const exportAccounts = (request: {
  ids: number[]
  format: 'two_f_auth_json' | 'otp_auth'
  destination: string
  includeIcons: boolean
}) => invoke<{ path: string; count: number }>('export_accounts', { request })
