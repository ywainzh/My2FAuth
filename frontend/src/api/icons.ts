import { invoke } from '@tauri-apps/api/core'
import type { IconItem, RemoteIconSyncResult } from './types'

export const listIcons = () => invoke<IconItem[]>('list_icons')

export const uploadIcon = (payload: {
  name: string
  mime: string
  base64Data: string
  aliases?: string[]
  color?: string
  background?: string
}) => invoke<IconItem>('upload_icon', payload)

export const updateIcon = (payload: {
  id: number
  name: string
  aliases: string[]
  color?: string
  background?: string
}) => invoke<IconItem>('update_icon', payload)

export const deleteIcon = (id: number) => invoke<void>('delete_icon', { id })

export const fetchFavicon = (payload: {
  domain: string
  name?: string
  aliases?: string[]
}) => invoke<IconItem>('fetch_favicon', payload)

export const syncRemoteIcons = (manifestUrl?: string) =>
  invoke<RemoteIconSyncResult>('sync_remote_icons', { manifestUrl })

export const getDefaultIconManifestUrl = () =>
  invoke<string>('get_default_icon_manifest_url')
