import type { ImportPreviewItem, OtpType } from '../api/types'

export const importStatusLabel = (status: ImportPreviewItem['status']) => {
  const labels: Record<ImportPreviewItem['status'], string> = {
    ready: '可导入',
    duplicate: '重复',
    invalid: '无效',
    unsupported: '不支持'
  }
  return labels[status]
}

export const otpTypeLabel = (type: OtpType) => {
  const labels: Record<OtpType, string> = {
    totp: 'TOTP',
    hotp: 'HOTP',
    steam: 'Steam'
  }
  return labels[type]
}

export const backupReasonLabel = (reason: string) => {
  const labels: Record<string, string> = {
    manual: '手动备份',
    'before-delete': '删除前备份',
    'before-enable-encryption': '启用加密前备份',
    'before-disable-encryption': '关闭加密前备份'
  }
  return labels[reason] ?? reason
}
