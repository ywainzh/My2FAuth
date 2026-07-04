<template>
  <div class="page-grid">
    <section class="panel">
      <div class="panel-heading">
        <div>
          <span class="eyebrow">Organization</span>
          <h2>Groups</h2>
        </div>
      </div>
      <form class="inline-form" @submit.prevent="save">
        <input v-model="name" placeholder="Group name" required />
        <input v-model="color" type="color" />
        <button class="primary-button"><Plus :size="17" /> Add</button>
      </form>
      <div class="group-list">
        <div v-for="group in groups.groups" :key="group.id" class="group-row">
          <span class="swatch" :style="{ background: group.color }"></span>
          <strong>{{ group.name }}</strong>
          <button class="icon-button danger" @click="groups.remove(group.id)"><Trash2 :size="17" /></button>
        </div>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { Plus, Trash2 } from 'lucide-vue-next'
import { useGroupStore } from '../stores/groupStore'

const groups = useGroupStore()
const name = ref('')
const color = ref('#3b82f6')

onMounted(() => groups.load())

const save = async () => {
  await groups.save({ name: name.value, color: color.value, showInChips: true })
  name.value = ''
}
</script>
