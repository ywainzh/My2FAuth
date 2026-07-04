import { open, save } from '@tauri-apps/plugin-dialog'

export const pickFile = () =>
  open({
    multiple: false,
    filters: [{ name: 'Import files', extensions: ['json', 'txt', 'png', 'jpg', 'jpeg'] }]
  })

export const pickExportPath = (defaultPath: string) =>
  save({
    defaultPath,
    filters: [
      { name: '2FAuth JSON', extensions: ['json'] },
      { name: 'otpauth text', extensions: ['txt'] }
    ]
  })
