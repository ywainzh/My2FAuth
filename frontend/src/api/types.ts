export type OtpType = 'totp' | 'hotp' | 'steam'
export type OtpAlgorithm = 'sha1' | 'sha256' | 'sha512' | 'md5'
export type AccountQrFormat = 'google_migration' | 'otp_auth'

export type AccountQrResult = {
  dataUrl: string
  format: AccountQrFormat
}

export type AccountUpsert = {
  service: string
  accountName: string
  otpType: OtpType
  secret: string
  algorithm: OtpAlgorithm
  digits: number
  period?: number
  counter?: number
  groupIds: number[]
  iconId?: number
}

export type OtpCode = {
  accountId?: number
  otpType: OtpType
  code: string
  generatedAt: number
  expiresIn?: number
  nextCode?: string
  counter?: number
}

export type AccountSummary = {
  id: number
  service: string
  accountName: string
  otpType: OtpType
  algorithm: OtpAlgorithm
  digits: number
  period?: number
  groupIds: number[]
  iconId?: number
  orderIndex: number
  otp?: OtpCode
}

export type AccountDetail = AccountSummary & {
  counter?: number
  secret?: string
  uri?: string
  createdAt: string
  updatedAt: string
}

export type AccountDraft = {
  service: string
  accountName: string
  otpType: OtpType
  secret: string
  algorithm: OtpAlgorithm
  digits: number
  period?: number
  counter?: number
  uri?: string
  iconMime?: string
  iconData?: string
  iconId?: number
}

export type AppStatus = {
  initialized: boolean
  locked: boolean
  encryptionEnabled: boolean
  accountCount: number
}

export type SessionState = {
  initialized: boolean
  locked: boolean
  encryptionEnabled: boolean
  displayName: string
}

export type AppSettings = {
  showOtpAsDots: boolean
  showNextOtp: boolean
  clearSearchOnCopy: boolean
  minimizeToTray: boolean
  backupBeforeChanges: boolean
  backupRetention: number
  theme: string
}

export type ImportDetection = {
  format: string
  label: string
  confidence: number
  needsPassword: boolean
}

export type ImportPreviewItem = {
  index: number
  account?: AccountDraft
  status: 'ready' | 'duplicate' | 'invalid' | 'unsupported'
  message?: string
}

export type ImportPreview = {
  format: string
  label: string
  items: ImportPreviewItem[]
}

export type ImportResult = {
  inserted: number
  skipped: number
  replaced: number
}

export type BackupRow = {
  id: number
  path: string
  sha256: string
  reason: string
  createdAt: string
}

export type BackupStatusReason = 'never' | 'missing' | 'outdated'

export type BackupStatus = {
  hasUpToDateBackup: boolean
  reason?: BackupStatusReason | null
  latestBackup?: BackupRow | null
  accountCount: number
}

export type IconItem = {
  id: number
  name: string
  mime: string
  source: 'custom' | 'favicon' | 'remote' | 'import' | string
  aliases: string[]
  color?: string | null
  background?: string | null
  remoteId?: string | null
  dataUrl: string
  createdAt: string
  updatedAt?: string | null
}

export type RemoteIconSyncResult = {
  total: number
  added: number
  updated: number
  skipped: number
  failed: number
  syncedAt: string
  manifestUrl: string
}
