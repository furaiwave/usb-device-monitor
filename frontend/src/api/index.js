import axios from 'axios'

const api = axios.create({
  baseURL: '/api',
  timeout: 10000,
  headers: {
    'Content-Type': 'application/json',
  },
})

// Every failure becomes an Error with a message that can be shown as is
api.interceptors.response.use(
  (response) => response.data,
  (error) => {
    const message = error.response?.data?.error
      || (!error.response || error.response.status >= 500
        ? 'Backend is not reachable'
        : `Request failed (${error.response.status})`)
    return Promise.reject(new Error(message))
  },
)

export const whitelistApi = {
  list: () => api.get('/whitelist'),
  add: (data) => api.post('/whitelist', data),
  update: (id, data) => api.put(`/whitelist/${id}`, data),
  remove: (id) => api.delete(`/whitelist/${id}`),
}

export const devicesApi = {
  list: () => api.get('/devices'),
}

export const eventsApi = {
  // empty filters must not be sent, otherwise they would be matched literally
  list: (params = {}) => api.get('/events', {
    params: Object.fromEntries(
      Object.entries(params).filter(([, value]) => value !== '' && value !== null && value !== undefined),
    ),
  }),
  get: (id) => api.get(`/events/${id}`),
  stats: () => api.get('/events/stats'),
  timeline: () => api.get('/events/timeline'),
}

export const quarantineApi = {
  approve: (id, data) => api.post(`/quarantine/${id}/approve`, data),
  block: (id, data) => api.post(`/quarantine/${id}/block`, data),
  whitelist: (id, data) => api.post(`/quarantine/${id}/whitelist`, data),
}

export const badusbApi = {
  list: () => api.get('/badusb'),
  getDetections: (eventId) => api.get(`/badusb/${eventId}`),
}

export const settingsApi = {
  get: () => api.get('/settings'),
}

export default api
