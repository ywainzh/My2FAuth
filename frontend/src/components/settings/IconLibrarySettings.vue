<template>
  <div class="settings-section">
    <div class="settings-section-heading settings-heading-compact">
      <div class="settings-backup-heading">
        <h2>账户图标库</h2>
        <span class="settings-backup-formats">
          自定义 / 抓取 / 远端同步的图标保存在 SQLite 数据库，无需发版即可新增
        </span>
      </div>
      <div class="settings-actions">
        <button class="secondary-button" type="button" :disabled="uploading" @click="triggerUpload">
          <Upload :size="16" />
          {{ uploading ? '上传中...' : '上传图标' }}
        </button>
        <button class="primary-button" type="button" :disabled="iconStore.syncing" @click="handleSyncRemote">
          <RefreshCw :size="16" />
          {{ iconStore.syncing ? '同步中...' : '同步远端图标库' }}
        </button>
        <input
          ref="fileInputRef"
          type="file"
          accept="image/png,image/jpeg,image/webp,image/svg+xml,image/x-icon,image/gif"
          class="hidden-file-input"
          @change="handleFileChange"
        />
      </div>
    </div>

    <div class="icon-lib-toolbar">
      <div class="icon-lib-input-group">
        <input
          v-model.trim="faviconDomain"
          type="text"
          autocomplete="off"
          placeholder="输入域名一键抓取网站图标（如 notion.so、linear.app）"
          @keydown.enter.prevent="handleFetchFavicon"
        />
        <button
          class="secondary-button"
          type="button"
          :disabled="fetching || !faviconDomain"
          @click="handleFetchFavicon"
        >
          <Globe :size="15" />
          {{ fetching ? '抓取中...' : '抓取 Favicon' }}
        </button>
      </div>

      <details class="icon-lib-remote-config">
        <summary>远端图标库清单地址（高级）</summary>
        <div class="icon-lib-input-group remote-url-row">
          <input
            v-model.trim="manifestUrl"
            type="url"
            autocomplete="off"
            :placeholder="iconStore.defaultManifestUrl || 'https://raw.githubusercontent.com/.../manifest.json'"
          />
          <button class="secondary-button" type="button" @click="resetManifestUrl">恢复默认</button>
        </div>
        <p v-if="iconStore.lastSync" class="muted sync-summary">
          上次同步：{{ iconStore.lastSync.syncedAt }} · 共 {{ iconStore.lastSync.total }} 项（新增
          {{ iconStore.lastSync.added }} / 更新 {{ iconStore.lastSync.updated }} / 跳过
          {{ iconStore.lastSync.skipped }}<template v-if="iconStore.lastSync.failed"> / 失败 {{ iconStore.lastSync.failed }}</template>）
        </p>
      </details>
    </div>

    <div v-if="iconStore.icons.length" class="icon-lib-grid">
      <div v-for="icon in iconStore.icons" :key="icon.id" class="icon-lib-card">
        <div class="account-icon icon-lib-avatar">
          <img :src="icon.dataUrl" :alt="icon.name" />
        </div>
        <div class="icon-lib-info">
          <template v-if="editingId === icon.id">
            <input v-model.trim="editName" class="icon-edit-input" placeholder="图标名称" />
            <input
              v-model.trim="editAliases"
              class="icon-edit-input"
              placeholder="匹配别名，逗号分隔（如 notion, notion.so）"
            />
          </template>
          <template v-else>
            <strong :title="icon.name">{{ icon.name }}</strong>
            <span class="icon-lib-meta">
              {{ sourceLabel(icon.source) }}
              <template v-if="icon.aliases.length"> · {{ icon.aliases.join(', ') }}</template>
            </span>
          </template>
        </div>
        <div class="icon-lib-actions">
          <template v-if="editingId === icon.id">
            <button class="icon-button" type="button" title="保存" @click="saveEdit(icon.id)">
              <Check :size="15" />
            </button>
            <button class="icon-button" type="button" title="取消" @click="cancelEdit">
              <X :size="15" />
            </button>
          </template>
          <template v-else>
            <button class="icon-button" type="button" title="编辑名称与匹配别名" @click="startEdit(icon)">
              <Pencil :size="15" />
            </button>
            <button class="icon-button danger" type="button" title="删除图标" @click="removeIcon(icon)">
              <Trash2 :size="15" />
            </button>
          </template>
        </div>
      </div>
    </div>
    <p v-else class="muted icon-lib-empty">
      暂无自定义或远端同步图标。可点击上方「上传图标」、输入域名抓取，或点击「同步远端图标库」。
    </p>
  </div>
</template>

<script setup lang="ts">
import { Check, Globe, Pencil, RefreshCw, Trash2, Upload, X } from 'lucide-vue-next'
import { onMounted, ref } from 'vue'
import type { IconItem } from '../../api/types'
import { useBusStore } from '../../stores/bus'
import { useIconStore } from '../../stores/iconStore'

