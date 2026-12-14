<template>
  <el-container class="app-container">
    <el-aside :width="isCollapse ? '64px' : '220px'" class="sidebar">
      <div class="logo-container">
        <el-icon class="logo-icon"><Monitor /></el-icon>
        <span v-if="!isCollapse" class="logo-text">USB Monitor</span>
      </div>
      <el-menu
        :default-active="route.path"
        :collapse="isCollapse"
        :collapse-transition="false"
        router
        class="sidebar-menu"
      >
        <el-menu-item v-for="item in menu" :key="item.path" :index="item.path">
          <el-icon><component :is="item.icon" /></el-icon>
          <template #title>{{ item.label }}</template>
        </el-menu-item>
      </el-menu>
    </el-aside>

    <el-container class="content-container">
      <el-header class="header">
        <el-button
          text
          class="collapse-btn"
          :aria-label="isCollapse ? 'Expand menu' : 'Collapse menu'"
          @click="isCollapse = !isCollapse"
        >
          <el-icon :size="20"><Expand v-if="isCollapse" /><Fold v-else /></el-icon>
        </el-button>
        <h1>{{ route.meta.title }}</h1>
      </el-header>

      <el-main class="main-content">
        <router-view v-slot="{ Component }">
          <transition name="fade" mode="out-in">
            <component :is="Component" />
          </transition>
        </router-view>
      </el-main>
    </el-container>
  </el-container>
</template>

<script setup>
import { ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import {
  Monitor, DataBoard, Connection, Document, Check, Warning, Setting,
  Fold, Expand,
} from '@element-plus/icons-vue'
import { useNarrowScreen } from '@/composables/useNarrowScreen'

const route = useRoute()

const menu = [
  { path: '/dashboard', label: 'Dashboard', icon: DataBoard },
  { path: '/devices', label: 'Devices', icon: Connection },
  { path: '/events', label: 'Event Log', icon: Document },
  { path: '/whitelist', label: 'Whitelist', icon: Check },
  { path: '/badusb', label: 'BadUSB Detections', icon: Warning },
  { path: '/settings', label: 'Settings', icon: Setting },
]

// On narrow screens the menu starts collapsed so that it does not eat the page
const narrow = useNarrowScreen()
const isCollapse = ref(narrow.value)
watch(narrow, (value) => { isCollapse.value = value })
</script>

<style lang="scss" scoped>
.app-container {
  height: 100vh;
}

.sidebar {
  background: #fff;
  border-right: 1px solid #ebeef5;
  display: flex;
  flex-direction: column;
  overflow-x: hidden;

  .logo-container {
    display: flex;
    flex-shrink: 0;
    align-items: center;
    justify-content: center;
    height: 60px;
    border-bottom: 1px solid #ebeef5;

    .logo-icon {
      font-size: 24px;
      color: #409eff;
    }

    .logo-text {
      margin-left: 12px;
      font-size: 18px;
      font-weight: 600;
      color: #303133;
      white-space: nowrap;
    }
  }

  .sidebar-menu {
    flex: 1;
    border: none;
    padding: 10px 0;
  }
}

.content-container {
  flex-direction: column;
  min-width: 0;
}

.header {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 0 20px;
  background: #fff;
  border-bottom: 1px solid #ebeef5;
  height: 60px;

  .collapse-btn {
    padding: 8px;
  }

  h1 {
    margin: 0;
    font-size: 20px;
    font-weight: 500;
    color: #303133;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
}

.main-content {
  padding: 20px;
  background: #f0f2f5;
}

@media (max-width: 768px) {
  .header,
  .main-content {
    padding-left: 12px;
    padding-right: 12px;
  }
}
</style>
