import { defineStore } from 'pinia'
import { ref } from 'vue'
import { badusbApi } from '@/api'

export const useBadUsbStore = defineStore('badusb', () => {
  const detections = ref([])
  const loading = ref(false)
  const selectedEventId = ref(null)

  async function fetchDetections(eventId) {
    loading.value = true
    selectedEventId.value = eventId
    try {
      const response = await badusbApi.getDetections(eventId)
      if (response.success) {
        detections.value = response.data
      }
    } catch (error) {
      console.error('Failed to fetch BadUSB detections:', error)
      detections.value = []
    } finally {
      loading.value = false
    }
  }

  function clearDetections() {
    detections.value = []
    selectedEventId.value = null
  }

  return {
    detections,
    loading,
    selectedEventId,
    fetchDetections,
    clearDetections,
  }
})