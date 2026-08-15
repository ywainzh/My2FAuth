import { open, save } from '@tauri-apps/plugin-dialog'

export const pickQrImageFile = () =>
  open({
    multiple: false,
    filters: [{ name: '二维码图片', extensions: ['png', 'jpg', 'jpeg'] }]
  })

export const pickAccountExportPath = (defaultPath: string) =>
  save({
    defaultPath,
    filters: [{ name: '2FAuth JSON 文件', extensions: ['json'] }]
  })
