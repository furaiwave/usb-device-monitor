export const EVENT_TYPES = [
  'connected', 'disconnected', 'blocked',
  'quarantined', 'approved', 'whitelisted', 'suspicious',
]

const EVENT_TAGS = {
  connected: 'success',
  disconnected: 'info',
  blocked: 'danger',
  quarantined: 'warning',
  approved: 'success',
  whitelisted: 'success',
  suspicious: 'danger',
}

const CLASS_NAMES = {
  0x00: 'Interface', 0x01: 'Audio', 0x02: 'Comm', 0x03: 'HID', 0x05: 'Physical',
  0x06: 'Image', 0x07: 'Printer', 0x08: 'Mass Storage', 0x09: 'Hub',
  0x0a: 'CDC Data', 0x0b: 'Smart Card', 0x0e: 'Video', 0xe0: 'Wireless',
  0xef: 'Misc', 0xfe: 'Application', 0xff: 'Vendor',
}

const STORAGE_SUBCLASSES = {
  0x01: 'RBC', 0x02: 'SFF-8020i', 0x03: 'QIC-157', 0x04: 'UFI', 0x05: 'SFF-8070i', 0x06: 'SCSI',
}

export function formatDateTime(value) {
  return value ? new Date(value).toLocaleString() : '-'
}

export function eventTag(type) {
  return EVENT_TAGS[type] || 'info'
}

// Codes arrive as numbers inside interface lists and as "0x08" strings on events
function toCode(value) {
  return value === null || value === undefined || value === '' ? null : Number(value)
}

export function formatHex(value) {
  const code = toCode(value)
  return code === null ? '-' : `0x${code.toString(16).toUpperCase().padStart(2, '0')}`
}

export function formatClass(value) {
  return CLASS_NAMES[toCode(value)] || formatHex(value)
}

export function formatSubclass(classValue, subclassValue) {
  const classCode = toCode(classValue)
  const subclass = toCode(subclassValue)
  if (classCode === 0x03) return subclass === 0x01 ? 'Boot' : 'No Subclass'
  if (classCode === 0x08 && STORAGE_SUBCLASSES[subclass]) return STORAGE_SUBCLASSES[subclass]
  return formatHex(subclass)
}

export const DETECTION_TYPES = {
  hid_spoof: { label: 'HID Keyboard Spoof', tag: 'danger', match: 'Mass storage device presenting HID' },
  vendor_hid: { label: 'Vendor Specific HID', tag: 'danger', match: 'Vendor-specific device presenting HID' },
  multi_keyboard: { label: 'Multi-Keyboard', tag: 'warning', match: 'HID keyboard interfaces' },
  class_mismatch: { label: 'Class Mismatch', tag: 'info', match: 'does not match any interface class' },
  unexpected_interface: { label: 'Unexpected Interface', tag: 'warning', match: 'not in expected classes' },
  too_many_interfaces: { label: 'Too Many Interfaces', tag: 'warning', match: 'unusually high number' },
  other: { label: 'Other', tag: 'info' },
}

export function detectionType(detection) {
  const description = detection.description || ''
  const found = Object.entries(DETECTION_TYPES).find(
    ([, type]) => type.match && description.includes(type.match),
  )
  return found ? found[0] : 'other'
}
