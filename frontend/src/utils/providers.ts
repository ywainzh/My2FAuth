import { serviceInitials } from './format'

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

const rawProviderLogos = import.meta.glob('../assets/providers/*.{svg,png}', {
  eager: true,
  import: 'default'
}) as Record<string, string>

const providerLogos: Record<string, string> = Object.fromEntries(
  Object.entries(rawProviderLogos).map(([filePath, url]) => {
    const fileName = filePath.split('/').pop() ?? ''
    const id = fileName.replace(/\.(svg|png)$/i, '').toLowerCase()
    return [id, url]
  })
)

const logo = (id: string) => providerLogos[id]

export const SERVICE_PROVIDERS: ServiceProvider[] = [
  // 核心常用
  {
    id: 'google',
    name: 'Google',
    aliases: ['google', 'gmail', '谷歌', 'google.com', 'accounts.google.com', 'gmail.com', 'googlemail.com'],
    logoText: 'G',
    logoUrl: logo('google'),
    color: '#4285f4',
    background: '#eef5ff'
  },
  {
    id: 'github',
    name: 'GitHub',
    aliases: ['github', 'gh', 'github.com'],
    logoText: 'GH',
    logoUrl: logo('github'),
    color: '#181717',
    background: '#f1f5f9'
  },
  {
    id: 'microsoft',
    name: 'Microsoft',
    aliases: [
      'microsoft',
      'ms',
      '微软',
      'outlook',
      'azure',
      'office',
      'office365',
      'microsoft.com',
      'live.com',
      'outlook.com',
      'microsoftonline.com'
    ],
    logoText: 'MS',
    logoUrl: logo('microsoft'),
    color: '#5e5e5e',
    background: '#f2f5f8'
  },
  {
    id: 'chatgpt',
    name: 'ChatGPT',
    aliases: ['chatgpt', 'openai', 'open ai', 'gpt', 'openai.com', 'chatgpt.com'],
    logoText: 'CG',
    logoUrl: logo('chatgpt'),
    color: '#1a1a1a',
    background: '#eef0f2'
  },
  {
    id: 'anthropic',
    name: 'Anthropic',
    aliases: ['anthropic', 'claude', 'claude code', 'claude ai', 'anthropic.com', 'claude.ai'],
    logoText: 'AN',
    logoUrl: logo('anthropic'),
    color: '#d97757',
    background: '#fdf1ec'
  },
  {
    id: 'cloudflare',
    name: 'Cloudflare',
    aliases: ['cloudflare', 'cloudflare.com', 'dash.cloudflare.com'],
    logoText: 'CF',
    logoUrl: logo('cloudflare'),
    color: '#f38020',
    background: '#fff3e8'
  },
  {
    id: 'adspower',
    name: 'AdsPower',
    aliases: ['adspower', 'ads power', 'adspower.com', 'adspower.net'],
    logoText: 'AD',
    logoUrl: logo('adspower'),
    color: '#3157ff',
    background: '#eef2ff'
  },
  {
    id: 'greasyfork',
    name: 'Greasy Fork',
    aliases: ['greasy fork', 'greasyfork', 'greasyfork.org'],
    logoText: 'GF',
    logoUrl: logo('greasyfork'),
    color: '#111827',
    background: '#f1f5f9'
  },
  {
    id: 'nvidia',
    name: 'NVIDIA',
    aliases: ['nvidia', '英伟达', 'nvidia.com'],
    logoText: 'NV',
    logoUrl: logo('nvidia'),
    color: '#76b900',
    background: '#f1f8e6'
  },
  {
    id: 'dnshe',
    name: 'DNSHE',
    aliases: ['dnshe', 'dnshe.com'],
    logoText: 'DN',
    logoUrl: logo('dnshe'),
    color: '#0ea5e9',
    background: '#eef7ff'
  },
  {
    id: 'umgc',
    name: 'UMGC',
    aliases: ['umgc', 'university of maryland global campus', 'umgc.edu'],
    logoText: 'UM',
    logoUrl: logo('umgc'),
    color: '#0b2d6b',
    background: '#eef2fa'
  },

  // 国内云厂商 / 平台 / 常用服务
  {
    id: 'aliyun',
    name: '阿里云',
    aliases: ['阿里云', 'aliyun', 'alibaba cloud', 'alibabacloud', 'alibaba', 'aliyun.com', 'alibabacloud.com'],
    logoText: '阿里',
    logoUrl: logo('aliyun'),
    color: '#ff6a00',
    background: '#fff3e8'
  },
  {
    id: 'huawei',
    name: '华为',
    aliases: ['huawei', 'huawei cloud', 'huaweicloud', '华为', '华为云', 'huawei.com', 'huaweicloud.com'],
    logoText: '华为',
    logoUrl: logo('huawei'),
    color: '#cf0a2c',
    background: '#fff1f2'
  },
  {
    id: 'tencentcloud',
    name: '腾讯云',
    aliases: [
      '腾讯云',
      'tencent cloud',
      'tencentcloud',
      'qcloud',
      'tencent',
      '腾讯',
      'cloud.tencent.com',
      'tencent.com'
    ],
    logoText: '腾讯',
    logoUrl: logo('tencentcloud'),
    color: '#0052d9',
    background: '#edf4ff'
  },
  {
    id: 'baidu',
    name: '百度',
    aliases: ['百度', '百度智能云', '百度云', 'baidu', 'baidu cloud', 'baidu.com', 'bce.baidu.com'],
    logoText: '百度',
    logoUrl: logo('baidu'),
    color: '#2932e1',
    background: '#eef0ff'
  },
  {
    id: 'volcengine',
    name: '火山引擎',
    aliases: ['火山引擎', 'volcengine', 'volcano engine', 'volcengine.com'],
    logoText: '火山',
    logoUrl: logo('volcengine'),
    color: '#1664ff',
    background: '#edf4ff'
  },
  {
    id: 'bytedance',
    name: '字节跳动',
    aliases: ['字节跳动', '字节', 'bytedance', 'bytedance.com'],
    logoText: '字节',
    logoUrl: logo('bytedance'),
    color: '#3c8cff',
    background: '#edf5ff'
  },
  {
    id: 'gitee',
    name: 'Gitee',
    aliases: ['gitee', '码云', 'gitee.com'],
    logoText: 'GE',
    logoUrl: logo('gitee'),
    color: '#c71d23',
    background: '#fef2f2'
  },
  {
    id: 'feishu',
    name: '飞书',
    aliases: ['飞书', 'feishu', 'lark', 'larksuite', 'feishu.cn', 'larksuite.com'],
    logoText: '飞书',
    logoUrl: logo('feishu'),
    color: '#00b39c',
    background: '#ebfbf8'
  },
  {
    id: 'dingtalk',
    name: '钉钉',
    aliases: ['钉钉', 'dingtalk', 'dingding', 'dingtalk.com'],
    logoText: '钉钉',
    logoUrl: logo('dingtalk'),
    color: '#0089ff',
    background: '#edf6ff'
  },
  {
    id: 'netease',
    name: '网易',
    aliases: ['网易', '网易邮箱', 'netease', '163', '126', '163.com', '126.com', 'netease.com'],
    logoText: '网易',
    logoUrl: logo('netease'),
    color: '#d43c33',
    background: '#fef2f2'
  },
  {
    id: 'bilibili',
    name: '哔哩哔哩',
    aliases: ['哔哩哔哩', 'b站', 'bilibili', 'bilibili.com'],
    logoText: 'B站',
    logoUrl: logo('bilibili'),
    color: '#00a1d6',
    background: '#edf9ff'
  },

  // 海外云厂商 / 托管 / 域名
  {
    id: 'aws',
    name: 'AWS',
    aliases: ['aws', 'amazon web services', 'aws.amazon.com', 'signin.aws.amazon.com'],
    logoText: 'AW',
    logoUrl: logo('aws'),
    color: '#ff9900',
    background: '#fff7eb'
  },
  {
    id: 'digitalocean',
    name: 'DigitalOcean',
    aliases: ['digitalocean', 'digital ocean', 'digitalocean.com'],
    logoText: 'DO',
    logoUrl: logo('digitalocean'),
    color: '#0080ff',
    background: '#edf6ff'
  },
  {
    id: 'vercel',
    name: 'Vercel',
    aliases: ['vercel', 'vercel.com'],
    logoText: 'VC',
    logoUrl: logo('vercel'),
    color: '#111827',
    background: '#f1f5f9'
  },
  {
    id: 'netlify',
    name: 'Netlify',
    aliases: ['netlify', 'netlify.com'],
    logoText: 'NL',
    logoUrl: logo('netlify'),
    color: '#00c7b7',
    background: '#ebfbf9'
  },
  {
    id: 'supabase',
    name: 'Supabase',
    aliases: ['supabase', 'supabase.com', 'supabase.io'],
    logoText: 'SB',
    logoUrl: logo('supabase'),
    color: '#3ecf8e',
    background: '#ecfdf5'
  },
  {
    id: 'heroku',
    name: 'Heroku',
    aliases: ['heroku', 'heroku.com'],
    logoText: 'HK',
    logoUrl: logo('heroku'),
    color: '#430098',
    background: '#f3eeff'
  },
  {
    id: 'vultr',
    name: 'Vultr',
    aliases: ['vultr', 'vultr.com'],
    logoText: 'VT',
    logoUrl: logo('vultr'),
    color: '#007bfc',
    background: '#edf5ff'
  },
  {
    id: 'oracle',
    name: 'Oracle Cloud',
    aliases: ['oracle', 'oracle cloud', 'oci', '甲骨文', 'oracle.com', 'cloud.oracle.com'],
    logoText: 'OR',
    logoUrl: logo('oracle'),
    color: '#f80000',
    background: '#fef2f2'
  },
  {
    id: 'namecheap',
    name: 'Namecheap',
    aliases: ['namecheap', 'namecheap.com'],
    logoText: 'NC',
    logoUrl: logo('namecheap'),
    color: '#de3723',
    background: '#fef2f2'
  },
  {
    id: 'godaddy',
    name: 'GoDaddy',
    aliases: ['godaddy', 'go daddy', 'godaddy.com'],
    logoText: 'GD',
    logoUrl: logo('godaddy'),
    color: '#00a4a6',
    background: '#ecfafb'
  },

  // 开发 / 代码 / 效率工具
  {
    id: 'gitlab',
    name: 'GitLab',
    aliases: ['gitlab', 'gitlab.com'],
    logoText: 'GL',
    logoUrl: logo('gitlab'),
    color: '#fc6d26',
    background: '#fff3ec'
  },
  {
    id: 'bitbucket',
    name: 'Bitbucket',
    aliases: ['bitbucket', 'bitbucket.org'],
    logoText: 'BB',
    logoUrl: logo('bitbucket'),
    color: '#0052cc',
    background: '#edf4ff'
  },
  {
    id: 'docker',
    name: 'Docker',
    aliases: ['docker', 'docker hub', 'dockerhub', 'docker.com', 'hub.docker.com'],
    logoText: 'DK',
    logoUrl: logo('docker'),
    color: '#2496ed',
    background: '#eef7ff'
  },
  {
    id: 'npm',
    name: 'npm',
    aliases: ['npm', 'npmjs', 'npmjs.com'],
    logoText: 'NP',
    logoUrl: logo('npm'),
    color: '#cb3837',
    background: '#fef2f2'
  },
  {
    id: 'pypi',
    name: 'PyPI',
    aliases: ['pypi', 'pypi.org'],
    logoText: 'PY',
    logoUrl: logo('pypi'),
    color: '#3775a9',
    background: '#eef5fb'
  },
  {
    id: 'jetbrains',
    name: 'JetBrains',
    aliases: ['jetbrains', 'jetbrains.com', 'account.jetbrains.com'],
    logoText: 'JB',
    logoUrl: logo('jetbrains'),
    color: '#111827',
    background: '#f1f5f9'
  },
  {
    id: 'notion',
    name: 'Notion',
    aliases: ['notion', 'notion.so', 'notion.site'],
    logoText: 'NT',
    logoUrl: logo('notion'),
    color: '#111827',
    background: '#f1f5f9'
  },
  {
    id: 'linear',
    name: 'Linear',
    aliases: ['linear', 'linear.app'],
    logoText: 'LN',
    logoUrl: logo('linear'),
    color: '#5e6ad2',
    background: '#eef0ff'
  },
  {
    id: 'figma',
    name: 'Figma',
    aliases: ['figma', 'figma.com'],
    logoText: 'FG',
    logoUrl: logo('figma'),
    color: '#f24e1e',
    background: '#fff2ed'
  },
  {
    id: 'atlassian',
    name: 'Atlassian',
    aliases: ['atlassian', 'jira', 'confluence', 'atlassian.com', 'id.atlassian.com'],
    logoText: 'AT',
    logoUrl: logo('atlassian'),
    color: '#0052cc',
    background: '#edf4ff'
  },

  // AI 平台
  {
    id: 'huggingface',
    name: 'Hugging Face',
    aliases: ['huggingface', 'hugging face', 'hf', 'huggingface.co'],
    logoText: 'HF',
    logoUrl: logo('huggingface'),
    color: '#ff9d00',
    background: '#fff7e8'
  },
  {
    id: 'perplexity',
    name: 'Perplexity',
    aliases: ['perplexity', 'perplexity ai', 'perplexity.ai'],
    logoText: 'PX',
    logoUrl: logo('perplexity'),
    color: '#1fb8cd',
    background: '#ecfafc'
  },
  {
    id: 'cursor',
    name: 'Cursor',
    aliases: ['cursor', 'cursor.com', 'cursor.sh'],
    logoText: 'CR',
    logoUrl: logo('cursor'),
    color: '#111827',
    background: '#f1f5f9'
  },
  {
    id: 'deepseek',
    name: 'DeepSeek',
    aliases: ['deepseek', 'deep seek', '深度求索', 'deepseek.com'],
    logoText: 'DS',
    logoUrl: logo('deepseek'),
    color: '#4d6bfe',
    background: '#eef2ff'
  },

  // 社交 / 通信 / 邮箱 / 苹果生态
  {
    id: 'apple',
    name: 'Apple',
    aliases: ['apple', 'icloud', 'apple id', '苹果', 'apple.com', 'icloud.com'],
    logoText: 'AP',
    logoUrl: logo('apple'),
    color: '#111827',
    background: '#f1f5f9'
  },
  {
    id: 'x',
    name: 'X',
    aliases: ['x', 'twitter', '推特', 'x.com', 'twitter.com'],
    logoText: 'X',
    logoUrl: logo('x'),
    color: '#111827',
    background: '#f1f5f9'
  },
  {
    id: 'discord',
    name: 'Discord',
    aliases: ['discord', 'discord.com', 'discordapp.com'],
    logoText: 'DC',
    logoUrl: logo('discord'),
    color: '#5865f2',
    background: '#eef0ff'
  },
  {
    id: 'telegram',
    name: 'Telegram',
    aliases: ['telegram', 'tg', '电报', 'telegram.org', 't.me'],
    logoText: 'TG',
    logoUrl: logo('telegram'),
    color: '#26a5e4',
    background: '#edf8ff'
  },
  {
    id: 'reddit',
    name: 'Reddit',
    aliases: ['reddit', 'reddit.com'],
    logoText: 'RD',
    logoUrl: logo('reddit'),
    color: '#ff4500',
    background: '#fff1eb'
  },
  {
    id: 'linkedin',
    name: 'LinkedIn',
    aliases: ['linkedin', '领英', 'linkedin.com'],
    logoText: 'IN',
    logoUrl: logo('linkedin'),
    color: '#0a66c2',
    background: '#edf5fd'
  },
  {
    id: 'slack',
    name: 'Slack',
    aliases: ['slack', 'slack.com'],
    logoText: 'SL',
    logoUrl: logo('slack'),
    color: '#4a154b',
    background: '#f7eef8'
  },
  {
    id: 'meta',
    name: 'Meta',
    aliases: ['meta', 'meta.com'],
    logoText: 'MT',
    logoUrl: logo('meta'),
    color: '#0467df',
    background: '#edf5ff'
  },
  {
    id: 'facebook',
    name: 'Facebook',
    aliases: ['facebook', 'fb', '脸书', 'facebook.com'],
    logoText: 'FB',
    logoUrl: logo('facebook'),
    color: '#0866ff',
    background: '#edf4ff'
  },
  {
    id: 'instagram',
    name: 'Instagram',
    aliases: ['instagram', 'ins', 'ig', 'instagram.com'],
    logoText: 'IG',
    logoUrl: logo('instagram'),
    color: '#e4405f',
    background: '#fff0f3'
  },
  {
    id: 'proton',
    name: 'Proton',
    aliases: ['proton', 'protonmail', 'proton mail', 'proton pass', 'proton.me', 'protonmail.com'],
    logoText: 'PR',
    logoUrl: logo('proton'),
    color: '#6d4aff',
    background: '#f1eeff'
  },

  // 游戏 / 购物 / 金融 / 密码管理
  {
    id: 'steam',
    name: 'Steam',
    aliases: ['steam', 'steam guard', 'steampowered.com', 'steamcommunity.com'],
    logoText: 'ST',
    logoUrl: logo('steam'),
    color: '#1b2838',
    background: '#eef2f6'
  },
  {
    id: 'epicgames',
    name: 'Epic Games',
    aliases: ['epic', 'epic games', 'epicgames', 'epicgames.com'],
    logoText: 'EP',
    logoUrl: logo('epicgames'),
    color: '#1f2937',
    background: '#f1f5f9'
  },
  {
    id: 'amazon',
    name: 'Amazon',
    aliases: ['amazon', '亚马逊', 'amazon.com', 'amazon.cn', 'amazon.co.jp', 'amazon.co.uk'],
    logoText: 'AZ',
    logoUrl: logo('amazon'),
    color: '#ff9900',
    background: '#fff7eb'
  },
  {
    id: 'paypal',
    name: 'PayPal',
    aliases: ['paypal', '贝宝', 'paypal.com'],
    logoText: 'PP',
    logoUrl: logo('paypal'),
    color: '#003087',
    background: '#edf2fa'
  },
  {
    id: 'stripe',
    name: 'Stripe',
    aliases: ['stripe', 'stripe.com'],
    logoText: 'SP',
    logoUrl: logo('stripe'),
    color: '#635bff',
    background: '#f0efff'
  },
  {
    id: 'bitwarden',
    name: 'Bitwarden',
    aliases: ['bitwarden', 'bitwarden.com'],
    logoText: 'BW',
    logoUrl: logo('bitwarden'),
    color: '#175ddc',
    background: '#edf4ff'
  },
  {
    id: '1password',
    name: '1Password',
    aliases: ['1password', 'onepassword', '1password.com'],
    logoText: '1P',
    logoUrl: logo('1password'),
    color: '#0094f5',
    background: '#edf7ff'
  },
  {
    id: 'binance',
    name: 'Binance',
    aliases: ['binance', '币安', 'binance.com'],
    logoText: 'BN',
    logoUrl: logo('binance'),
    color: '#c99400',
    background: '#fff9e6'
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

const normalizeCandidate = (raw: string) =>
  raw
    .trim()
    .toLowerCase()
    .replace(/^https?:\/\//, '')
    .replace(/^www\./, '')
    .replace(/[/?#].*$/, '')
    .replace(/:\d+$/, '')
    .trim()

const extractDomainLabels = (host: string): string[] => {
  if (!host.includes('.') || host.includes(' ')) return []
  const parts = host.split('.').filter(Boolean)
  if (parts.length < 2) return []

  const candidates = [host]
  // Handle common two-level public suffixes like .co.uk, .com.cn, .org.cn
  const lastTwo = parts.slice(-2).join('.')
  const hasCompoundTld = /^(co|com|org|net|edu|gov)\.[a-z]{2}$/.test(lastTwo)
  if (hasCompoundTld && parts.length >= 3) {
    candidates.push(parts.slice(-3).join('.'))
    candidates.push(parts[parts.length - 3])
  } else {
    candidates.push(lastTwo)
    candidates.push(parts[parts.length - 2])
  }
  return candidates
}

export const findProvider = (service: string) => {
  const raw = service.trim().toLowerCase()
  if (!raw) return undefined

  const normalized = normalizeCandidate(raw)

  const exact = SERVICE_PROVIDERS.find(
    (provider) =>
      provider.id === normalized ||
      provider.name.toLowerCase() === raw ||
      provider.aliases.some((alias) => {
        const lower = alias.toLowerCase()
        return lower === raw || lower === normalized
      })
  )
  if (exact) return exact

  const domainCandidates = extractDomainLabels(normalized)
  if (domainCandidates.length === 0) return undefined

  for (const candidate of domainCandidates) {
    const matched = SERVICE_PROVIDERS.find((provider) =>
      provider.aliases.some((alias) => {
        const lower = alias.toLowerCase()
        return lower === candidate || (lower.includes('.') && normalized.endsWith(`.${lower}`))
      })
    )
    if (matched) return matched
  }

  return undefined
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
