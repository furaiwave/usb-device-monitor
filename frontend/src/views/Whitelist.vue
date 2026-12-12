<template>
  <div class="whitelist-view">
    <div class="page-header">
      <h2>Whitelist Management</h2>
      <el-button type="primary" @click="openAddDialog">
        <el-icon><Plus /></el-icon>
        Add Entry
      </el-button>
    </div>

    <el-card>
      <el-table :data="whitelistStore.entries" border stripe style="width: 100%" v-loading="whitelistStore.loading" row-key="id">
        <el-table-column type="selection" width="55" />
        <el-table-column prop="vid" label="VID" width="80" />
        <el-table-column prop="pid" label="PID" width="80" />
        <el-table-column prop="serial_number" label="Serial Number" min-width="180">
          <template #default="scope">
            <span v-if="scope.row.serial_number">{{ scope.row.serial_number }}</span>
            <span v-else class="wildcard-badge">Any (Wildcard)</span>
          </template>
        </el-table-column>
        <el-table-column prop="description" label="Description" min-width="200" />
        <el-table-column prop="added_by" label="Added By" width="120" />
        <el-table-column prop="created_at" label="Created" width="180">
          <template #default="scope">
            {{ formatDateTime(scope.row.created_at) }}
          </template>
        </el-table-column>
        <el-table-column label="Actions" width="120" fixed="right">
          <template #default="scope">
            <el-dropdown size="small">
              <el-button link type="primary">Action</el-button>
              <template #dropdown>
                <el-dropdown-menu>
                  <el-dropdown-item @click="editEntry(scope.row)">
                    <el-icon><Edit /></el-icon> Edit
                  </el-dropdown-item>
                  <el-dropdown-item @click="deleteEntry(scope.row.id)" divided>
                    <el-icon><Delete /></el-icon> Delete
                  </el-dropdown-item>
                </el-dropdown-menu>
              </template>
            </el-dropdown>
          </template>
        </el-table-column>
      </el-table>

      <div class="empty-state" v-if="whitelistStore.entries.length === 0 && !whitelistStore.loading">
        <el-empty description="No whitelist entries" />
      </div>
    </el-card>

    <!-- Add/Edit Dialog -->
    <el-dialog v-model="whitelistStore.dialogVisible" :title="whitelistStore.editingEntry ? 'Edit Whitelist Entry' : 'Add Whitelist Entry'" width="500px" destroy-on-close @closed="whitelistStore.closeDialog">
      <el-form :model="formData" :rules="rules" ref="formRef" label-width="100px" class="dialog-form">
        <el-form-item label="VID" prop="vid" :rules="[{ required: true, message: 'VID is required', trigger: 'blur' }]">
          <el-input v-model="formData.vid" placeholder="e.g., 046D" maxlength="4" style="width: 100%" />
        </el-form-item>
        <el-form-item label="PID" prop="pid" :rules="[{ required: true, message: 'PID is required', trigger: 'blur' }]">
          <el-input v-model="formData.pid" placeholder="e.g., C52B" maxlength="4" style="width: 100%" />
        </el-form-item>
        <el-form-item label="Serial Number" prop="serial_number">
          <el-input v-model="formData.serial_number" placeholder="Leave empty for wildcard (any serial)" style="width: 100%" />
          <div class="form-hint">Empty = matches any serial number for this VID/PID</div>
        </el-form-item>
        <el-form-item label="Description" prop="description">
          <el-input v-model="formData.description" type="textarea" :rows="3" placeholder="Optional description" style="width: 100%" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="whitelistStore.closeDialog">Cancel</el-button>
        <el-button type="primary" :loading="submitting" @click="submitForm">{{ whitelistStore.editingEntry ? 'Update' : 'Add' }}</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup>
import { ref, computed, watch, onMounted } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus, Edit, Delete } from '@element-plus/icons-vue'
import { useWhitelistStore } from '@/stores/whitelist'

const whitelistStore = useWhitelistStore()
const formRef = ref(null)
const submitting = ref(false)

const formData = ref({
  vid: '',
  pid: '',
  serial_number: '',
  description: '',
})

const rules = {
  vid: [{ required: true, message: 'VID is required', trigger: 'blur' }],
  pid: [{ required: true, message: 'PID is required', trigger: 'blur' }],
}

onMounted(() => {
  whitelistStore.fetchWhitelist()
})

watch(() => whitelistStore.editingEntry, (entry) => {
  if (entry) {
    formData.value = {
      vid: entry.vid,
      pid: entry.pid,
      serial_number: entry.serial_number || '',
      description: entry.description || '',
    }
  } else {
    formData.value = { vid: '', pid: '', serial_number: '', description: '' }
  }
})

function openAddDialog() {
  whitelistStore.openAddDialog()
}

function editEntry(entry) {
  whitelistStore.openEditDialog(entry)
}

async function deleteEntry(id) {
  try {
    await ElMessageBox.confirm('Are you sure you want to delete this whitelist entry?', 'Confirm Delete', {
      confirmButtonText: 'Delete',
      cancelButtonText: 'Cancel',
      type: 'warning',
    })
    await whitelistStore.removeEntry(id)
  } catch {
    // User cancelled
  }
}

async function submitForm() {
  if (!formRef.value) return
  
  try {
    await formRef.value.validate()
    submitting.value = true
    
    const data = {
      vid: formData.value.vid.toUpperCase(),
      pid: formData.value.pid.toUpperCase(),
      serial_number: formData.value.serial_number.toUpperCase() || null,
      description: formData.value.description || null,
    }
    
    const success = whitelistStore.editingEntry
      ? await whitelistStore.addEntry(data) // For edit, we'd need an update API
      : await whitelistStore.addEntry(data)
    
    if (success) {
      whitelistStore.closeDialog()
    }
  } catch (error) {
    console.error('Validation error:', error)
  } finally {
    submitting.value = false
  }
}

function formatDateTime(dateStr) {
  if (!dateStr) return '-'
  const date = new Date(dateStr)
  return date.toLocaleString()
}
</script>

<style lang="scss" scoped>
.whitelist-view {
  .page-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 20px;
    
    h2 { margin: 0; font-size: 20px; font-weight: 500; }
  }
  
  .wildcard-badge {
    display: inline-block;
    padding: 2px 8px;
    background: #f0f9eb;
    color: #67C23A;
    border-radius: 4px;
    font-size: 12px;
  }
  
  .dialog-form {
    .form-hint {
      margin-top: 4px;
      font-size: 12px;
      color: #909399;
    }
  }
  
  .empty-state {
    padding: 60px 0;
    text-align: center;
  }
}
</style>