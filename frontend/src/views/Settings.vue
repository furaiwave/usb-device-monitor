<template>
  <div class="settings-view">
    <div class="page-header">
      <h2>Settings</h2>
    </div>

    <el-card class="mb-4">
      <template #header>
        <h3>General Settings</h3>
      </template>
      <el-form :model="generalSettings" label-width="200px" class="settings-form">
        <el-form-item label="Quarantine Enabled">
          <el-switch v-model="generalSettings.quarantine_enabled" active-value="true" inactive-value="false" />
        </el-form-item>
        <el-form-item label="Auto-block Suspicious Devices">
          <el-switch v-model="generalSettings.auto_block_suspicious" active-value="true" inactive-value="false" />
        </el-form-item>
        <el-form-item label="Scan Interval (seconds)">
          <el-input-number v-model="generalSettings.scan_interval" :min="1" :max="60" :step="1" style="width: 100px" />
        </el-form-item>
        <el-form-item label="Log Level">
          <el-select v-model="generalSettings.log_level" style="width: 150px">
            <el-option label="Debug" value="debug" />
            <el-option label="Info" value="info" />
            <el-option label="Warn" value="warn" />
            <el-option label="Error" value="error" />
          </el-select>
        </el-form-item>
        <el-form-item>
          <el-button type="primary" @click="saveGeneralSettings">
            <el-icon><Save /></el-icon>
            Save General Settings
          </el-button>
        </el-form-item>
      </el-form>
    </el-card>

    <el-card class="mb-4">
      <template #header>
        <h3>Database Configuration</h3>
      </template>
      <el-form :model="dbSettings" label-width="200px" class="settings-form">
        <el-form-item label="Database Host">
          <el-input v-model="dbSettings.host" placeholder="localhost" style="width: 300px" />
        </el-form-item>
        <el-form-item label="Database Port">
          <el-input-number v-model="dbSettings.port" :min="1" :max="65535" style="width: 120px" />
        </el-form-item>
        <el-form-item label="Database Name">
          <el-input v-model="dbSettings.name" placeholder="usb_monitor" style="width: 300px" />
        </el-form-item>
        <el-form-item label="Username">
          <el-input v-model="dbSettings.user" placeholder="usb_monitor" style="width: 300px" />
        </el-form-item>
        <el-form-item label="Password">
          <el-input v-model="dbSettings.password" type="password" placeholder="******" style="width: 300px" show-password />
        </el-form-item>
        <el-form-item>
          <el-button type="primary" @click="testDbConnection">
            <el-icon><Connection /></el-icon>
            Test Connection
          </el-button>
          <el-button type="primary" @click="saveDbSettings">
            <el-icon><Save /></el-icon>
            Save Database Settings
          </el-button>
        </el-form-item>
      </el-form>
    </el-card>

    <el-card class="mb-4">
      <template #header>
        <h3>API Server Configuration</h3>
      </template>
      <el-form :model="apiSettings" label-width="200px" class="settings-form">
        <el-form-item label="API Host">
          <el-input v-model="apiSettings.host" placeholder="0.0.0.0" style="width: 200px" />
        </el-form-item>
        <el-form-item label="API Port">
          <el-input-number v-model="apiSettings.port" :min="1" :max="65535" style="width: 120px" />
        </el-form-item>
        <el-form-item label="CORS Enabled">
          <el-switch v-model="apiSettings.cors_enabled" active-value="true" inactive-value="false" />
        </el-form-item>
        <el-form-item>
          <el-button type="primary" @click="saveApiSettings">
            <el-icon><Save /></el-icon>
            Save API Settings
          </el-button>
        </el-form-item>
      </el-form>
    </el-card>

    <el-card class="mb-4">
      <template #header>
        <h3>System Information</h3>
      </template>
      <el-descriptions :column="2" border>
        <el-descriptions-item label="Backend Version">{{ systemInfo.backend_version }}</el-descriptions-item>
        <el-descriptions-item label="Frontend Version">{{ systemInfo.frontend_version }}</el-descriptions-item>
        <el-descriptions-item label="Database">{{ systemInfo.database }}</el-descriptions-item>
        <el-descriptions-item label="Platform">{{ systemInfo.platform }}</el-descriptions-item>
        <el-descriptions-item label="Node.js Version">{{ systemInfo.node_version }}</el-descriptions-item>
        <el-descriptions-item label="Rust Version">{{ systemInfo.rust_version }}</el-descriptions-item>
        <el-descriptions-item label="Uptime">{{ systemInfo.uptime }}</el-descriptions-item>
        <el-descriptions-item label="Memory Usage">{{ systemInfo.memory_usage }}</el-descriptions-item>
      </el-descriptions>
    </el-card>

    <el-card>
      <template #header>
        <h3>Danger Zone</h3>
      </template>
      <div class="danger-zone">
        <el-button type="danger" @click="clearAllEvents" :loading="clearingEvents">
          <el-icon><Delete /></el-icon>
          Clear All Events
        </el-button>
        <el-button type="danger" @click="resetWhitelist" :loading="resettingWhitelist">
          <el-icon><Refresh /></el-icon>
          Reset Whitelist
        </el-button>
        <el-button type="danger" @click="restartService" :loading="restartingService">
          <el-icon><Reload /></el-icon>
          Restart USB Monitor Service
        </el-button>
      </div>
    </el-card>
  </div>
