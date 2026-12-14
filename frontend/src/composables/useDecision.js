import { ElMessageBox } from 'element-plus'
import { useQuarantineStore } from '@/stores/quarantine'

const TITLES = { approve: 'Approve device', block: 'Block device', whitelist: 'Add to whitelist' }

// Asks for a reason, then applies the decision to a quarantined event
export function useDecision() {
  const store = useQuarantineStore()

  return async function decide(eventId, action) {
    let reason
    try {
      const result = await ElMessageBox.prompt('Reason', TITLES[action], {
        confirmButtonText: 'Confirm',
        cancelButtonText: 'Cancel',
        inputPattern: /\S/,
        inputErrorMessage: 'Reason is required',
      })
      reason = result.value.trim()
    } catch {
      return false
    }
    // There is no authentication yet, so every decision is attributed to "admin"
    return store[action](eventId, 'admin', reason)
  }
}
