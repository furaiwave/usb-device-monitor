<template>
  <el-config-provider :locale="locale">
    <el-container class="app-container">
      <el-aside :width="isCollapse ? '64px' : '260px'" class="sidebar">
        <div class="logo-container">
          <el-icon class="logo-icon" v-if="!isCollapse"><Monitor /></el-icon>
          <span v-if="!isCollapse" class="logo-text">USB Monitor</span>
        </div>
        <el-menu
          :default-active="activeMenu"
          :collapse="isCollapse"
          :unique-opened="true"
          router
          class="sidebar-menu"
        >
          <el-menu-item index="/dashboard">
            <el-icon><DataBoard /></el-icon>
            <template #title>Dashboard</template>
          </el-menu-item>
          <el-menu-item index="/devices">
            <el-icon><Usb /></el-icon>
            <template #title>Devices</template>
          </el-menu-item>
          <el-menu-item index="/events">
            <el-icon><Document /></el-icon>
            <template #title>Event Log</template>
          </el-menu-item>
          <el-menu-item index="/whitelist">
            <el-icon><Check /></el-icon>
            <template #title>Whitelist</template>
          </el-menu-item>
          <el-menu-item index="/badusb">
            <el-icon><Warning /></el-icon>
            <template #title>BadUSB Detections</template>
          </el-menu-item>
          <el-menu-item index="/settings">
            <el-icon><Setting /></el-icon>
            <template #title>Settings</template>
          </el-menu-item>
        </el-menu>
        <div class="collapse-btn" @click="toggleCollapse">
          <el-icon><Fold v-if="!isCollapse" /><Expand v-else /></el-icon>
        </div>
      </el-aside>

      <el-container>
        <el-header class="header">
          <div class="header-left">
            <h1 v-if="!isCollapse">{{ pageTitle }}</h1>
          </div>
          <div class="header-right">
            <el-dropdown>
              <span class="user-dropdown">
                <el-icon><User /></el-icon>
                <span>{{ username }}</span>
                <el-icon class="caret"><ArrowDown /></el-icon>
              </span>
              <template #dropdown>
                <el-dropdown-menu>
                  <el-dropdown-item disabled>{{ userInfo }}</el-dropdown-item>
                  <el-dropdown-item divided @click="logout">Logout</el-dropdown-item>
                </el-dropdown-menu>
              </template>
            </el-dropdown>
          </div>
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
  </el-config-provider>
</template>

<script setup>
import { ref, computed, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import { ElConfigProvider } from 'element-plus'
import zhCn from 'element-plus/dist/locale/zh-cn.mjs'

// Icons
import {
  Monitor, DataBoard, Usb, Document, Check, Warning, Setting,
  Fold, Expand, User, ArrowDown
} from '@element-plus/icons-vue'

const route = useRoute()
const isCollapse = ref(false)
const locale = ref(zhCn)
const username = ref(whoami() || 'admin')

const pageTitleMap = {
  '/dashboard': 'Dashboard',
  '/devices': 'Device Management',
  '/events': 'Event Log',
  '/whitelist': 'Whitelist Management',
  '/badusb': 'BadUSB Detections',
  '/settings': 'Settings',
}

const activeMenu = computed(() => route.path)
const pageTitle = computed(() => pageTitleMap[route.path] || 'USB Monitor')

const userInfo = computed(() => `${username.value} @ ${getComputerName()}`)

function whoami() {
  // In real app, this would come from auth context
  return navigator.userAgent.includes('Windows') ? 'Windows User' : 'Linux User'
}

function getComputerName() {
  return 'Workstation-' + Math.random().toString(36).substr(2, 6).toUpperCase()
}

function toggleCollapse() {
  isCollapse.value = !isCollapse.value
}

function logout() {
  // Implement logout logic
  console.log('Logout clicked')
}
</script>

<style lang="scss" scoped>
.app-container {
  height: 100vh;
  display: flex;
  flex-direction: column;
}

.sidebar {
  height: 100%;
  background: #fff;
  border-right: 1px solid #ebeef5;
  display: flex;
  flex-direction: column;
  transition: width 0.3s ease;
  
  .logo-container {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 60px;
    padding: 0 20px;
    border-bottom: 1px solid #ebeef5;
    overflow: hidden;
    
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
  
  .collapse-btn {
    position: absolute;
    bottom: 20px;
    right: -16px;
    width: 32px;
    height: 32px;
    border-radius: 50%;
    background: #fff;
    border: 1px solid #dcdfe6;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    box-shadow: 0 2px 8px rgba(0,0,0,0.1);
    z-index: 10;
    
    &:hover {
      background: #f5f7fa;
    }
  }
}

.header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 0 20px;
  background: #fff;
  border-bottom: 1px solid #ebeef5;
  height: 60px;
  
  .header-left h1 {
    margin: 0;
    font-size: 20px;
    font-weight: 500;
    color: #303133;
  }
  
  .header-right {
    .user-dropdown {
      display: flex;
      align-items: center;
      gap: 8px;
      cursor: pointer;
      padding: 8px 12px;
      border-radius: 6px;
      transition: background 0.2s;
      
      &:hover {
        background: #f5f7fa;
      }
      
      .caret {
        font-size: 12px;
      }
    }
  }
}

.main-content {
  padding: 20px;
  background: #f0f2f5;
  min-height: calc(100vh - 60px);
  overflow-y: auto;
}

.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.3s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}

/* Responsive */
@media (max-width: 768px) {
  .sidebar {
    position: absolute;
    z-index: 100;
    height: 100vh;
    box-shadow: 0 2px 12px rgba(0,0,0,0.1);
  }
  
  .main-content {
    margin-left: 0;
  }
}
</style>