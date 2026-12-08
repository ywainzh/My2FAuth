import { invoke } from '@tauri-apps/api/core'
import type { ImportPreview, ImportPreviewItem, ImportResult } from './types'

export const parseImport = (input: { path?: string; payload?: string }, password?: string) =>
  invoke<ImportPreview>('parse_import', { input, password })

export const parseImportImages = (paths: string[]) =>
  invoke<ImportPreview>('parse_import_images', { paths })

export const parseImportImageBytes = (bytes: number[]) =>
  invoke<ImportPreview>('parse_import_image_bytes', { bytes })

export const commitImport = (items: ImportPreviewItem[], duplicateStrategy: 'skip' | 'replace' | 'keep_both') =>
  invoke<ImportResult>('commit_import', { request: { items, duplicateStrategy } })

export const exportAccounts = (request: {
  ids: number[]
  format: 'two_f_auth_json' | 'otp_auth'
  destination: string
  includeIcons: boolean
}) => invoke<{ path: string; count: number }>('export_accounts', { request })
