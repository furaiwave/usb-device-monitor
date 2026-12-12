<template>
  <div class="badusb-view">
    <div class="page-header">
      <h2>BadUSB Detections</h2>
      <el-button type="primary" @click="refreshDetections">
        <el-icon><Refresh /></el-icon>
        Refresh
      </el-button>
    </div>

    <!-- Summary Cards -->
    <el-row :gutter="20" class="mb-4">
      <el-col :xs="24" :sm="12" :lg="6">
        <el-card class="summary-card">
          <div class="summary-content">
            <div class="summary-icon danger"><el-icon><WarningFilled /></el-icon></div>
            <div class="summary-info">
              <p class="summary-label">Total Detections</p>
              <p class="summary-value">{{ totalDetections }}</p>
            </div>
          </div>
        </el-card>
      </el-col>
      <el-col :xs="24" :sm="12" :lg="6">
        <el-card class="summary-card">
          <div class="summary-content">
            <div class="summary-icon warning"><el-icon><Collection /></el-icon></div>
            <div class="summary-info">
              <p class="summary-label">Class Mismatch</p>
              <p class="summary-value">{{ classMismatchCount }}</p>
            </div>
          </div>
        </el-card>
      </el-col>
      <el-col :xs="24" :sm="12" :lg="6">
        <el-card class="summary-card">
          <div class="summary-content">
            <div class="summary-icon info"><el-icon><Keyboard /></el-icon></div>
            <div class="summary-info">
              <p class="summary-label">HID Keyboard Spoof</p>
              <p class="summary-value">{{ hidKeyboardCount }}</p>
            </div>
          </div>
        </el-card>
      </el-col>
      <el-col :xs="24" :sm="12" :lg="6">
        <el-card class="summary-card">
          <div class="summary-content">
            <div class="summary-icon"><el-icon><Cpu /></el-icon></div>
            <div class="summary-info">
              <p class="summary-label">Multi-Interface</p>
              <p class="summary-value">{{ multiInterfaceCount }}</p>
            </div>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <!-- Filters -->
    <el-card class="mb-4">
      <el-form :inline="true" :model="filters" class="filter-form">
        <el-form-item label="Event ID">
          <el-input v-model="filters.event_id" placeholder="Event UUID" style="width: 250px" clearable />
        </el-form-item>
        <el-form-item label="Detection Type">
          <el-select v-model="filters.detection_type" placeholder="All" style="width: 200px" clearable>
            <el-option label="Class Mismatch" value="class_mismatch" />
            <el-option label="HID Keyboard Spoof" value="hid_keyboard_spoof" />
            <el-option label="Vendor Specific HID" value="vendor_hid" />
            <el-option label="Too Many Interfaces" value="too_many_interfaces" />
            <el-option label="Unexpected Interface" value="unexpected_interface" />
          </el-select>
        </el-form-item>
        <el-form-item label="Date From">
          <el-date-picker v-model="filters.date_from" type="datetime" placeholder="From" style="width: 180px" />
        </el-form-item>
        <el-form-item label="Date To">
          <el-date-picker v-model="filters.date_to" type="datetime" placeholder="To" style="width: 180px" />
        </el-form-item>
        <el-form-item>
          <el-button type="primary" @click="applyFilters">
            <el-icon><Search /></el-icon>
            Filter
          </el-button>
          <el-button @click="clearFilters">
            <el-icon><Refresh /></el-icon>
            Clear
          </el-button>
        </el-form-item>
      </el-form>
    </el-card>

    <!-- Detections Table -->
    <el-card>
      <el-table :data="filteredDetections" border stripe style="width: 100%" v-loading="loading" row-key="id">
        <el-table-column prop="created_at" label="Time" width="180">
          <template #default="scope">
            {{ formatDateTime(scope.row.created_at) }}
          </template>
        </el-table-column>
        <el-table-column prop="event_id" label="Event ID" width="200" show-overflow-tooltip />
        <el-table-column label="Detection Type" width="180">
          <template #default="scope">
            <el-tag :type="getDetectionTag(scope.row)" effect="dark">
              {{ formatDetectionType(scope.row) }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column label="Expected vs Actual" min-width="250">
          <template #default="scope">
            <div class="comparison">
              <div class="expected">
                <span class="label">Expected:</span>
                <span class="value">{{ scope.row.expected_class || scope.row.expected_subclass || '-' }}</span>
              </div>
              <el-icon class="arrow"><ArrowRight /></el-icon>
              <div class="actual">
                <span class="label">Actual:</span>
                <span class="value">{{ scope.row.actual_class || scope.row.actual_subclass || '-' }}</span>
              </div>
            </div>
          </template>
        </el-table-column>
        <el-table-column prop="description" label="Description" min-width="300" show-overflow-tooltip />
        <el-table-column label="Actions" width="120" fixed="right">
          <template #default="scope">
            <el-button size="small" type="primary" link @click="viewEventDetails(scope.row.event_id)">
              View Event
            </el-button>
          </template>
        </el-table-column>
      </el-table>

      <div class="empty-state" v-if="filteredDetections.length === 0 && !loading">
        <el-empty description="No BadUSB detections found" />
      </div>
    </el-card>
  </div>
</template>

<script setup>
import { ref, computed, onMounted } from 'vue'
import { ElMessage } from 'element-plus'
import { Refresh, Search, WarningFilled, Collection, Keyboard, Cpu, ArrowRight } from '@element-plus/icons-vue'

const loading = ref(false)
const detections = ref([])
const filters = ref({
  event_id: '',
  detection_type: '',
  date_from: '',
  date_to: '',
})

onMounted(() => {
  fetchDetections()
})

async function fetchDetections() {
  loading.value = true
  try {
    // In real app, this would call an API endpoint
    await new Promise(resolve => setTimeout(resolve, 500))
    detections.value = generateMockDetections()
  } catch (error) {
    console.error('Failed to fetch detections:', error)
    ElMessage.error('Failed to load detections')
  } finally {
    loading.value = false
  }
}

function generateMockDetections() {
  const now = new Date()
  return [
    {
      id: '1',
      event_id: 'a1b2c3d4-e5f6-7890-abcd-ef1234567890',
      expected_class: 'Mass Storage',
      actual_class: 'HID (Keyboard)',
      expected_subclass: 'SCSI',
      actual_subclass: 'Boot Interface',
      description: 'Mass storage device presenting HID keyboard interface - potential BadUSB',
      created_at: new Date(now - 3600000).toISOString(),
    },
    {
      id: '2',
      event_id: 'b2c3d4e5-f6a7-8901-bcde-f23456789012',
      expected_class: 'Vendor Specific',
      actual_class: 'HID (Keyboard)',
      expected_subclass: null,
      actual_subclass: 'Boot Keyboard',
      description: 'Vendor-specific device presenting HID keyboard interface - suspicious',
      created_at: new Date(now - 7200000).toISOString(),
    },
    {
      id: '3',
      event_id: 'c3d4e5f6-a7b8-9012-cdef-345678901234',
      expected_class: 'HID',
      actual_class: 'Multiple HID Keyboards',
      expected_subclass: null,
      actual_subclass: 'Boot Keyboard',
      description: 'Device has 3 HID keyboard interfaces - potential keystroke injection',
      created_at: new Date(now - 10800000).toISOString(),
    },
    {
      id: '4',
      event_id: 'd4e5f6a7-b8c9-0123-defa-456789012345',
      expected_class: 'Mass Storage',
      actual_class: 'Mass Storage + HID',
      expected_subclass: 'SCSI',
      actual_subclass: 'Boot Interface',
      description: 'Composite device with unexpected HID interface alongside mass storage',
      created_at: new Date(now - 14400000).toISOString(),
    },
  ]
}

const filteredDetections = computed(() => {
  return detections.value.filter(d => {
    if (filters.value.event_id && !d.event_id.includes(filters.value.event_id)) return false
    if (filters.value.detection_type) {
      const type = formatDetectionType(d)
      if (!type.includes(filters.value.detection_type)) return false
    }
    if (filters.value.date_from && new Date(d.created_at) < new Date(filters.value.date_from)) return false
    if (filters.value.date_to && new Date(d.created_at) > new Date(filters.value.date_to)) return false
    return true
  })
})

const totalDetections = computed(() => detections.value.length)
const classMismatchCount = computed(() => detections.value.filter(d => d.expected_class && d.actual_class && d.expected_class !== d.actual_class).length)
const hidKeyboardCount = computed(() => detections.value.filter(d => d.description?.includes('keyboard') || d.actual_class?.includes('Keyboard')).length)
const multiInterfaceCount = computed(() => detections.value.filter(d => d.description?.includes('Multiple') || d.description?.includes('Composite')).length)

function applyFilters() {
  // Reactive filtering via computed
}

function clearFilters() {
  filters.value = { event_id: '', detection_type: '', date_from: '', date_to: '' }
}

function refreshDetections() {
  fetchDetections()
  ElMessage.success('Detections refreshed')
}

function formatDateTime(dateStr) {
  if (!dateStr) return '-'
  const date = new Date(dateStr)
  return date.toLocaleString()
}

function formatDetectionType(detection) {
  if (detection.description?.includes('Mass storage') && detection.description?.includes('HID keyboard')) {
    return 'HID Keyboard Spoof'
  }
  if (detection.description?.includes('Vendor-specific') && detection.description?.includes('HID keyboard')) {
    return 'Vendor Specific HID'
  }
  if (detection.description?.includes('Multiple HID keyboard')) {
    return 'Multi-Keyboard'
  }
  if (detection.description?.includes('Composite') || detection.description?.includes('unexpected HID')) {
    return 'Unexpected Interface'
  }
  if (detection.expected_class && detection.actual_class && detection.expected_class !== detection.actual_class) {
    return 'Class Mismatch'
  }
  return 'Other'
}

function getDetectionTag(detection) {
  const type = formatDetectionType(detection)
  const tags = {
    'HID Keyboard Spoof': 'danger',
    'Vendor Specific HID': 'danger',
    'Multi-Keyboard': 'warning',
    'Unexpected Interface': 'warning',
    'Class Mismatch': 'info',
  }
  return tags[type] || 'info'
}

function viewEventDetails(eventId) {
  ElMessage.info(`Navigate to event ${eventId}`)
  // In real app, navigate to events view with filter
}
</script>

<style lang="scss" scoped>
.badusb-view {
  .page-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 20px;
    
    h2 { margin: 0; font-size: 20px; font-weight: 500; }
  }
  
  .summary-card {
    .summary-content {
      display: flex;
      align-items: center;
      gap: 16px;
      .summary-icon {
        width: 48px;
        height: 48px;
        border-radius: 12px;
        display: flex;
        align-items: center;
        justify-content: center;
        font-size: 24px;
        &.danger { background: #fef0f0; color: #F56C6C; }
        &.warning { background: #fdf6ec; color: #E6A23C; }
        &.info { background: #eef2ff; color: #409eff; }
        &:not(.danger):not(.warning):not(.info) { background: #f0f9eb; color: #67C23A; }
      }
      .summary-info {
        .summary-label { margin: 0; font-size: 14px; color: #909399; }
        .summary-value { margin: 4px 0 0; font-size: 28px; font-weight: 600; color: #303133; }
      }
    }
  }
  
  .filter-form {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: flex-end;
  }
  
  .comparison {
    display: flex;
    align-items: center;
    gap: 8px;
    .expected, .actual {
      display: flex;
      flex-direction: column;
      gap: 2px;
      .label { font-size: 11px; color: #909399; }
      .value { font-size: 13px; font-weight: 500; color: #303133; font-family: monospace; }
    }
    .arrow { color: #c0c4cc; font-size: 14px; }
  }
  
  .empty-state {
    padding: 60px 0;
    text-align: center;
  }
}
</style>