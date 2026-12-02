import { serviceInitials } from './format'
import adspowerLogo from '../assets/providers/adspower.svg'
import anthropicLogo from '../assets/providers/anthropic.svg'
import chatgptLogo from '../assets/providers/chatgpt.svg'
import cloudflareLogo from '../assets/providers/cloudflare.svg'
import greasyforkLogo from '../assets/providers/greasyfork.svg'
import githubLogo from '../assets/providers/github.svg'
import googleLogo from '../assets/providers/google.svg'
import microsoftLogo from '../assets/providers/microsoft.svg'
import nvidiaLogo from '../assets/providers/nvidia.svg'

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
    id: 'chatgpt',
    name: 'ChatGPT',
    aliases: ['chatgpt', 'openai', 'open ai', 'gpt'],
    logoText: 'CG',
    logoUrl: chatgptLogo,
    color: '#1a1a1a',
    background: '#eef0f2'
  },
  {
    id: 'anthropic',
    name: 'Anthropic',
    aliases: ['anthropic', 'claude', 'claude code', 'claude ai'],
    logoText: 'AN',
    logoUrl: anthropicLogo,
    color: '#d97757',
    background: '#fdf1ec'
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
    id: 'adspower',
    name: 'AdsPower',
    aliases: ['adspower', 'ads power'],
    logoText: 'AD',
    logoUrl: adspowerLogo,
    color: '#3157ff',
    background: '#eef2ff'
  },
  {
    id: 'greasyfork',
    name: 'Greasy Fork',
    aliases: ['greasy fork', 'greasyfork'],
    logoText: 'GF',
    logoUrl: greasyforkLogo,
    color: '#111827',
    background: '#f1f5f9'
  },
  {
    id: 'nvidia',
    name: 'NVIDIA',
    aliases: ['nvidia', '英伟达'],
    logoText: 'NV',
    logoUrl: nvidiaLogo,
    color: '#76b900',
    background: '#f1f8e6'
  }
]

export const CUSTOM_PROVIDER: ServiceProvider = {
  id: CUSTOM_PROVIDER_ID,
  name: '自定义',
  aliases: [],
  logoText: '2F',
  color: '#4f46e5',
  background: '#eef2ff'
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
