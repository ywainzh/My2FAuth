import { open, save } from '@tauri-apps/plugin-dialog'

export const pickQrImageFiles = () =>
  open({
    multiple: true,
    filters: [
      {
        name: '二维码图片',
        extensions: ['png', 'jpg', 'jpeg', 'webp', 'bmp', 'gif', 'ico', 'tiff', 'tif']
      }
    ]
  })

export const pickAccountExportPath = (defaultPath: string) =>
  save({
    defaultPath,
    filters: [{ name: '2FAuth JSON 文件', extensions: ['json'] }]
  })