const bus = useBusStore()
const iconStore = useIconStore()

const fileInputRef = ref<HTMLInputElement | null>(null)
const uploading = ref(false)
const fetching = ref(false)
const faviconDomain = ref('')
const manifestUrl = ref('')

const editingId = ref<number | null>(null)
const editName = ref('')
const editAliases = ref('')

onMounted(async () => {
  await iconStore.ensureLoaded()
  const defaultUrl = await iconStore.loadDefaultManifestUrl()
  if (!manifestUrl.value) {
    manifestUrl.value = defaultUrl
  }
})

const sourceLabel = (source: string) => {
  switch (source) {
    case 'custom':
      return '本地上传'
    case 'favicon':
      return '网站抓取'
    case 'remote':
      return '远端同步'
    case 'import':
      return '导入'
    default:
      return source
  }
}

const triggerUpload = () => {
  fileInputRef.value?.click()
}

const handleFileChange = async (event: Event) => {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return

  uploading.value = true
  try {
    const dataUrl = await new Promise<string>((resolve, reject) => {
      const reader = new FileReader()
      reader.onload = () => resolve(String(reader.result ?? ''))
      reader.onerror = () => reject(new Error('读取图片失败'))
      reader.readAsDataURL(file)
    })
    const name = file.name.replace(/\.[^.]+$/, '') || '自定义图标'
    const item = await iconStore.upload({
      name,
      mime: file.type || 'image/png',
      base64Data: dataUrl,
      aliases: [name]
    })
    bus.notify(`已添加图标「${item.name}」`, 'success')
  } catch (error) {
    bus.notify(String(error), 'error')
  } finally {
    uploading.value = false
  }
}

const handleFetchFavicon = async () => {
  if (!faviconDomain.value.trim()) return
  fetching.value = true
  try {
    const item = await iconStore.fetchByDomain({ domain: faviconDomain.value.trim() })
    faviconDomain.value = ''
    bus.notify(`已抓取图标「${item.name}」`, 'success')
  } catch (error) {
    bus.notify(String(error), 'error')
  } finally {
    fetching.value = false
  }
}

const handleSyncRemote = async () => {
  try {
    const result = await iconStore.syncRemote(manifestUrl.value || undefined)
    bus.notify(
      `远端图标同步完成：新增 ${result.added}，更新 ${result.updated}，跳过 ${result.skipped}`,
      'success'
    )
  } catch (error) {
    bus.notify(String(error), 'error')
  }
}

const resetManifestUrl = () => {
  manifestUrl.value = iconStore.defaultManifestUrl
}

const startEdit = (icon: IconItem) => {
  editingId.value = icon.id
  editName.value = icon.name
  editAliases.value = icon.aliases.join(', ')
}

const cancelEdit = () => {
  editingId.value = null
  editName.value = ''
  editAliases.value = ''
}

const saveEdit = async (id: number) => {
  try {
    const aliases = editAliases.value
      .split(/[,，]/)
      .map((item) => item.trim())
      .filter(Boolean)
    await iconStore.update({
      id,
      name: editName.value,
      aliases
    })
    cancelEdit()
    bus.notify('图标信息已更新', 'success')
  } catch (error) {
    bus.notify(String(error), 'error')
  }
}

const removeIcon = async (icon: IconItem) => {
  try {
    await iconStore.remove(icon.id)
    bus.notify(`已删除图标「${icon.name}」`, 'success')
  } catch (error) {
    bus.notify(String(error), 'error')
  }
}
</script>

<style scoped>
.icon-lib-toolbar {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin-top: 12px;
}

.icon-lib-input-group {
  display: flex;
  gap: 8px;
  align-items: center;
}

.icon-lib-input-group input {
  flex: 1;
  min-width: 0;
}

.icon-lib-remote-config {
  font-size: 13px;
  color: var(--text-muted, #64748b);
}

.icon-lib-remote-config summary {
  cursor: pointer;
  user-select: none;
}

.remote-url-row {
  margin-top: 8px;
}

.sync-summary {
  margin-top: 6px;
  font-size: 12px;
}

.icon-lib-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
  gap: 10px;
  margin-top: 14px;
}

.icon-lib-card {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 12px;
  border: 1px solid var(--border-subtle, #e2e8f0);
  border-radius: 10px;
  background: var(--surface-muted, #f8fafc);
}

.icon-lib-avatar {
  width: 36px;
  height: 36px;
  flex-shrink: 0;
}

.icon-lib-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.icon-lib-info strong {
  font-size: 13px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.icon-lib-meta {
  font-size: 12px;
  color: var(--text-muted, #64748b);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.icon-edit-input {
  padding: 4px 8px;
  font-size: 12px;
}

.icon-lib-actions {
  display: flex;
  gap: 4px;
  flex-shrink: 0;
}

.icon-lib-empty {
  margin-top: 12px;
  font-size: 13px;
}

.hidden-file-input {
  display: none;
}
</style>
