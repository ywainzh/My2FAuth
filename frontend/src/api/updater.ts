import { getVersion } from '@tauri-apps/api/app'
import { check, type DownloadEvent, type Update } from '@tauri-apps/plugin-updater'
import { relaunch } from '@tauri-apps/plugin-process'

export type UpdateInfo = {
  available: boolean
  currentVersion: string
  version?: string
  date?: string
  body?: string
}

export type UpdateProgress = {
  downloaded: number
  contentLength?: number
  percent?: number
}

export const getCurrentVersion = () => getVersion()

export const checkForUpdate = async () => {
  const currentVersion = await getCurrentVersion()
  const update = await check({ timeout: 15000 })

  if (!update) {
    return { update: null, info: { available: false, currentVersion } }
  }

  return {
    update,
    info: {
      available: true,
      currentVersion: update.currentVersion,
      version: update.version,
      date: update.date,
      body: update.body
    } satisfies UpdateInfo
  }
}

export const downloadAndInstallUpdate = async (
  update: Update,
  onProgress: (progress: UpdateProgress) => void
) => {
  let downloaded = 0
  let contentLength: number | undefined

  await update.downloadAndInstall((event: DownloadEvent) => {
    if (event.event === 'Started') {
      downloaded = 0
      contentLength = event.data.contentLength
    }

    if (event.event === 'Progress') {
      downloaded += event.data.chunkLength
    }

    if (event.event === 'Finished' && contentLength) {
      downloaded = contentLength
    }

    onProgress({
      downloaded,
      contentLength,
      percent: contentLength ? Math.min(100, Math.round((downloaded / contentLength) * 100)) : undefined
    })
  })

  await relaunch()
}
