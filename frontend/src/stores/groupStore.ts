import { defineStore } from 'pinia'
import { createGroup, deleteGroup, listGroups, updateGroup } from '../api/groups'
import type { Group, GroupUpsert } from '../api/types'

export const useGroupStore = defineStore('groups', {
  state: () => ({
    groups: [] as Group[],
    loading: false,
    error: undefined as string | undefined
  }),
  actions: {
    async load() {
      this.loading = true
      this.error = undefined
      try {
        this.groups = await listGroups()
      } catch (error) {
        this.error = String(error)
      } finally {
        this.loading = false
      }
    },
    async save(data: GroupUpsert, id?: number) {
      if (id) await updateGroup(id, data)
      else await createGroup(data)
      await this.load()
    },
    async remove(id: number) {
      await deleteGroup(id)
      await this.load()
    }
  }
})
