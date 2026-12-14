<template>
  <div class="whitelist-view">
    <div class="page-header">
      <el-button type="primary" @click="openAddDialog">
        <el-icon><Plus /></el-icon>
        Add Entry
      </el-button>
    </div>

    <el-card>
      <el-table :data="whitelistStore.entries" border stripe style="width: 100%" v-loading="whitelistStore.loading" row-key="id" empty-text="No whitelist entries">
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
        <el-table-column label="Actions" width="120" :fixed="narrow ? false : 'right'">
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
    </el-card>

    <!-- Add/Edit Dialog -->
    <el-dialog v-model="whitelistStore.dialogVisible" :title="whitelistStore.editingEntry ? 'Edit Whitelist Entry' : 'Add Whitelist Entry'" width="min(500px, 94vw)" destroy-on-close @open="resetForm">
      <el-form :model="formData" :rules="rules" ref="formRef" label-width="120px" class="dialog-form" @submit.prevent="submitForm">
        <el-form-item label="VID" prop="vid">
          <el-input v-model="formData.vid" placeholder="e.g., 046D" maxlength="4" style="width: 100%" />
        </el-form-item>
        <el-form-item label="PID" prop="pid">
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
import { useNarrowScreen } from '@/composables/useNarrowScreen'
import { ref, onMounted } from 'vue'
import { ElMessageBox } from 'element-plus'
import { Plus, Edit, Delete } from '@element-plus/icons-vue'
import { useWhitelistStore } from '@/stores/whitelist'
import { formatDateTime } from '@/utils/format'

const narrow = useNarrowScreen()
const whitelistStore = useWhitelistStore()
const formRef = ref(null)
const submitting = ref(false)

const emptyForm = () => ({ vid: '', pid: '', serial_number: '', description: '' })
const formData = ref(emptyForm())

const hexId = (name) => [
  { required: true, message: `${name} is required`, trigger: 'blur' },
  { pattern: /^[0-9a-fA-F]{4}$/, message: `${name} must be 4 hex digits`, trigger: 'blur' },
]
const rules = { vid: hexId('VID'), pid: hexId('PID') }

onMounted(() => {
  whitelistStore.fetchWhitelist()
})

function resetForm() {
  const entry = whitelistStore.editingEntry
  formData.value = entry
    ? {
        vid: entry.vid,
        pid: entry.pid,
        serial_number: entry.serial_number || '',
        description: entry.description || '',
      }
    : emptyForm()
}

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
  } catch {
    return
  }
  await whitelistStore.removeEntry(id)
}

async function submitForm() {
  if (!formRef.value || submitting.value) return
  // validation errors are shown next to the fields
  if (!(await formRef.value.validate().catch(() => false))) return

  submitting.value = true
  const data = {
    vid: formData.value.vid.toUpperCase(),
    pid: formData.value.pid.toUpperCase(),
    serial_number: formData.value.serial_number.trim().toUpperCase() || null,
    description: formData.value.description.trim() || null,
  }
  const editing = whitelistStore.editingEntry
  const success = editing
    ? await whitelistStore.updateEntry(editing.id, data)
    : await whitelistStore.addEntry(data)
  submitting.value = false

  if (success) {
    whitelistStore.closeDialog()
  }
}
</script>

<style lang="scss" scoped>
.whitelist-view {
  .page-header {
    display: flex;
    justify-content: flex-end;
    margin-bottom: 16px;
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

}
</style>