<template>
  <div class="events-view">
    <div class="page-header">
      <h2>Event Log</h2>
      <el-button type="primary" @click="refreshEvents">
        <el-icon><Refresh /></el-icon>
        Refresh
      </el-button>
    </div>

    <!-- Filters -->
    <el-card class="mb-4">
      <el-form :inline="true" :model="filters" class="filter-form">
        <el-form-item label="Event Type">
          <el-select v-model="filters.event_type" placeholder="All" style="width: 150px" clearable>
            <el-option v-for="type in eventTypes" :key="type" :label="type" :value="type" />
          </el-select>
        </el-form-item>
        <el-form-item label="VID">
          <el-input v-model="filters.vid" placeholder="VID" style="width: 100px" clearable />
        </el-form-item>
        <el-form-item label="PID">
          <el-input v-model="filters.pid" placeholder="PID" style="width: 100px" clearable />
        </el-form-item>
        <el-form-item label="Serial Number">
          <el-input v-model="filters.serial_number" placeholder="Serial" style="width: 180px" clearable />
        </el-form-item>
        <el-form-item label="User">
          <el-input v-model="filters.user_name" placeholder="User" style="width: 150px" clearable />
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

    <!-- Events Table -->
    <el-card>
      <el-table :data="events" border stripe style="width: 100%" v-loading="loading" row-key="id">
        <el-table-column prop="created_at" label="Time" width="180">
          <template #default="scope">
            {{ formatDateTime(scope.row.created_at) }}
          </template>
        </el-table-column>
        <el-table-column prop="event_type" label="Type" width="130">
          <template #default="scope">
            <el-tag :type="getEventTypeTag(scope.row.event_type)" effect="dark">
              {{ scope.row.event_type }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="vid" label="VID" width="70" />
        <el-table-column prop="pid" label="PID" width="70" />
        <el-table-column prop="serial_number" label="Serial Number" min-width="150" />
        <el-table-column prop="product" label="Product" min-width="180" />
        <el-table-column prop="manufacturer" label="Manufacturer" min-width="150" />
        <el-table-column label="Device Class" width="120">
          <template #default="scope">
            <span class="class-badge">{{ scope.row.device_class || '-' }}</span>
          </template>
        </el-table-column>
        <el-table-column prop="action_taken" label="Action Taken" width="130" />
        <el-table-column prop="user_name" label="User" width="120" />
        <el-table-column prop="computer_name" label="Computer" width="150" />
        <el-table-column label="Details" min-width="200">
          <template #default="scope">
            <el-tooltip :content="scope.row.details || 'No details'" placement="top">
              <span class="details-text">{{ scope.row.details || '-' }}</span>
            </el-tooltip>
          </template>
        </el-table-column>
        <el-table-column label="Actions" width="180" fixed="right">
          <template #default="scope">
            <el-button-group size="small">
              <el-button 
                type="primary" 
                link 
                @click="viewEventDetails(scope.row)"
              >
                Details
              </el-button>
              <el-dropdown v-if="scope.row.event_type === 'quarantined'">
                <el-button type="success" link>Actions</el-button>
                <template #dropdown>
                  <el-dropdown-menu>
                    <el-dropdown-item @click="handleQuarantineAction(scope.row, 'approve')">
                      <el-icon><Check /></el-icon> Approve
                    </el-dropdown-item>
                    <el-dropdown-item @click="handleQuarantineAction(scope.row, 'block')" divided>
                      <el-icon><Close /></el-icon> Block
                    </el-dropdown-item>
                    <el-dropdown-item @click="handleQuarantineAction(scope.row, 'whitelist')" divided>
                      <el-icon><Plus /></el-icon> Add to Whitelist
                    </el-dropdown-item>
                  </el-dropdown-menu>
                </template>
              </el-dropdown>
            </el-button-group>
          </template>
        </el-table-column>
      </el-table>

      <!-- Pagination -->
      <div class="pagination-container" v-if="total > 0">
        <el-pagination
          v-model:current-page="currentPage"
          :page-size="pageSize"
          :total="total"
          layout="total, sizes, prev, pager, next, jumper"
          :page-sizes="[20, 50, 100, 200]"
          @size-change="handleSizeChange"
          @current-change="handleCurrentChange"
        />
      </div>

      <div class="empty-state" v-if="events.length === 0 && !loading">
        <el-empty description="No events found" />
      </div>
    </el-card>

    <!-- Event Details Dialog -->
    <el-dialog v-model="detailDialogVisible" :title="detailEvent ? 'Event Details' : ''" width="800px" destroy-on-close>
      <div v-if="detailEvent" class="event-detail">
        <div class="detail-section">
          <h4>Basic Information</h4>
          <el-descriptions :column="2" border>
            <el-descriptions-item label="Event ID">{{ detailEvent.id }}</el-descriptions-item>
            <el-descriptions-item label="Time">{{ formatDateTime(detailEvent.created_at) }}</el-descriptions-item>
            <el-descriptions-item label="Event Type"><el-tag :type="getEventTypeTag(detailEvent.event_type)">{{ detailEvent.event_type }}</el-tag></el-descriptions-item>
            <el-descriptions-item label="Action Taken">{{ detailEvent.action_taken || '-' }}</el-descriptions-item>
            <el-descriptions-item label="VID">{{ detailEvent.vid }}</el-descriptions-item>
            <el-descriptions-item label="PID">{{ detailEvent.pid }}</el-descriptions-item>
            <el-descriptions-item label="Serial Number">{{ detailEvent.serial_number || '-' }}</el-descriptions-item>
            <el-descriptions-item label="Product">{{ detailEvent.product || '-' }}</el-descriptions-item>
            <el-descriptions-item label="Manufacturer">{{ detailEvent.manufacturer || '-' }}</el-descriptions-item>
            <el-descriptions-item label="Device Class">{{ detailEvent.device_class || '-' }}</el-descriptions-item>
            <el-descriptions-item label="Device Subclass">{{ detailEvent.device_subclass || '-' }}</el-descriptions-item>
            <el-descriptions-item label="Device Protocol">{{ detailEvent.device_protocol || '-' }}</el-descriptions-item>
            <el-descriptions-item label="User">{{ detailEvent.user_name || '-' }}</el-descriptions-item>
            <el-descriptions-item label="Computer">{{ detailEvent.computer_name || '-' }}</el-descriptions-item>
          </el-descriptions>
        </div>

        <div class="detail-section" v-if="detailEvent.interfaces_json">
          <h4>USB Interfaces</h4>
          <el-table :data="parseInterfaces(detailEvent.interfaces_json)" border stripe style="width: 100%">
            <el-table-column prop="interface_number" label="IF #" width="60" />
            <el-table-column prop="interface_class" label="Class" width="120">
              <template #default="scope">{{ formatClass(scope.row.interface_class) }}</template>
            </el-table-column>
            <el-table-column prop="interface_subclass" label="Subclass" width="120">
              <template #default="scope">{{ formatSubclass(scope.row.interface_class, scope.row.interface_subclass) }}</template>
            </el-table-column>
            <el-table-column prop="interface_protocol" label="Protocol" width="100" />
            <el-table-column label="Endpoints" min-width="200">
              <template #default="scope">
                <span v-if="scope.row.endpoints?.length">
                  <el-tag v-for="ep in scope.row.endpoints" :key="ep.address" size="small">
                    EP 0x{{ ep.address.toString(16).toUpperCase() }} ({{ ep.attributes }})
                  </el-tag>
                </span>
                <span v-else>-</span>
              </template>
            </el-table-column>
          </el-table>
        </div>

        <div class="detail-section" v-if="detailEvent.details">
          <h4>Details</h4>
          <pre class="details-pre">{{ detailEvent.details }}</pre>
        </div>

        <div class="detail-section" v-if="detailEvent.event_type === 'suspicious'">
          <h4>BadUSB Detections</h4>
          <el-button type="primary" size="small" @click="loadBadUsbDetections(detailEvent.id)">
            <el-icon><Warning /></el-icon> View BadUSB Analysis
          </el-button>
        </div>
      </div>
      <template #footer>
        <el-button @click="detailDialogVisible = false">Close</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup>
import { ref, computed, onMounted } from 'vue'
import { ElMessage } from 'element-plus'
import { Refresh, Search, Warning, Check, Close, Plus } from '@element-plus/icons-vue'
import { useEventsStore } from '@/stores/events'
import { useQuarantineStore } from '@/stores/quarantine'
import { useBadUsbStore } from '@/stores/badusb'
import { badusbApi } from '@/api'

const eventsStore = useEventsStore()
const quarantineStore = useQuarantineStore()
const badusbStore = useBadUsbStore()

const loading = computed(() => eventsStore.loading)
const events = computed(() => eventsStore.events)
const total = computed(() => eventsStore.total)
const filters = computed(() => eventsStore.filters)
const currentPage = computed(() => eventsStore.currentPage)
const pageSize = computed(() => eventsStore.filters.limit)

const detailDialogVisible = ref(false)
const detailEvent = ref(null)

const eventTypes = [
  'connected', 'disconnected', 'blocked', 
  'quarantined', 'approved', 'whitelisted', 'suspicious'
]

onMounted(async () => {
  await eventsStore.refresh()
})

function applyFilters() {
  eventsStore.setFilter('event_type', filters.value.event_type)
  eventsStore.setFilter('vid', filters.value.vid)
  eventsStore.setFilter('pid', filters.value.pid)
  eventsStore.setFilter('serial_number', filters.value.serial_number)
  eventsStore.setFilter('user_name', filters.value.user_name)
  eventsStore.setFilter('date_from', filters.value.date_from)
  eventsStore.setFilter('date_to', filters.value.date_to)
  eventsStore.fetchEvents()
}

function clearFilters() {
  eventsStore.clearFilters()
  eventsStore.fetchEvents()
}

function handleSizeChange(size) {
  eventsStore.filters.limit = size
  eventsStore.filters.offset = 0
  eventsStore.fetchEvents()
}

function handleCurrentChange(page) {
  eventsStore.setPage(page)
  eventsStore.fetchEvents()
}

function refreshEvents() {
  eventsStore.fetchEvents()
  ElMessage.success('Events refreshed')
}

function formatDateTime(dateStr) {
  if (!dateStr) return '-'
  const date = new Date(dateStr)
  return date.toLocaleString()
}

function getEventTypeTag(type) {
  const tags = {
    connected: 'success',
    disconnected: 'info',
    blocked: 'danger',
    quarantined: 'warning',
    approved: 'success',
    whitelisted: 'success',
    suspicious: 'danger',
  }
  return tags[type] || 'info'
}

function formatClass(classCode) {
  const classes = {
    '0x00': 'Interface', '0x01': 'Audio', '0x02': 'Comm', '0x03': 'HID',
    '0x05': 'Physical', '0x06': 'Image', '0x07': 'Printer', '0x08': 'Mass Storage',
    '0x09': 'Hub', '0x0a': 'CDC Data', '0x0b': 'Smart Card', '0x0e': 'Video',
    '0xef': 'Misc', '0xff': 'Vendor',
  }
  return classes[String(classCode).toLowerCase()] || classCode
}

function formatSubclass(classCode, subclassCode) {
  if (classCode === '0x03' || classCode === 3) { // HID
    return subclassCode === '0x01' || subclassCode === 1 ? 'Boot' : 'No Subclass'
  }
  if (classCode === '0x08' || classCode === 8) { // Mass Storage
    const subclasses = { '0x01': 'RBC', '0x02': 'SFF-8020i', '0x03': 'QIC-157', '0x04': 'UFI', '0x05': 'SFF-8070i', '0x06': 'SCSI' }
    return subclasses[subclassCode] || subclassCode
  }
  return subclassCode
}

function parseInterfaces(json) {
  try {
    return JSON.parse(JSON.stringify(json))
  } catch {
    return []
  }
}

function viewEventDetails(event) {
  detailEvent.value = event
  detailDialogVisible.value = true
}

async function handleQuarantineAction(event, action) {
  const decidedBy = 'admin' // In real app, get from auth context
  const reason = await promptReason(action)
  if (reason === null) return

  let success = false
  switch (action) {
    case 'approve':
      success = await quarantineStore.approve(event.id, decidedBy, reason)
      break
    case 'block':
      success = await quarantineStore.block(event.id, decidedBy, reason)
      break
    case 'whitelist':
      success = await quarantineStore.whitelist(event.id, decidedBy, reason)
      break
  }

  if (success) {
    eventsStore.fetchEvents()
  }
}

function promptReason(action) {
  return new Promise((resolve) => {
    ElMessageBox.prompt(`Enter reason for ${action}:`, `Confirm ${action}`, {
      confirmButtonText: 'OK',
      cancelButtonText: 'Cancel',
      inputPattern: /.+/,
      inputErrorMessage: 'Reason is required',
    }).then(({ value }) => resolve(value)).catch(() => resolve(null))
  })
}

async function loadBadUsbDetections(eventId) {
  try {
    const response = await badusbApi.getDetections(eventId)
    if (response.success) {
      badusbStore.detections = response.data
      badusbStore.selectedEventId = eventId
      // Navigate to BadUSB view or show in dialog
      ElMessage.info(`${response.data.length} detection(s) found`)
    }
  } catch (error) {
    console.error('Failed to load BadUSB detections:', error)
    ElMessage.error('Failed to load detections')
  }
}

// Import ElMessageBox
import { ElMessageBox } from 'element-plus'
</script>

<style lang="scss" scoped>
.events-view {
  .page-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 20px;
    
    h2 { margin: 0; font-size: 20px; font-weight: 500; }
  }
  
  .filter-form {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    align-items: flex-end;
  }
  
  .class-badge {
    display: inline-block;
    padding: 2px 8px;
    background: #f0f2f5;
    border-radius: 4px;
    font-size: 12px;
    font-family: monospace;
  }
  
  .details-text {
    max-width: 300px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    display: block;
  }
  
  .details-pre {
    background: #f5f7fa;
    padding: 12px;
    border-radius: 6px;
    font-size: 13px;
    max-height: 200px;
    overflow: auto;
    margin: 0;
  }
  
  .detail-section {
    margin-bottom: 24px;
    
    h4 {
      margin: 0 0 12px;
      font-size: 14px;
      font-weight: 600;
      color: #303133;
      padding-bottom: 8px;
      border-bottom: 1px solid #ebeef5;
    }
  }
  
  .pagination-container {
    padding: 16px 0;
    display: flex;
    justify-content: center;
  }
  
  .empty-state {
    padding: 60px 0;
    text-align: center;
  }
}
</style>