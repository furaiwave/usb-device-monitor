<template>
  <div class="settings-view">
    <el-alert
      type="info"
      show-icon
      :closable="false"
      class="mb-4"
      title="Settings are read from the .env file when the backend starts"
      description="To change a value, edit .env and restart the backend. This page shows what the running service actually uses."
    />

    <el-alert v-if="errorText" :title="errorText" type="error" show-icon :closable="false" class="mb-4" />

    <div v-loading="loading">
      <el-card v-for="group in groups" :key="group.title" class="mb-4">
        <template #header><h3>{{ group.title }}</h3></template>
        <el-descriptions :column="1" border>
          <el-descriptions-item v-for="item in group.items" :key="item.label" :label="item.label" label-class-name="settings-label">
            <span>{{ item.value }}</span>
            <code v-if="item.variable" class="variable">{{ item.variable }}</code>
          </el-descriptions-item>
        </el-descriptions>
      </el-card>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, onMounted } from 'vue'
import { settingsApi } from '@/api'

const settings = ref(null)
const loading = ref(false)
const errorText = ref('')

onMounted(async () => {
  loading.value = true
  try {
    const response = await settingsApi.get()
    settings.value = response.data
  } catch (error) {
    errorText.value = error.message
  } finally {
    loading.value = false
  }
})

function formatUptime(seconds) {
  const hours = Math.floor(seconds / 3600)
  const minutes = Math.floor((seconds % 3600) / 60)
  return `${hours}h ${minutes}m`
}

const groups = computed(() => {
  const s = settings.value
  if (!s) return []
  const onOff = (value) => (value ? 'Enabled' : 'Disabled')
  return [
    {
      title: 'Device Control',
      items: [
        { label: 'Quarantine', value: onOff(s.quarantine_enabled), variable: 'QUARANTINE_ENABLED' },
        { label: 'Auto-block suspicious devices', value: onOff(s.auto_block_suspicious), variable: 'AUTO_BLOCK_SUSPICIOUS' },
        { label: 'Scan interval', value: `${s.scan_interval} s`, variable: 'SCAN_INTERVAL' },
        { label: 'Log level', value: s.log_level, variable: 'RUST_LOG' },
      ],
    },
    {
      title: 'Connections',
      items: [
        { label: 'API address', value: s.api_addr, variable: 'API_ADDR' },
        { label: 'Database', value: s.database, variable: 'DATABASE_URL' },
      ],
    },
    {
      title: 'System Information',
      items: [
        { label: 'Backend version', value: s.backend_version },
        { label: 'MySQL version', value: s.database_version },
        { label: 'Platform', value: s.platform },
        { label: 'Uptime', value: formatUptime(s.uptime_seconds) },
      ],
    },
  ]
})
</script>

<style lang="scss" scoped>
.settings-view {
  max-width: 900px;

  h3 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
    color: #303133;
  }

  :deep(.settings-label) {
    width: 240px;
  }

  .variable {
    float: right;
    color: #909399;
    font-size: 12px;
  }
}
</style>
