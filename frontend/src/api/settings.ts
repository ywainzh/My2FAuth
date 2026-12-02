import { invoke } from '@tauri-apps/api/core'
import type { AppSettings, BackupRow, BackupStatus } from './types'

export const getSettings = () => invoke<AppSettings>('get_settings')

export const updateSettings = (settingsData: AppSettings) =>
  invoke<AppSettings>('update_settings', { settingsData })

export const enableEncryption = (password: string) =>
  invoke<{ enabled: boolean }>('enable_encryption', { password })

export const disableEncryption = (password: string) =>
  invoke<{ enabled: boolean }>('disable_encryption', { password })

export const createBackup = (reason?: string) =>
  invoke<BackupRow>('create_backup', { reason })

export const listBackups = () => invoke<BackupRow[]>('list_backups')

export const getBackupStatus = () => invoke<BackupStatus>('get_backup_status')

export const openBackupDir = (path?: string) =>
  invoke<void>('open_backup_dir', { path })
