<template>
  <div class="events-view">
    <div class="page-header">
      <el-button type="primary" @click="refreshEvents">
        <el-icon><Refresh /></el-icon>
        Refresh
      </el-button>
    </div>

    <!-- Filters -->
    <el-card class="mb-4">
      <el-form :inline="true" :model="filters" class="filter-form" @submit.prevent="applyFilters" @keyup.enter="applyFilters">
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
      <el-table :data="events" border stripe style="width: 100%" v-loading="loading" row-key="id" empty-text="No events found">
        <el-table-column prop="created_at" label="Time" width="180">
          <template #default="scope">
            {{ formatDateTime(scope.row.created_at) }}
          </template>
        </el-table-column>
        <el-table-column prop="event_type" label="Type" width="130">
          <template #default="scope">
            <el-tag :type="eventTag(scope.row.event_type)" effect="dark">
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
            <span class="class-badge">{{ formatClass(scope.row.device_class) }}</span>
          </template>
        </el-table-column>
        <el-table-column prop="action_taken" label="Action Taken" width="130" />
        <el-table-column prop="user_name" label="User" width="120" />
        <el-table-column prop="computer_name" label="Computer" width="150" />
        <el-table-column prop="details" label="Details" min-width="200" show-overflow-tooltip />
        <el-table-column label="Actions" width="180" :fixed="narrow ? false : 'right'">
          <template #default="scope">
            <div class="row-actions">
              <el-button type="primary" link @click="viewEventDetails(scope.row)">Details</el-button>
              <el-dropdown v-if="isPending(scope.row)" trigger="click" @command="(action) => handleDecision(scope.row, action)">
                <el-button type="success" link>Decide</el-button>
                <template #dropdown>
                  <el-dropdown-menu>
                    <el-dropdown-item command="approve"><el-icon><Check /></el-icon> Approve</el-dropdown-item>
                    <el-dropdown-item command="block" divided><el-icon><Close /></el-icon> Block</el-dropdown-item>
                    <el-dropdown-item command="whitelist" divided><el-icon><Plus /></el-icon> Add to Whitelist</el-dropdown-item>
                  </el-dropdown-menu>
                </template>
              </el-dropdown>
            </div>
          </template>
        </el-table-column>
      </el-table>

      <!-- Pagination -->
      <div class="pagination-container" v-if="total > 0">
        <el-pagination
          :current-page="currentPage"
          :page-size="pageSize"
          :total="total"
          layout="total, sizes, prev, pager, next, jumper"
          :page-sizes="[20, 50, 100, 200]"
          @size-change="handleSizeChange"
          @current-change="handleCurrentChange"
        />
      </div>
    </el-card>

    <!-- Event Details Dialog -->
    <el-dialog v-model="detailDialogVisible" title="Event Details" width="min(800px, 94vw)" destroy-on-close @closed="onDetailsClosed">
      <div v-if="detailEvent" class="event-detail">
        <div class="detail-section">
          <h4>Basic Information</h4>
          <el-descriptions :column="descriptionColumns" border>
            <el-descriptions-item label="Event ID">{{ detailEvent.id }}</el-descriptions-item>
            <el-descriptions-item label="Time">{{ formatDateTime(detailEvent.created_at) }}</el-descriptions-item>
            <el-descriptions-item label="Event Type"><el-tag :type="eventTag(detailEvent.event_type)">{{ detailEvent.event_type }}</el-tag></el-descriptions-item>
            <el-descriptions-item label="Action Taken">{{ detailEvent.action_taken || '-' }}</el-descriptions-item>
            <el-descriptions-item label="VID">{{ detailEvent.vid }}</el-descriptions-item>
            <el-descriptions-item label="PID">{{ detailEvent.pid }}</el-descriptions-item>
            <el-descriptions-item label="Serial Number">{{ detailEvent.serial_number || '-' }}</el-descriptions-item>
            <el-descriptions-item label="Product">{{ detailEvent.product || '-' }}</el-descriptions-item>
            <el-descriptions-item label="Manufacturer">{{ detailEvent.manufacturer || '-' }}</el-descriptions-item>
            <el-descriptions-item label="Device Class">{{ formatClass(detailEvent.device_class) }} ({{ detailEvent.device_class || '-' }})</el-descriptions-item>
            <el-descriptions-item label="Device Subclass">{{ detailEvent.device_subclass || '-' }}</el-descriptions-item>
            <el-descriptions-item label="Device Protocol">{{ detailEvent.device_protocol || '-' }}</el-descriptions-item>
            <el-descriptions-item label="User">{{ detailEvent.user_name || '-' }}</el-descriptions-item>
            <el-descriptions-item label="Computer">{{ detailEvent.computer_name || '-' }}</el-descriptions-item>
          </el-descriptions>
        </div>

        <div class="detail-section" v-if="detailEvent.interfaces_json">
          <h4>USB Interfaces</h4>
          <el-table :data="detailEvent.interfaces_json" border stripe style="width: 100%">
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
                    EP {{ formatHex(ep.address) }} ({{ TRANSFER_TYPES[ep.attributes & 3] }})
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

        <div class="detail-section" v-if="detections.length">
          <h4>BadUSB Detections</h4>
          <el-table :data="detections" border stripe style="width: 100%">
            <el-table-column prop="expected_class" label="Expected" width="140" />
            <el-table-column prop="actual_class" label="Actual" width="180" />
            <el-table-column prop="description" label="Description" min-width="240" />
          </el-table>
        </div>
      </div>
      <template #footer>
        <el-button @click="detailDialogVisible = false">Close</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup>
