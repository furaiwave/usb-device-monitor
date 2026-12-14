import { createRouter, createWebHistory } from 'vue-router'

const routes = [
  {
    path: '/',
    redirect: '/dashboard'
  },
  {
    path: '/dashboard',
    name: 'Dashboard',
    component: () => import('@/views/Dashboard.vue'),
    meta: { title: 'Dashboard' }
  },
  {
    path: '/devices',
    name: 'Devices',
    component: () => import('@/views/Devices.vue'),
    meta: { title: 'Device Management' }
  },
  {
    path: '/events',
    name: 'Events',
    component: () => import('@/views/Events.vue'),
    meta: { title: 'Event Log' }
  },
  {
    path: '/whitelist',
    name: 'Whitelist',
    component: () => import('@/views/Whitelist.vue'),
    meta: { title: 'Whitelist Management' }
  },
  {
    path: '/badusb',
    name: 'BadUsb',
    component: () => import('@/views/BadUsb.vue'),
    meta: { title: 'BadUSB Detections' }
  },
  {
    path: '/settings',
    name: 'Settings',
    component: () => import('@/views/Settings.vue'),
    meta: { title: 'Settings' }
  },
  {
    path: '/:pathMatch(.*)*',
    redirect: '/dashboard'
  },
]

const router = createRouter({
  history: createWebHistory(),
  routes,
})

router.afterEach((to) => {
  document.title = `${to.meta.title} | USB Device Monitor`
})

export default router