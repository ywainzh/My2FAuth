import { open, save } from '@tauri-apps/plugin-dialog'

export const pickFile = () =>
  open({
    multiple: false,
    filters: [{ name: '导入文件', extensions: ['json', 'txt', 'png', 'jpg', 'jpeg'] }]
  })

export const pickQrImageFile = () =>
  open({
    multiple: false,
    filters: [{ name: '二维码图片', extensions: ['png', 'jpg', 'jpeg'] }]
  })

export const pickExportPath = (defaultPath: string) =>
  save({
    defaultPath,
    filters: [
      { name: '2FAuth JSON 文件', extensions: ['json'] },
      { name: 'otpauth 文本文件', extensions: ['txt'] }
    ]
  })
