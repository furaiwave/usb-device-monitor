<template>
  <div class="dashboard">
    <!-- Stats Cards -->
    <el-row :gutter="20" class="mb-4">
      <el-col :xs="24" :sm="12" :lg="6">
        <el-card class="stat-card">
          <div class="stat-content">
            <div class="stat-icon connected"><el-icon><CheckCircle /></el-icon></div>
            <div class="stat-info">
              <p class="stat-label">Connected</p>
              <p class="stat-value">{{ stats.connected }}</p>
            </div>
          </div>
        </el-card>
      </el-col>
      <el-col :xs="24" :sm="12" :lg="6">
        <el-card class="stat-card">
          <div class="stat-content">
            <div class="stat-icon blocked"><el-icon><CloseCircle /></el-icon></div>
            <div class="stat-info">
              <p class="stat-label">Blocked</p>
              <p class="stat-value">{{ stats.blocked }}</p>
            </div>
          </div>
        </el-card>
      </el-col>
      <el-col :xs="24" :sm="12" :lg="6">
        <el-card class="stat-card">
          <div class="stat-content">
            <div class="stat-icon quarantined"><el-icon><Lock /></el-icon></div>
            <div class="stat-info">
              <p class="stat-label">Quarantined</p>
              <p class="stat-value">{{ stats.quarantined }}</p>
            </div>
          </div>
        </el-card>
      </el-col>
      <el-col :xs="24" :sm="12" :lg="6">
        <el-card class="stat-card">
          <div class="stat-content">
            <div class="stat-icon suspicious"><el-icon><WarningFilled /></el-icon></div>
            <div class="stat-info">
              <p class="stat-label">Suspicious (BadUSB)</p>
              <p class="stat-value">{{ stats.suspicious }}</p>
            </div>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <!-- Charts Row -->
    <el-row :gutter="20" class="mb-4">
      <el-col :xs="24" :lg="12">
        <el-card>
          <template #header>
            <div class="card-header">
              <span>Events by Type (24h)</span>
            </div>
          </template>
          <div class="chart-container" ref="eventTypeChartRef"></div>
        </el-card>
      </el-col>
      <el-col :xs="24" :lg="12">
        <el-card>
          <template #header>
            <div class="card-header">
              <span>Events Timeline (24h)</span>
            </div>
          </template>
          <div class="chart-container" ref="timelineChartRef"></div>
        </el-card>
      </el-col>
    </el-row>

    <!-- Recent Events -->
    <el-row :gutter="20">
      <el-col :xs="24">
        <el-card>
          <template #header>
            <div class="card-header">
              <span>Recent Events</span>
              <el-button type="primary" size="small" @click="$router.push('/events')">View All</el-button>
            </div>
          </template>
          <el-table :data="recentEvents" border stripe style="width: 100%">
            <el-table-column prop="created_at" label="Time" width="180">
              <template #default="scope">
                {{ formatDate(scope.row.created_at) }}
              </template>
            </el-table-column>
            <el-table-column prop="event_type" label="Type" width="120">
              <template #default="scope">
                <el-tag :type="getEventTypeTag(scope.row.event_type)">
                  {{ scope.row.event_type }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column prop="vid" label="VID" width="80" />
            <el-table-column prop="pid" label="PID" width="80" />
            <el-table-column prop="product" label="Product" min-width="150" />
            <el-table-column prop="serial_number" label="Serial" min-width="120" />
            <el-table-column prop="action_taken" label="Action" width="120" />
            <el-table-column prop="user_name" label="User" width="120" />
            <el-table-column label="Details" min-width="200">
              <template #default="scope">
                <el-tooltip :content="scope.row.details || 'No details'" placement="top">
                  <span>{{ scope.row.details || '-' }}</span>
                </el-tooltip>
              </template>
            </el-table-column>
          </el-table>
        </el-card>
      </el-col>
    </el-row>
  </div>
</template>

<script setup>
import { onMounted, ref, computed } from 'vue'
import { useEventsStore } from '@/stores/events'
import * as echarts from 'echarts'
import { CheckCircle, CloseCircle, Lock, WarningFilled } from '@element-plus/icons-vue'

const eventsStore = useEventsStore()
const eventTypeChartRef = ref(null)
const timelineChartRef = ref(null)
let eventTypeChart = null
let timelineChart = null

const stats = computed(() => eventsStore.stats)
const recentEvents = computed(() => eventsStore.events.slice(0, 10))

onMounted(async () => {
  await eventsStore.fetchStats()
  await eventsStore.fetchEvents()
  initCharts()
})

function initCharts() {
  // Event Type Distribution Chart
  if (eventTypeChartRef.value) {
    eventTypeChart = echarts.init(eventTypeChartRef.value)
    eventTypeChart.setOption({
      tooltip: { trigger: 'item' },
      legend: { bottom: 0, left: 'center' },
      series: [{
        name: 'Events',
        type: 'pie',
        radius: ['40%', '70%'],
        avoidLabelOverlap: false,
        itemStyle: { borderRadius: 10, borderColor: '#fff', borderWidth: 2 },
        label: { show: false, position: 'center' },
        emphasis: { label: { show: true, fontSize: 20, fontWeight: 'bold' } },
        labelLine: { show: false },
        data: [
          { value: stats.value.connected, name: 'Connected', itemStyle: { color: '#67C23A' } },
          { value: stats.value.blocked, name: 'Blocked', itemStyle: { color: '#F56C6C' } },
          { value: stats.value.quarantined, name: 'Quarantined', itemStyle: { color: '#E6A23C' } },
          { value: stats.value.suspicious, name: 'Suspicious', itemStyle: { color: '#909399' } },
        ],
      }],
    })
  }

  // Timeline Chart (mock data for now)
  if (timelineChartRef.value) {
    timelineChart = echarts.init(timelineChartRef.value)
    const hours = Array.from({ length: 24 }, (_, i) => `${i}:00`)
    timelineChart.setOption({
      tooltip: { trigger: 'axis' },
      legend: { data: ['Connected', 'Blocked', 'Quarantined', 'Suspicious'], bottom: 0 },
      grid: { left: '3%', right: '4%', bottom: '15%', containLabel: true },
      xAxis: { type: 'category', boundaryGap: false, data: hours },
      yAxis: { type: 'value' },
      series: [
        { name: 'Connected', type: 'line', smooth: true, data: generateMockData(24, 5), itemStyle: { color: '#67C23A' } },
        { name: 'Blocked', type: 'line', smooth: true, data: generateMockData(24, 2), itemStyle: { color: '#F56C6C' } },
        { name: 'Quarantined', type: 'line', smooth: true, data: generateMockData(24, 1), itemStyle: { color: '#E6A23C' } },
        { name: 'Suspicious', type: 'line', smooth: true, data: generateMockData(24, 0.5), itemStyle: { color: '#909399' } },
      ],
    })
  }
}

function generateMockData(length, max) {
  return Array.from({ length }, () => Math.floor(Math.random() * max))
}

function formatDate(dateStr) {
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
  
  .chart-container {
    height: 300px;
    width: 100%;
  }
  
  .card-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    width: 100%;
  }
}
</style>