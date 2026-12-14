<template>
  <div class="devices-view">
    <div class="page-header">
      <el-button type="primary" :loading="loading" @click="refreshDevices">
        <el-icon><Refresh /></el-icon>
        Refresh
      </el-button>
    </div>

    <el-alert v-if="errorText" :title="errorText" type="error" show-icon :closable="false" class="mb-4" />

    <el-card>
      <el-table :data="devices" border stripe style="width: 100%" v-loading="loading" row-key="id" empty-text="No USB devices currently connected">
        <el-table-column prop="vid" label="VID" width="80" />
        <el-table-column prop="pid" label="PID" width="80" />
        <el-table-column label="Serial Number" min-width="150">
          <template #default="scope">{{ scope.row.serial_number || '-' }}</template>
        </el-table-column>
        <el-table-column label="Product" min-width="200">
          <template #default="scope">{{ scope.row.product || '-' }}</template>
        </el-table-column>
        <el-table-column label="Manufacturer" min-width="150">
          <template #default="scope">{{ scope.row.manufacturer || '-' }}</template>
        </el-table-column>
        <el-table-column label="Device Class" width="130">
          <template #default="scope">
            <el-tag size="small">{{ formatClass(scope.row.device_class) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="Interfaces" min-width="250">
          <template #default="scope">
            <div class="interfaces-list">
              <el-tag
                v-for="iface in scope.row.interfaces"
                :key="iface.interface_number"
                size="small"
                effect="plain"
                class="interface-tag"
              >
                IF{{ iface.interface_number }}: {{ formatClass(iface.interface_class) }} / {{ formatSubclass(iface.interface_class, iface.interface_subclass) }}
              </el-tag>
            </div>
          </template>
        </el-table-column>
        <el-table-column label="Status" width="130">
          <template #default="scope">
            <el-tag :type="STATUSES[scope.row.status].tag">{{ STATUSES[scope.row.status].label }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="Actions" width="120" :fixed="narrow ? false : 'right'">
          <template #default="scope">
            <el-dropdown v-if="scope.row.status === 'quarantined'" trigger="click" @command="(action) => handleDecision(scope.row, action)">
              <el-button link type="primary">Decide</el-button>
              <template #dropdown>
                <el-dropdown-menu>
                  <el-dropdown-item command="approve"><el-icon><Check /></el-icon> Approve</el-dropdown-item>
                  <el-dropdown-item command="block" divided><el-icon><Close /></el-icon> Block</el-dropdown-item>
                  <el-dropdown-item command="whitelist" divided><el-icon><Plus /></el-icon> Add to Whitelist</el-dropdown-item>
                </el-dropdown-menu>
              </template>
            </el-dropdown>
            <span v-else>-</span>
          </template>
        </el-table-column>
      </el-table>
    </el-card>
  </div>
</template>

<script setup>
import { useNarrowScreen } from '@/composables/useNarrowScreen'
import { onMounted, onUnmounted, ref } from 'vue'
import { Refresh, Check, Close, Plus } from '@element-plus/icons-vue'
import { devicesApi } from '@/api'
import { useDecision } from '@/composables/useDecision'
import { formatClass, formatSubclass } from '@/utils/format'

const STATUSES = {
  allowed: { label: 'Allowed', tag: 'success' },
  approved: { label: 'Approved', tag: 'success' },
  quarantined: { label: 'Quarantined', tag: 'warning' },
  blocked: { label: 'Blocked', tag: 'danger' },
}

const narrow = useNarrowScreen()
const decide = useDecision()
const loading = ref(false)
const devices = ref([])
const errorText = ref('')
let refreshTimer = null

async function fetchDevices() {
  try {
    const response = await devicesApi.list()
    devices.value = response.data
    errorText.value = ''
  } catch (error) {
    devices.value = []
    errorText.value = error.message
  }
}

async function refreshDevices() {
  loading.value = true
  await fetchDevices()
  loading.value = false
}

async function handleDecision(device, action) {
  if (await decide(device.event_id, action)) {
    await fetchDevices()
  }
}

onMounted(() => {
  refreshDevices()
  refreshTimer = setInterval(fetchDevices, 5000)
})

onUnmounted(() => clearInterval(refreshTimer))
</script>

<style lang="scss" scoped>
.devices-view {
  .page-header {
    display: flex;
    justify-content: flex-end;
    margin-bottom: 16px;
  }

  .interfaces-list {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;

    .interface-tag {
      font-size: 11px;
    }
  }
}
</style>
