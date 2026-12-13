import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import * as iconsApi from '../api/icons'
import type { IconItem, RemoteIconSyncResult } from '../api/types'
import { providerForService, type ServiceProvider } from '../utils/providers'
import { serviceInitials } from '../utils/format'

const normalizeKey = (value: string) =>
  value
    .trim()
    .toLowerCase()
    .replace(/^https?:\/\//, '')
    .replace(/^www\./, '')
    .replace(/[^a-z0-9\u4e00-\u9fa5.]+/g, ' ')
    .trim()

const iconToProvider = (icon: IconItem): ServiceProvider => ({
  id: `db:${icon.id}`,
  name: icon.name,
  aliases: icon.aliases,
  logoText: serviceInitials(icon.name),
  logoUrl: icon.dataUrl,
  color: icon.color || '#2563eb',
  background: icon.background || '#f1f5f9'
})

export const useIconStore = defineStore('icons', () => {
  const icons = ref<IconItem[]>([])
  const loading = ref(false)
  const syncing = ref(false)
  const lastSync = ref<RemoteIconSyncResult | null>(null)
  const defaultManifestUrl = ref('')
  const loaded = ref(false)

  const iconsById = computed(() => {
    const map = new Map<number, IconItem>()
    for (const item of icons.value) {
      map.set(item.id, item)
    }
    return map
  })

  const refresh = async () => {
    loading.value = true
    try {
      icons.value = await iconsApi.listIcons()
      loaded.value = true
    } finally {
      loading.value = false
    }
  }

  const ensureLoaded = async () => {
    if (!loaded.value && !loading.value) {
      await refresh()
    }
  }

  const loadDefaultManifestUrl = async () => {
    if (!defaultManifestUrl.value) {
      defaultManifestUrl.value = await iconsApi.getDefaultIconManifestUrl()
    }
    return defaultManifestUrl.value
  }

  const upsertLocal = (item: IconItem) => {
    const index = icons.value.findIndex((existing) => existing.id === item.id)
    if (index >= 0) {
      icons.value.splice(index, 1, item)
    } else {
      icons.value.unshift(item)
    }
  }

  const upload = async (payload: {
    name: string
    mime: string
    base64Data: string
    aliases?: string[]
    color?: string
    background?: string
  }) => {
    const item = await iconsApi.uploadIcon(payload)
    upsertLocal(item)
    return item
  }

  const update = async (payload: {
    id: number
    name: string
    aliases: string[]
    color?: string
    background?: string
  }) => {
    const item = await iconsApi.updateIcon(payload)
    upsertLocal(item)
    return item
  }

  const remove = async (id: number) => {
    await iconsApi.deleteIcon(id)
    icons.value = icons.value.filter((item) => item.id !== id)
  }

  const fetchByDomain = async (payload: {
    domain: string
    name?: string
    aliases?: string[]
  }) => {
    const item = await iconsApi.fetchFavicon(payload)
    upsertLocal(item)
    return item
  }

  const syncRemote = async (manifestUrl?: string) => {
    syncing.value = true
    try {
      const result = await iconsApi.syncRemoteIcons(manifestUrl)
      lastSync.value = result
      await refresh()
      return result
    } finally {
      syncing.value = false
    }
  }

  const findDynamicIconByService = (service: string): IconItem | undefined => {
    const normalized = normalizeKey(service)
    if (!normalized) return undefined

    for (const icon of icons.value) {
      const candidates = [icon.name, ...icon.aliases]
      for (const candidate of candidates) {
        const key = normalizeKey(candidate)
        if (!key) continue
        if (key === normalized) {
          return icon
        }
      }
    }

    for (const icon of icons.value) {
      const candidates = [icon.name, ...icon.aliases]
      for (const candidate of candidates) {
        const key = normalizeKey(candidate)
        if (key.length < 3) continue
        if (normalized.includes(key) || key.includes(normalized)) {
          return icon
        }
      }
    }

    return undefined
  }

  /**
   * Resolves the avatar provider for an account in priority order:
   * 1. Explicit `iconId` bound to the account (SQLite `icons` table)
   * 2. Dynamic SQLite icon matched by service name / aliases
   * 3. Built-in static provider library (`providers.ts`)
   * 4. Initials fallback badge
   */
  const resolveProvider = (service: string, iconId?: number): ServiceProvider => {
    if (iconId) {
      const bound = iconsById.value.get(iconId)
      if (bound) {
        return iconToProvider(bound)
      }
    }
    const dynamicMatch = findDynamicIconByService(service)
    if (dynamicMatch) {
      return iconToProvider(dynamicMatch)
    }
    return providerForService(service)
  }

  return {
    icons,
    iconsById,
    loading,
    syncing,
    lastSync,
    defaultManifestUrl,
    loaded,
    refresh,
    ensureLoaded,
    loadDefaultManifestUrl,
    upload,
    update,
    remove,
    fetchByDomain,
    syncRemote,
    resolveProvider
  }
})
