import { serviceInitials } from './format'
import amazonLogo from '../assets/providers/amazon.svg'
import awsLogo from '../assets/providers/amazonaws.svg'
import cloudflareLogo from '../assets/providers/cloudflare.svg'
import discordLogo from '../assets/providers/discord.svg'
import dropboxLogo from '../assets/providers/dropbox.svg'
import githubLogo from '../assets/providers/github.svg'
import googleLogo from '../assets/providers/google.svg'
import microsoftLogo from '../assets/providers/microsoft.svg'
import steamLogo from '../assets/providers/steam.svg'

export type ServiceProvider = {
  id: string
  name: string
  aliases: string[]
  logoText: string
  logoUrl?: string
  color: string
  background: string
}

export const CUSTOM_PROVIDER_ID = 'custom'

export const SERVICE_PROVIDERS: ServiceProvider[] = [
  {
    id: 'google',
    name: 'Google',
    aliases: ['google', 'gmail', '谷歌'],
    logoText: 'G',
    logoUrl: googleLogo,
    color: '#4285f4',
    background: '#eef5ff'
  },
  {
    id: 'github',
    name: 'GitHub',
    aliases: ['github', 'gh'],
    logoText: 'GH',
    logoUrl: githubLogo,
    color: '#181717',
    background: '#f1f5f9'
  },
  {
    id: 'microsoft',
    name: 'Microsoft',
    aliases: ['microsoft', 'ms', '微软', 'outlook', 'azure'],
    logoText: 'MS',
    logoUrl: microsoftLogo,
    color: '#5e5e5e',
    background: '#f2f5f8'
  },
  {
    id: 'aws',
    name: 'AWS',
    aliases: ['aws', 'amazon web services', 'aws console'],
    logoText: 'AWS',
    logoUrl: awsLogo,
    color: '#ff9900',
    background: '#fff7e8'
  },
  {
    id: 'steam',
    name: 'Steam',
    aliases: ['steam'],
    logoText: 'ST',
    logoUrl: steamLogo,
    color: '#0b172a',
    background: '#edf2f7'
  },
  {
    id: 'discord',
    name: 'Discord',
    aliases: ['discord'],
    logoText: 'DC',
    logoUrl: discordLogo,
    color: '#5865f2',
    background: '#eef0ff'
  },
  {
    id: 'dropbox',
    name: 'Dropbox',
    aliases: ['dropbox'],
    logoText: 'DB',
    logoUrl: dropboxLogo,
    color: '#0061ff',
    background: '#edf5ff'
  },
  {
    id: 'cloudflare',
    name: 'Cloudflare',
    aliases: ['cloudflare'],
    logoText: 'CF',
    logoUrl: cloudflareLogo,
    color: '#f38020',
    background: '#fff3e8'
  },
  {
    id: 'amazon',
    name: 'Amazon',
    aliases: ['amazon'],
    logoText: 'AZ',
    logoUrl: amazonLogo,
    color: '#ff9900',
    background: '#fff7e8'
  }
]

export const CUSTOM_PROVIDER: ServiceProvider = {
  id: CUSTOM_PROVIDER_ID,
  name: '自定义',
  aliases: [],
  logoText: '2F',
  color: '#059669',
  background: 'rgba(16, 185, 129, 0.1)'
}

export const findProvider = (service: string) => {
  const normalized = service.trim().toLowerCase()
  return SERVICE_PROVIDERS.find((provider) =>
    provider.aliases.some((alias) => alias.toLowerCase() === normalized)
  )
}

export const providerForService = (service: string): ServiceProvider => {
  const provider = findProvider(service)
  if (provider) return provider

  const initials = service.trim() ? serviceInitials(service) : CUSTOM_PROVIDER.logoText
  return {
    ...CUSTOM_PROVIDER,
    logoText: initials
  }
}
