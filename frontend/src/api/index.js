import axios from 'axios'

const api = axios.create({
  baseURL: '/api',
  timeout: 10000,
  headers: {
    'Content-Type': 'application/json',
  },
})

// Request interceptor
api.interceptors.request.use(
  (config) => {
    // Add auth token if needed
    const token = localStorage.getItem('auth_token')
    if (token) {
      config.headers.Authorization = `Bearer ${token}`
    }
    return config
  },
  (error) => Promise.reject(error)
)

// Response interceptor
api.interceptors.response.use(
  (response) => response.data,
  (error) => {
    if (error.response?.status === 401) {
      // Handle unauthorized
      localStorage.removeItem('auth_token')
      window.location.href = '/login'
    }
    return Promise.reject(error.response?.data || error.message)
  }
)

// API endpoints
export const whitelistApi = {
  list: () => api.get('/whitelist'),
  add: (data) => api.post('/whitelist', data),
  remove: (id) => api.delete(`/whitelist/${id}`),
}

export const eventsApi = {
  list: (params) => api.get('/events', { params }),
  get: (id) => api.get(`/events/${id}`),
  stats: () => api.get('/events/stats'),
}

export const quarantineApi = {
  approve: (id, data) => api.post(`/quarantine/${id}/approve`, data),
  block: (id, data) => api.post(`/quarantine/${id}/block`, data),
  whitelist: (id, data) => api.post(`/quarantine/${id}/whitelist`, data),
}

export const badusbApi = {
  getDetections: (eventId) => api.get(`/badusb/${eventId}`),
}

export const healthApi = {
  check: () => api.get('/health'),
}

export default api