import { useNarrowScreen } from '@/composables/useNarrowScreen'
import { ref, computed, onMounted, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { Refresh, Search, Check, Close, Plus } from '@element-plus/icons-vue'
import { useEventsStore } from '@/stores/events'
import { useDecision } from '@/composables/useDecision'
import { badusbApi, eventsApi } from '@/api'
import {
  EVENT_TYPES as eventTypes, formatDateTime, formatClass, formatSubclass, formatHex, eventTag,
} from '@/utils/format'

const TRANSFER_TYPES = ['control', 'isochronous', 'bulk', 'interrupt']

const narrow = useNarrowScreen()
const route = useRoute()
const router = useRouter()
const eventsStore = useEventsStore()
const decide = useDecision()

const loading = computed(() => eventsStore.loading)
const events = computed(() => eventsStore.events)
const total = computed(() => eventsStore.total)
const filters = computed(() => eventsStore.filters)
const currentPage = computed(() => eventsStore.currentPage)
const pageSize = computed(() => eventsStore.filters.limit)

const detailDialogVisible = ref(false)
const detailEvent = ref(null)
const detections = ref([])
const descriptionColumns = computed(() => (narrow.value ? 1 : 2))

onMounted(async () => {
  await eventsStore.fetchEvents()
  openFromQuery()
})

// The BadUSB page links here with ?event=<id>
watch(() => route.query.event, openFromQuery)

async function openFromQuery() {
  const id = route.query.event
  if (!id) return
  try {
    const response = await eventsApi.get(id)
    await viewEventDetails(response.data)
  } catch (error) {
    ElMessage.error(error.message)
  }
}

function onDetailsClosed() {
  if (route.query.event) router.replace({ query: {} })
}

function applyFilters() {
  eventsStore.filters.offset = 0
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

async function refreshEvents() {
  if (await eventsStore.fetchEvents()) {
    ElMessage.success('Events refreshed')
  }
}

function isPending(event) {
  return event.event_type === 'quarantined' && event.action_taken === 'quarantined'
}

async function viewEventDetails(event) {
  detailEvent.value = event
  detections.value = []
  detailDialogVisible.value = true
  try {
    const response = await badusbApi.getDetections(event.id)
    if (detailEvent.value.id === event.id) detections.value = response.data
  } catch (error) {
    ElMessage.error(error.message)
  }
}

async function handleDecision(event, action) {
  if (await decide(event.id, action)) {
    eventsStore.fetchEvents()
  }
}
</script>

<style lang="scss" scoped>
.events-view {
  .page-header {
    display: flex;
    justify-content: flex-end;
    margin-bottom: 16px;
  }
  
  .filter-form {
    display: flex;
    flex-wrap: wrap;
    gap: 0 16px;
    align-items: flex-end;

    .el-form-item {
      margin-right: 0;
    }
  }

  .row-actions {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  
  .class-badge {
    display: inline-block;
    padding: 2px 8px;
    background: #f0f2f5;
    border-radius: 4px;
    font-size: 12px;
    font-family: monospace;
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
    flex-wrap: wrap;
  }
}
</style>