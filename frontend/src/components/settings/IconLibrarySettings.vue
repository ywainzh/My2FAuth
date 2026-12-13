<template>
  <div class="settings-section">
    <div class="settings-section-heading settings-heading-compact">
      <div class="icon-section-title">
        <h2>账户图标库</h2>
        <span v-if="iconStore.icons.length" class="pill">{{ iconStore.icons.length }} 个扩展图标</span>
      </div>
      <div class="settings-actions">
        <button class="secondary-button" type="button" :disabled="uploading" @click="triggerUpload">
          <Upload :size="16" />
          {{ uploading ? '上传中...' : '上传' }}
        </button>
        <button class="primary-button" type="button" :disabled="iconStore.syncing" @click="handleSyncRemote">
          <RefreshCw :size="16" />
          {{ iconStore.syncing ? '同步中...' : '同步图标' }}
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

    <div class="settings-row icon-fetch-row">
      <div class="settings-row-copy">
        <strong>网站抓取</strong>
      </div>
      <input
        v-model.trim="faviconDomain"
        class="icon-domain-input"
        type="text"
        autocomplete="off"
        placeholder="输入域名，如 notion.so"
        @keydown.enter.prevent="handleFetchFavicon"
      />
      <div class="settings-actions">
        <button
          class="secondary-button"
          type="button"
          :disabled="fetching || !faviconDomain"
          @click="handleFetchFavicon"
        >
          <Globe :size="15" />
          {{ fetching ? '抓取中...' : '抓取' }}
        </button>
        <button
          v-if="iconStore.icons.length"
          class="secondary-button"
          type="button"
          @click="showManager = !showManager"
        >
          <ChevronUp v-if="showManager" :size="15" />
          <ChevronDown v-else :size="15" />
          {{ showManager ? '收起管理' : '管理' }}
        </button>
      </div>
    </div>

    <div v-if="showManager && iconStore.icons.length" class="icon-manager-panel">
      <div class="icon-lib-grid">
        <div v-for="icon in iconStore.icons" :key="icon.id" class="icon-lib-card">
          <div class="account-icon icon-lib-avatar">
            <img :src="icon.dataUrl" :alt="icon.name" />
          </div>
          <div class="icon-lib-info">
            <template v-if="editingId === icon.id">
              <input v-model.trim="editName" class="icon-edit-input" placeholder="名称" />
              <input v-model.trim="editAliases" class="icon-edit-input" placeholder="别名，逗号分隔" />
            </template>
            <template v-else>
              <strong :title="icon.name">{{ icon.name }}</strong>
              <span class="icon-lib-meta">{{ sourceLabel(icon.source) }}</span>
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
              <button class="icon-button" type="button" title="编辑" @click="startEdit(icon)">
                <Pencil :size="15" />
              </button>
              <button class="icon-button danger" type="button" title="删除" @click="removeIcon(icon)">
                <Trash2 :size="15" />
              </button>
            </template>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { Check, ChevronDown, ChevronUp, Globe, Pencil, RefreshCw, Trash2, Upload, X } from 'lucide-vue-next'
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
const showManager = ref(false)

const editingId = ref<number | null>(null)
const editName = ref('')
const editAliases = ref('')

onMounted(async () => {
  await iconStore.ensureLoaded()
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
    const result = await iconStore.syncRemote()
    bus.notify(
      `同步完成：新增 ${result.added}，更新 ${result.updated}，跳过 ${result.skipped}`,
      'success'
    )
  } catch (error) {
    bus.notify(String(error), 'error')
  }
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
    bus.notify('图标已更新', 'success')
  } catch (error) {
    bus.notify(String(error), 'error')
  }
}

const removeIcon = async (icon: IconItem) => {
  try {
    await iconStore.remove(icon.id)
    if (!iconStore.icons.length) {
      showManager.value = false
    }
    bus.notify(`已删除图标「${icon.name}」`, 'success')
  } catch (error) {
    bus.notify(String(error), 'error')
  }
}
</script>

<style scoped>
.icon-section-title {
  display: flex;
  align-items: center;
  gap: 10px;
}

.icon-fetch-row {
  display: flex;
  align-items: center;
  gap: 12px;
}

.icon-domain-input {
  flex: 1;
  min-width: 0;
}

.icon-manager-panel {
  margin-top: 12px;
  padding-top: 12px;
  border-top: 1px solid var(--border-subtle, #e2e8f0);
}

.icon-lib-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
  gap: 8px;
}

.icon-lib-card {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 10px;
  border: 1px solid var(--border-subtle, #e2e8f0);
  border-radius: 10px;
  background: var(--surface-muted, #f8fafc);
}

.icon-lib-avatar {
  width: 32px;
  height: 32px;
  flex-shrink: 0;
}

.icon-lib-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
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
}

.icon-edit-input {
  padding: 4px 8px;
  font-size: 12px;
}

.icon-lib-actions {
  display: flex;
  gap: 2px;
  flex-shrink: 0;
}

.hidden-file-input {
  display: none;
}
</style>
