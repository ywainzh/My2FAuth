export const isNonEmpty = (value: string) => value.trim().length > 0

export const isBase32ish = (value: string) => /^[A-Z2-7=\s-]+$/i.test(value)
