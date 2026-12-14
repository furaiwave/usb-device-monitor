<template>
  <div class="dashboard">
    <el-alert v-if="errorText" :title="errorText" type="error" show-icon :closable="false" class="mb-4" />

    <!-- Stats Cards -->
    <el-row :gutter="20">
      <el-col v-for="card in cards" :key="card.key" :xs="24" :sm="12" :lg="6" class="mb-4">
        <el-card class="stat-card">
          <div class="stat-content">
            <div class="stat-icon" :class="card.key"><el-icon><component :is="card.icon" /></el-icon></div>
            <div class="stat-info">
              <p class="stat-label">{{ card.label }}</p>
              <p class="stat-value">{{ stats[card.key] ?? '-' }}</p>
            </div>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <!-- Charts Row -->
    <el-row :gutter="20">
      <el-col :xs="24" :lg="12" class="mb-4">
        <el-card>
          <template #header><span>Events by Type (24h)</span></template>
          <div class="chart-wrapper">
            <div class="chart-container" ref="typeChartRef"></div>
            <el-empty v-if="!hasRecentActivity" class="chart-empty" description="No events in the last 24 hours" />
          </div>
        </el-card>
      </el-col>
      <el-col :xs="24" :lg="12" class="mb-4">
        <el-card>
          <template #header><span>Events Timeline (24h)</span></template>
          <div class="chart-container" ref="timelineChartRef"></div>
        </el-card>
      </el-col>
    </el-row>

    <!-- Recent Events -->
    <el-card>
      <template #header>
        <div class="card-header">
          <span>Recent Events</span>
          <el-button type="primary" size="small" @click="$router.push('/events')">View All</el-button>
        </div>
      </template>
      <el-table :data="recentEvents" border stripe style="width: 100%">
        <el-table-column label="Time" width="180">
          <template #default="scope">{{ formatDateTime(scope.row.created_at) }}</template>
        </el-table-column>
        <el-table-column label="Type" width="130">
          <template #default="scope">
            <el-tag :type="eventTag(scope.row.event_type)">{{ scope.row.event_type }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="vid" label="VID" width="80" />
        <el-table-column prop="pid" label="PID" width="80" />
        <el-table-column prop="product" label="Product" min-width="150" />
        <el-table-column prop="serial_number" label="Serial" min-width="120" />
        <el-table-column prop="action_taken" label="Action" width="140" />
        <el-table-column prop="user_name" label="User" width="120" />
        <el-table-column prop="details" label="Details" min-width="200" show-overflow-tooltip />
      </el-table>
    </el-card>
  </div>
</template>

<script setup>
import { onMounted, onUnmounted, ref, computed } from 'vue'
import * as echarts from 'echarts'
import { CircleCheck, CircleClose, Lock, WarningFilled } from '@element-plus/icons-vue'
import { eventsApi } from '@/api'
import { formatDateTime, eventTag } from '@/utils/format'

const SERIES = [
  { key: 'connected', name: 'Connected', color: '#67C23A' },
  { key: 'disconnected', name: 'Disconnected', color: '#409EFF' },
  { key: 'blocked', name: 'Blocked', color: '#F56C6C' },
  { key: 'quarantined', name: 'Quarantined', color: '#E6A23C' },
  { key: 'suspicious', name: 'Suspicious', color: '#909399' },
]

const cards = [
  { key: 'connected', label: 'Allowed Connections', icon: CircleCheck },
  { key: 'blocked', label: 'Blocked', icon: CircleClose },
  { key: 'quarantined', label: 'Quarantined', icon: Lock },
  { key: 'suspicious', label: 'Suspicious (BadUSB)', icon: WarningFilled },
]

const stats = ref({})
const recentEvents = ref([])
const timeline = ref([])
const errorText = ref('')
const typeChartRef = ref(null)
const timelineChartRef = ref(null)

let typeChart = null
let timelineChart = null
let resizeObserver = null
let refreshTimer = null

const totals = computed(() => SERIES.map((series) => ({
  ...series,
  value: timeline.value.reduce((sum, bucket) => sum + bucket[series.key], 0),
})))
const hasRecentActivity = computed(() => totals.value.some((series) => series.value > 0))

async function load() {
  try {
    const [statsResponse, eventsResponse, timelineResponse] = await Promise.all([
      eventsApi.stats(),
      eventsApi.list({ limit: 10 }),
      eventsApi.timeline(),
    ])
    stats.value = statsResponse.data
    recentEvents.value = eventsResponse.data.items
    timeline.value = timelineResponse.data
    errorText.value = ''
    updateCharts()
  } catch (error) {
    errorText.value = error.message
  }
}

function updateCharts() {
  typeChart?.setOption({
    tooltip: { trigger: 'item' },
    legend: { bottom: 0, left: 'center' },
    series: [{
      name: 'Events',
      type: 'pie',
      radius: ['40%', '65%'],
      center: ['50%', '43%'],
      itemStyle: { borderRadius: 10, borderColor: '#fff', borderWidth: 2 },
      label: { show: false },
      data: totals.value
        .filter((series) => series.value > 0)
        .map((series) => ({ value: series.value, name: series.name, itemStyle: { color: series.color } })),
    }],
  }, true)

  timelineChart?.setOption({
    tooltip: { trigger: 'axis' },
    legend: { bottom: 0 },
    grid: { left: 24, right: 32, top: 16, bottom: 56, containLabel: true },
    xAxis: {
      type: 'category',
      boundaryGap: false,
      data: timeline.value.map((bucket) =>
        new Date(bucket.start).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })),
    },
    yAxis: { type: 'value', minInterval: 1 },
    series: SERIES.map((series) => ({
      name: series.name,
      type: 'line',
      data: timeline.value.map((bucket) => bucket[series.key]),
      itemStyle: { color: series.color },
    })),
  }, true)
}

onMounted(() => {
  typeChart = echarts.init(typeChartRef.value)
  timelineChart = echarts.init(timelineChartRef.value)
  resizeObserver = new ResizeObserver(() => {
    typeChart?.resize()
    timelineChart?.resize()
  })
  resizeObserver.observe(typeChartRef.value)
  resizeObserver.observe(timelineChartRef.value)
  load()
  refreshTimer = setInterval(load, 10000)
})

onUnmounted(() => {
  clearInterval(refreshTimer)
  resizeObserver?.disconnect()
  typeChart?.dispose()
  timelineChart?.dispose()
  typeChart = timelineChart = null
})
</script>

<style lang="scss" scoped>
.dashboard {
  .stat-card {
    height: 100%;
    .stat-content {
      display: flex;
      align-items: center;
      gap: 16px;
      .stat-icon {
        width: 48px;
        height: 48px;
        flex-shrink: 0;
        border-radius: 12px;
        display: flex;
        align-items: center;
        justify-content: center;
        font-size: 24px;
        &.connected { background: #f0f9eb; color: #67C23A; }
        &.blocked { background: #fef0f0; color: #F56C6C; }
        &.quarantined { background: #fdf6ec; color: #E6A23C; }
        &.suspicious { background: #f4f4f5; color: #909399; }
      }
      .stat-info {
        .stat-label { margin: 0; font-size: 14px; color: #909399; }
        .stat-value { margin: 4px 0 0; font-size: 28px; font-weight: 600; color: #303133; }
      }
    }
  }

  .chart-wrapper {
    position: relative;
  }

  .chart-container {
    height: 300px;
    width: 100%;
  }

  .chart-empty {
    position: absolute;
    inset: 0;
    padding: 0;
  }

  .card-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    width: 100%;
  }
}
</style>
