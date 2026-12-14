import { defineStore } from 'pinia'
import { ref } from 'vue'
import { whitelistApi } from '@/api'
import { ElMessage } from 'element-plus'

export const useWhitelistStore = defineStore('whitelist', () => {
  const entries = ref([])
  const loading = ref(false)
  const dialogVisible = ref(false)
  const editingEntry = ref(null)

  async function fetchWhitelist() {
    loading.value = true
    try {
      const response = await whitelistApi.list()
      entries.value = response.data
    } catch (error) {
      ElMessage.error(error.message)
    } finally {
      loading.value = false
    }
  }

  async function mutate(request, successText) {
    try {
      await request()
      ElMessage.success(successText)
      await fetchWhitelist()
      return true
    } catch (error) {
      ElMessage.error(error.message)
      return false
    }
  }

  const addEntry = (data) => mutate(() => whitelistApi.add(data), 'Whitelist entry added')
  const updateEntry = (id, data) => mutate(() => whitelistApi.update(id, data), 'Whitelist entry updated')
  const removeEntry = (id) => mutate(() => whitelistApi.remove(id), 'Whitelist entry removed')

  function openAddDialog() {
    editingEntry.value = null
    dialogVisible.value = true
  }

  function openEditDialog(entry) {
    editingEntry.value = { ...entry }
    dialogVisible.value = true
  }

  function closeDialog() {
    dialogVisible.value = false
  }

  return {
    entries,
    loading,
    dialogVisible,
    editingEntry,
    fetchWhitelist,
    addEntry,
    updateEntry,
    removeEntry,
    openAddDialog,
    openEditDialog,
    closeDialog,
  }
})
