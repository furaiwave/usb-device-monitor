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
      if (response.success) {
        entries.value = response.data
      }
    } catch (error) {
      console.error('Failed to fetch whitelist:', error)
      ElMessage.error('Failed to load whitelist')
    } finally {
      loading.value = false
    }
  }

  async function addEntry(data) {
    try {
      const response = await whitelistApi.add(data)
      if (response.success) {
        ElMessage.success('Whitelist entry added')
        await fetchWhitelist()
        return true
      }
    } catch (error) {
      console.error('Failed to add whitelist entry:', error)
      ElMessage.error(error?.error || 'Failed to add entry')
    }
    return false
  }

  async function removeEntry(id) {
    try {
      const response = await whitelistApi.remove(id)
      if (response.success) {
        ElMessage.success('Whitelist entry removed')
        await fetchWhitelist()
        return true
      }
    } catch (error) {
      console.error('Failed to remove whitelist entry:', error)
      ElMessage.error(error?.error || 'Failed to remove entry')
    }
    return false
  }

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
    editingEntry.value = null
  }

  return {
    entries,
    loading,
    dialogVisible,
    editingEntry,
    fetchWhitelist,
    addEntry,
    removeEntry,
    openAddDialog,
    openEditDialog,
    closeDialog,
  }
})