</template>

<script setup>
import { ref, reactive, onMounted } from 'vue'
import { ElMessage } from 'element-plus'
import { Save, Connection, Delete, Refresh, Reload } from '@element-plus/icons-vue'

const generalSettings = reactive({
  quarantine_enabled: true,
  auto_block_suspicious: true,
  scan_interval: 2,
  log_level: 'info',
})

const dbSettings = reactive({
  host: 'localhost',
  port: 3306,
  name: 'usb_monitor',
  user: 'usb_monitor',
  password: '',
})

const apiSettings = reactive({
  host: '0.0.0.0',
  port: 8080,
  cors_enabled: true,
})

const systemInfo = reactive({
  backend_version: '1.0.0',
  frontend_version: '1.0.0',
  database: 'MySQL 8.0',
  platform: 'Unknown',
  node_version: 'N/A',
  rust_version: 'N/A',
  uptime: 'N/A',
  memory_usage: 'N/A',
})

const clearingEvents = ref(false)
const resettingWhitelist = ref(false)
const restartingService = ref(false)

onMounted(() => {
  loadSettings()
  loadSystemInfo()
})

function loadSettings() {
  // Load from localStorage or API
  const saved = localStorage.getItem('settings')
  if (saved) {
    const parsed = JSON.parse(saved)
    Object.assign(generalSettings, parsed.general)
    Object.assign(dbSettings, parsed.db)
    Object.assign(apiSettings, parsed.api)
  }
}

function loadSystemInfo() {
  // In real app, fetch from API
  systemInfo.platform = navigator.platform
  systemInfo.node_version = '18.x (simulated)'
  systemInfo.rust_version = '1.75 (simulated)'
  systemInfo.uptime = '2h 34m (simulated)'
  systemInfo.memory_usage = '245 MB / 512 MB (simulated)'
}

function saveGeneralSettings() {
  saveSettings()
  ElMessage.success('General settings saved')
}

function saveDbSettings() {
  saveSettings()
  ElMessage.success('Database settings saved (requires service restart)')
}

function saveApiSettings() {
  saveSettings()
  ElMessage.success('API settings saved (requires service restart)')
}

function saveSettings() {
  const settings = {
    general: { ...generalSettings },
    db: { ...dbSettings },
    api: { ...apiSettings },
  }
  localStorage.setItem('settings', JSON.stringify(settings))
}

async function testDbConnection() {
  ElMessage.info('Testing database connection...')
  // In real app, call API endpoint
  await new Promise(resolve => setTimeout(resolve, 1000))
  ElMessage.success('Database connection successful!')
}

async function clearAllEvents() {
  try {
    await ElMessageBox.confirm(
      'This will permanently delete ALL event logs. This action cannot be undone.',
      'Confirm Clear All Events',
      { confirmButtonText: 'Delete All', cancelButtonText: 'Cancel', type: 'warning' }
    )
    clearingEvents.value = true
    // In real app, call API
    await new Promise(resolve => setTimeout(resolve, 1000))
    ElMessage.success('All events cleared')
  } catch {
    // Cancelled
  } finally {
    clearingEvents.value = false
  }
}

async function resetWhitelist() {
  try {
    await ElMessageBox.confirm(
      'This will remove ALL whitelist entries. This action cannot be undone.',
      'Confirm Reset Whitelist',
      { confirmButtonText: 'Reset', cancelButtonText: 'Cancel', type: 'warning' }
    )
    resettingWhitelist.value = true
    // In real app, call API
    await new Promise(resolve => setTimeout(resolve, 1000))
    ElMessage.success('Whitelist reset')
  } catch {
    // Cancelled
  } finally {
    resettingWhitelist.value = false
  }
}

async function restartService() {
  try {
    await ElMessageBox.confirm(
      'This will restart the USB monitor service. Active connections may be interrupted.',
      'Confirm Service Restart',
      { confirmButtonText: 'Restart', cancelButtonText: 'Cancel', type: 'warning' }
    )
    restartingService.value = true
    // In real app, call API
    await new Promise(resolve => setTimeout(resolve, 2000))
    ElMessage.success('Service restarted')
  } catch {
    // Cancelled
  } finally {
    restartingService.value = false
  }
}

// Import ElMessageBox
import { ElMessageBox } from 'element-plus'
</script>

<style lang="scss" scoped>
.settings-view {
  .page-header {
    margin-bottom: 20px;
    h2 { margin: 0; font-size: 20px; font-weight: 500; }
  }
  
  .settings-form {
    .el-form-item__label {
      font-weight: 500;
    }
  }
  
  .danger-zone {
    display: flex;
    flex-wrap: wrap;
    gap: 12px;
    padding: 8px 0;
  }
  
  h3 {
    margin: 0 0 16px;
    font-size: 16px;
    font-weight: 600;
    color: #303133;
  }
}
</style>