import { defineStore } from 'pinia'
import { ref } from 'vue'
import { quarantineApi } from '@/api'
import { ElMessage } from 'element-plus'

export const useQuarantineStore = defineStore('quarantine', () => {
  const loading = ref(false)

  async function approve(eventId, decidedBy, reason) {
    loading.value = true
    try {
      const response = await quarantineApi.approve(eventId, { decided_by: decidedBy, reason })
      if (response.success) {
        ElMessage.success('Device approved')
        return true
      }
    } catch (error) {
      console.error('Failed to approve device:', error)
      ElMessage.error(error?.error || 'Failed to approve')
    } finally {
      loading.value = false
    }
    return false
  }

  async function block(eventId, decidedBy, reason) {
    loading.value = true
    try {
      const response = await quarantineApi.block(eventId, { decided_by: decidedBy, reason })
      if (response.success) {
        ElMessage.success('Device blocked')
        return true
      }
    } catch (error) {
      console.error('Failed to block device:', error)
      ElMessage.error(error?.error || 'Failed to block')
    } finally {
      loading.value = false
    }
    return false
  }

  async function whitelist(eventId, decidedBy, reason) {
    loading.value = true
    try {
      const response = await quarantineApi.whitelist(eventId, { decided_by: decidedBy, reason })
      if (response.success) {
        ElMessage.success('Device added to whitelist')
        return true
      }
    } catch (error) {
      console.error('Failed to whitelist device:', error)
      ElMessage.error(error?.error || 'Failed to whitelist')
    } finally {
      loading.value = false
    }
    return false
  }

  return {
    loading,
    approve,
    block,
    whitelist,
  }
})