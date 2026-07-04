export type OtpType = 'totp' | 'hotp' | 'steam'
export type OtpAlgorithm = 'sha1' | 'sha256' | 'sha512' | 'md5'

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
}

export type Group = {
  id: number
  name: string
  color: string
  orderIndex: number
  showInChips: boolean
  createdAt: string
  updatedAt: string
}

export type GroupUpsert = {
  name: string
  color: string
  showInChips: boolean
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
