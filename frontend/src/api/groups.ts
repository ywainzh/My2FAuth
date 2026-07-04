import { invoke } from '@tauri-apps/api/core'
import type { Group, GroupUpsert } from './types'

export const listGroups = () => invoke<Group[]>('list_groups')

export const createGroup = (data: GroupUpsert) => invoke<Group>('create_group', { data })

export const updateGroup = (id: number, data: GroupUpsert) => invoke<Group>('update_group', { id, data })

export const deleteGroup = (id: number) => invoke<void>('delete_group', { id })

export const reorderGroups = (orderedIds: number[]) => invoke<void>('reorder_groups', { orderedIds })
