import { invoke } from '@tauri-apps/api/core'
import type { AppStatus, SessionState } from './types'

export const getAppStatus = () => invoke<AppStatus>('get_app_status')

export const setupProfile = (password: string, displayName: string) =>
  invoke<SessionState>('setup_profile', { password, displayName })

export const unlock = (password: string) => invoke<SessionState>('unlock', { password })

export const lock = () => invoke<void>('lock')

export const changePassword = (oldPassword: string, newPassword: string) =>
  invoke<void>('change_password', { oldPassword, newPassword })
