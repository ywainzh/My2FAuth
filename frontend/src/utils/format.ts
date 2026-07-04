export const maskCode = (code: string) => '•'.repeat(code.length)

export const formatCode = (code: string) => code.replace(/(.{3})/g, '$1 ').trim()

export const displayService = (service: string, fallback = '未命名服务') => service.trim() || fallback

export const serviceInitials = (service: string) =>
  service
    .replace(/[^a-z0-9]/gi, '')
    .slice(0, 2)
    .toUpperCase() || '2F'
