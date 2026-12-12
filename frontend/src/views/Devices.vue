<template>
  <div class="devices-view">
    <div class="page-header">
      <h2>Connected USB Devices</h2>
      <el-button type="primary" @click="refreshDevices">
        <el-icon><Refresh /></el-icon>
        Refresh
      </el-button>
    </div>

    <el-card>
      <el-table :data="devices" border stripe style="width: 100%" v-loading="loading">
        <el-table-column type="selection" width="55" />
        <el-table-column prop="vid" label="VID" width="80" />
        <el-table-column prop="pid" label="PID" width="80" />
        <el-table-column prop="serial_number" label="Serial Number" min-width="150" />
        <el-table-column prop="product" label="Product" min-width="200" />
        <el-table-column prop="manufacturer" label="Manufacturer" min-width="150" />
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
        <el-table-column label="Status" width="120">
          <template #default="scope">
            <el-tag :type="getStatusType(scope.row)">
              {{ getStatusText(scope.row) }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column label="Actions" width="150" fixed="right">
          <template #default="scope">
            <el-dropdown size="small">
              <el-button link type="primary">Action</el-button>
              <template #dropdown>
                <el-dropdown-menu>
                  <el-dropdown-item @click="approveDevice(scope.row)">
                    <el-icon><Check /></el-icon> Approve
                  </el-dropdown-item>
                  <el-dropdown-item @click="blockDevice(scope.row)" divided>
                    <el-icon><Close /></el-icon> Block
                  </el-dropdown-item>
                  <el-dropdown-item @click="addToWhitelist(scope.row)" divided>
                    <el-icon><Plus /></el-icon> Add to Whitelist
                  </el-dropdown-item>
                </el-dropdown-menu>
              </template>
            </el-dropdown>
          </template>
        </el-table-column>
      </el-table>
      
      <div class="table-footer" v-if="devices.length === 0">
        <el-empty description="No USB devices currently connected" />
      </div>
    </el-card>
  </div>
</template>

<script setup>
import { onMounted, ref, computed } from 'vue'
import { ElMessage } from 'element-plus'
import { Refresh, Check, Close, Plus } from '@element-plus/icons-vue'
import { useQuarantineStore } from '@/stores/quarantine'

const quarantineStore = useQuarantineStore()
const loading = ref(false)
const devices = ref([])

onMounted(() => {
  fetchDevices()
})

async function fetchDevices() {
  loading.value = true
  try {
    // In real app, this would call an API endpoint
    // For now, simulate with mock data
    await new Promise(resolve => setTimeout(resolve, 500))
    devices.value = generateMockDevices()
  } catch (error) {
    console.error('Failed to fetch devices:', error)
    ElMessage.error('Failed to load devices')
  } finally {
    loading.value = false
  }
}

function generateMockDevices() {
  return [
    {
      vid: '046D',
      pid: 'C52B',
      serial_number: '1234567890',
      product: 'Logitech USB Receiver',
      manufacturer: 'Logitech',
      device_class: 0x00,
      interfaces: [
        { interface_number: 0, interface_class: 0x03, interface_subclass: 0x01, interface_protocol: 0x01 },
        { interface_number: 1, interface_class: 0x03, interface_subclass: 0x01, interface_protocol: 0x02 },
      ],
      whitelisted: true,
      quarantined: false,
    },
    {
      vid: '0781',
      pid: '5581',
      serial_number: 'AA0123456789',
      product: 'SanDisk Ultra Fit',
      manufacturer: 'SanDisk',
      device_class: 0x00,
      interfaces: [
        { interface_number: 0, interface_class: 0x08, interface_subclass: 0x06, interface_protocol: 0x50 },
      ],
      whitelisted: false,
      quarantined: true,
    },
    {
      vid: '1050',
      pid: '0407',
      serial_number: 'YK00123456',
      product: 'YubiKey 5 NFC',
      manufacturer: 'Yubico',
      device_class: 0x00,
      interfaces: [
        { interface_number: 0, interface_class: 0x03, interface_subclass: 0x00, interface_protocol: 0x00 },
        { interface_number: 1, interface_class: 0x0B, interface_subclass: 0x00, interface_protocol: 0x00 },
      ],
      whitelisted: true,
      quarantined: false,
    },
  ]
}

function refreshDevices() {
  fetchDevices()
  ElMessage.success('Device list refreshed')
}

function getStatusType(device) {
  if (device.whitelisted) return 'success'
  if (device.quarantined) return 'warning'
  return 'danger'
}

function getStatusText(device) {
  if (device.whitelisted) return 'Allowed'
  if (device.quarantined) return 'Quarantined'
  return 'Blocked'
}

async function approveDevice(device) {
  // In real app, this would call the quarantine API
  ElMessage.success(`Approved ${device.product}`)
  device.quarantined = false
  device.whitelisted = true
}

async function blockDevice(device) {
  ElMessage.warning(`Blocked ${device.product}`)
  device.quarantined = false
  device.blocked = true
}

async function addToWhitelist(device) {
  ElMessage.success(`Added ${device.product} to whitelist`)
  device.whitelisted = true
  device.quarantined = false
}

function formatClass(classCode) {
  const classes = {
    0x00: 'Interface',
    0x01: 'Audio',
    0x02: 'Comm',
    0x03: 'HID',
    0x05: 'Physical',
    0x06: 'Image',
    0x07: 'Printer',
    0x08: 'Mass Storage',
    0x09: 'Hub',
    0x0A: 'CDC Data',
    0x0B: 'Smart Card',
    0x0E: 'Video',
    0xEF: 'Misc',
    0xFF: 'Vendor',
  }
  return classes[classCode] || `0x${classCode.toString(16).toUpperCase().padStart(2, '0')}`
}

function formatSubclass(classCode, subclassCode) {
  if (classCode === 0x03) { // HID
    return subclassCode === 0x01 ? 'Boot' : 'No Subclass'
  }
  if (classCode === 0x08) { // Mass Storage
    const subclasses = { 0x01: 'RBC', 0x02: 'SFF-8020i', 0x03: 'QIC-157', 0x04: 'UFI', 0x05: 'SFF-8070i', 0x06: 'SCSI' }
    return subclasses[subclassCode] || `0x${subclassCode.toString(16).toUpperCase().padStart(2, '0')}`
  }
  return `0x${subclassCode.toString(16).toUpperCase().padStart(2, '0')}`
}
</script>

<style lang="scss" scoped>
.devices-view {
  .page-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 20px;
    
    h2 { margin: 0; font-size: 20px; font-weight: 500; }
  }
  
  .interfaces-list {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    
    .interface-tag {
      font-size: 11px;
    }
  }
  
  .table-footer {
    padding: 40px 0;
    text-align: center;
  }
}
</style>