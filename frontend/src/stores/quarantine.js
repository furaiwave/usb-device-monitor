import { defineStore } from 'pinia'
import { quarantineApi } from '@/api'
import { ElMessage } from 'element-plus'

export const useQuarantineStore = defineStore('quarantine', () => {
  async function send(action, eventId, decidedBy, reason, successText) {
    try {
      await quarantineApi[action](eventId, { decided_by: decidedBy, reason })
      ElMessage.success(successText)
      return true
    } catch (error) {
      ElMessage.error(error.message)
      return false
    }
  }

  return {
    approve: (id, by, reason) => send('approve', id, by, reason, 'Device approved'),
    block: (id, by, reason) => send('block', id, by, reason, 'Device blocked'),
    whitelist: (id, by, reason) => send('whitelist', id, by, reason, 'Device added to whitelist'),
  }
})
