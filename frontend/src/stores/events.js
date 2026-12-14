import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { ElMessage } from 'element-plus'
import { eventsApi } from '@/api'

const emptyFilters = () => ({
  event_type: '',
  vid: '',
  pid: '',
  serial_number: '',
  user_name: '',
  date_from: '',
  date_to: '',
  limit: 50,
  offset: 0,
})

export const useEventsStore = defineStore('events', () => {
  const events = ref([])
  const total = ref(0)
  const loading = ref(false)
  const filters = ref(emptyFilters())

  const currentPage = computed(() => Math.floor(filters.value.offset / filters.value.limit) + 1)

  async function fetchEvents() {
    loading.value = true
    try {
      const response = await eventsApi.list(filters.value)
      events.value = response.data.items
      total.value = response.data.total
      return true
    } catch (error) {
      events.value = []
      total.value = 0
      ElMessage.error(error.message)
      return false
    } finally {
      loading.value = false
    }
  }

  function setPage(page) {
    filters.value.offset = (page - 1) * filters.value.limit
  }

  function clearFilters() {
    filters.value = { ...emptyFilters(), limit: filters.value.limit }
  }

  return {
    events,
    total,
    loading,
    filters,
    currentPage,
    fetchEvents,
    setPage,
    clearFilters,
  }
})
