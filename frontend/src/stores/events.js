import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { eventsApi } from '@/api'

export const useEventsStore = defineStore('events', () => {
  const events = ref([])
  const total = ref(0)
  const loading = ref(false)
  const filters = ref({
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
  const stats = ref({
    total: 0,
    connected: 0,
    disconnected: 0,
    blocked: 0,
    quarantined: 0,
    suspicious: 0,
    last_24h: 0,
  })

  const currentPage = computed(() => Math.floor(filters.value.offset / filters.value.limit) + 1)
  const totalPages = computed(() => Math.ceil(total.value / filters.value.limit))

  async function fetchEvents() {
    loading.value = true
    try {
      const response = await eventsApi.list(filters.value)
      if (response.success) {
        events.value = response.data.items
        total.value = response.data.total
      }
    } catch (error) {
      console.error('Failed to fetch events:', error)
      events.value = []
      total.value = 0
    } finally {
      loading.value = false
    }
  }

  async function fetchStats() {
    try {
      const response = await eventsApi.stats()
      if (response.success) {
        stats.value = response.data
      }
    } catch (error) {
      console.error('Failed to fetch stats:', error)
    }
  }

  function setFilter(key, value) {
    filters.value[key] = value
    if (key !== 'offset' && key !== 'limit') {
      filters.value.offset = 0
    }
  }

  function setPage(page) {
    filters.value.offset = (page - 1) * filters.value.limit
  }

  function clearFilters() {
    filters.value = {
      event_type: '',
      vid: '',
      pid: '',
      serial_number: '',
      user_name: '',
      date_from: '',
      date_to: '',
      limit: 50,
      offset: 0,
    }
  }

  async function refresh() {
    await Promise.all([fetchEvents(), fetchStats()])
  }

  return {
    events,
    total,
    loading,
    filters,
    stats,
    currentPage,
    totalPages,
    fetchEvents,
    fetchStats,
    setFilter,
    setPage,
    clearFilters,
    refresh,
  }
})