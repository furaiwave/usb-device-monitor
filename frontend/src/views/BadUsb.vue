<template>
  <div class="badusb-view">
    <div class="page-header">
      <el-button type="primary" :loading="loading" @click="refreshDetections">
        <el-icon><Refresh /></el-icon>
        Refresh
      </el-button>
    </div>

    <!-- Summary Cards -->
    <el-row :gutter="20">
      <el-col v-for="card in cards" :key="card.label" :xs="24" :sm="12" :lg="6" class="mb-4">
        <el-card class="summary-card">
          <div class="summary-content">
            <div class="summary-icon" :class="card.tone"><el-icon><component :is="card.icon" /></el-icon></div>
            <div class="summary-info">
              <p class="summary-label">{{ card.label }}</p>
              <p class="summary-value">{{ card.value }}</p>
            </div>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <!-- Filters -->
    <el-card class="mb-4">
      <el-form :inline="true" :model="filters" class="filter-form" @submit.prevent>
        <el-form-item label="Event ID">
          <el-input v-model="filters.event_id" placeholder="Event UUID" style="width: 250px" clearable />
        </el-form-item>
        <el-form-item label="Detection Type">
          <el-select v-model="filters.detection_type" placeholder="All" style="width: 200px" clearable>
            <el-option v-for="(type, key) in DETECTION_TYPES" :key="key" :label="type.label" :value="key" />
          </el-select>
        </el-form-item>
        <el-form-item label="Date From">
          <el-date-picker v-model="filters.date_from" type="datetime" placeholder="From" style="width: 180px" />
        </el-form-item>
        <el-form-item label="Date To">
          <el-date-picker v-model="filters.date_to" type="datetime" placeholder="To" style="width: 180px" />
        </el-form-item>
        <el-form-item>
          <el-button @click="clearFilters">Clear</el-button>
        </el-form-item>
      </el-form>
    </el-card>

    <!-- Detections Table -->
    <el-card>
      <el-table :data="filteredDetections" border stripe style="width: 100%" v-loading="loading" row-key="id" empty-text="No BadUSB detections found">
        <el-table-column label="Time" width="180">
          <template #default="scope">{{ formatDateTime(scope.row.created_at) }}</template>
        </el-table-column>
        <el-table-column prop="event_id" label="Event ID" width="130" show-overflow-tooltip />
        <el-table-column label="Detection Type" width="190">
          <template #default="scope">
            <el-tag :type="DETECTION_TYPES[detectionType(scope.row)].tag" effect="dark">
              {{ DETECTION_TYPES[detectionType(scope.row)].label }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column label="Expected vs Actual" min-width="260">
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
        <el-table-column prop="description" label="Description" min-width="220" show-overflow-tooltip />
        <el-table-column label="Actions" width="120" :fixed="narrow ? false : 'right'">
          <template #default="scope">
            <el-button size="small" type="primary" link @click="viewEvent(scope.row.event_id)">View Event</el-button>
          </template>
        </el-table-column>
      </el-table>
    </el-card>
  </div>
</template>

<script setup>
import { useNarrowScreen } from '@/composables/useNarrowScreen'
import { ref, computed, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { Refresh, WarningFilled, Collection, Key, Cpu, ArrowRight } from '@element-plus/icons-vue'
import { badusbApi } from '@/api'
import { formatDateTime, detectionType, DETECTION_TYPES } from '@/utils/format'

const emptyFilters = () => ({ event_id: '', detection_type: '', date_from: '', date_to: '' })

const narrow = useNarrowScreen()
const router = useRouter()
const loading = ref(false)
const detections = ref([])
const filters = ref(emptyFilters())

onMounted(fetchDetections)

async function fetchDetections() {
  loading.value = true
  try {
    const response = await badusbApi.list()
    detections.value = response.data
    return true
  } catch (error) {
    detections.value = []
    ElMessage.error(error.message)
    return false
  } finally {
    loading.value = false
  }
}

const filteredDetections = computed(() => detections.value.filter((d) => {
  const { event_id, detection_type, date_from, date_to } = filters.value
  if (event_id && !d.event_id.includes(event_id.trim().toLowerCase())) return false
  if (detection_type && detectionType(d) !== detection_type) return false
  if (date_from && new Date(d.created_at) < date_from) return false
  if (date_to && new Date(d.created_at) > date_to) return false
  return true
}))

function count(...types) {
  return detections.value.filter((d) => types.includes(detectionType(d))).length
}

const cards = computed(() => [
  { label: 'Total Detections', value: detections.value.length, icon: WarningFilled, tone: 'danger' },
  { label: 'Class Mismatch', value: count('class_mismatch'), icon: Collection, tone: 'warning' },
  { label: 'Keyboard Spoofing', value: count('hid_spoof', 'vendor_hid', 'multi_keyboard'), icon: Key, tone: 'info' },
  { label: 'Interface Anomalies', value: count('unexpected_interface', 'too_many_interfaces', 'other'), icon: Cpu, tone: 'success' },
])

function clearFilters() {
  filters.value = emptyFilters()
}

async function refreshDetections() {
  if (await fetchDetections()) {
    ElMessage.success('Detections refreshed')
  }
}

function viewEvent(eventId) {
  router.push({ path: '/events', query: { event: eventId } })
}
</script>

<style lang="scss" scoped>
.badusb-view {
  .page-header {
    display: flex;
    justify-content: flex-end;
    margin-bottom: 16px;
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
        &.success { background: #f0f9eb; color: #67C23A; }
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
    gap: 0 16px;
    align-items: flex-end;

    .el-form-item {
      margin-right: 0;
    }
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

}
</style>