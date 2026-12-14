use std::collections::HashMap;
use tracing::warn;

use crate::models::{BadUsbDetection, UsbDeviceInfo};
use uuid::Uuid;

/// Known device class codes (USB IF specifications)
#[allow(dead_code)]
pub mod class_codes {
    pub const AUDIO: u8 = 0x01;
    pub const COMMUNICATION: u8 = 0x02;
    pub const HID: u8 = 0x03;
    pub const PHYSICAL: u8 = 0x05;
    pub const IMAGE: u8 = 0x06;
    pub const PRINTER: u8 = 0x07;
    pub const MASS_STORAGE: u8 = 0x08;
    pub const HUB: u8 = 0x09;
    pub const CDC_DATA: u8 = 0x0A;
    pub const SMART_CARD: u8 = 0x0B;
    pub const CONTENT_SECURITY: u8 = 0x0D;
    pub const VIDEO: u8 = 0x0E;
    pub const PERSONAL_HEALTHCARE: u8 = 0x0F;
    pub const AUDIO_VIDEO: u8 = 0x10;
    pub const BILLBOARD: u8 = 0x11;
    pub const USB_TYPE_C_BRIDGE: u8 = 0x12;
    pub const DIAGNOSTIC_DEVICE: u8 = 0xDC;
    pub const WIRELESS_CONTROLLER: u8 = 0xE0;
    pub const MISCELLANEOUS: u8 = 0xEF;
    pub const APPLICATION_SPECIFIC: u8 = 0xFE;
    pub const VENDOR_SPECIFIC: u8 = 0xFF;
}

/// HID subclass codes
#[allow(dead_code)]
pub mod hid_subclass {
    pub const NONE: u8 = 0x00;
    pub const BOOT_INTERFACE: u8 = 0x01;
}

/// HID protocol codes
#[allow(dead_code)]
pub mod hid_protocol {
    pub const NONE: u8 = 0x00;
    pub const KEYBOARD: u8 = 0x01;
    pub const MOUSE: u8 = 0x02;
}

pub struct BadUsbDetector {
    /// Expected interface classes for known device types (VID/PID -> expected classes)
    expected_classes: HashMap<String, Vec<u8>>,
}

impl BadUsbDetector {
    pub fn new() -> Self {
        // Known good device patterns are registered with add_expected_pattern, e.g. a
        // YubiKey (VID 1050) should only expose HID and/or smart card interfaces
        Self {
            expected_classes: HashMap::new(),
        }
    }

    #[allow(dead_code)]
    pub fn add_expected_pattern(&mut self, vid_pid: String, expected_classes: Vec<u8>) {
        self.expected_classes
            .insert(vid_pid.to_uppercase(), expected_classes);
    }

    /// Analyze device for BadUSB characteristics
    pub fn analyze(&self, device: &UsbDeviceInfo) -> Vec<BadUsbDetection> {
        let mut detections = Vec::new();
        let vid_pid = format!(
            "{}:{}",
            device.vid.to_uppercase(),
            device.pid.to_uppercase()
        );

        // Check 1: Device class mismatch (device declares one class but interfaces differ)
        // Without a readable configuration there is nothing to compare against
        if device.device_class != 0x00
            && device.device_class != class_codes::MISCELLANEOUS
            && !device.interfaces.is_empty()
        {
            let interface_classes: Vec<u8> = device
                .interfaces
                .iter()
                .map(|i| i.interface_class)
                .collect();
            if !interface_classes.contains(&device.device_class)
                && device.device_class != class_codes::HUB
            {
                detections.push(BadUsbDetection {
                    id: Uuid::new_v4(),
                    event_id: Uuid::nil(), // Will be set by caller
                    expected_class: Some(class_name(device.device_class)),
                    actual_class: Some(
                        interface_classes
                            .iter()
                            .map(|c| class_name(*c))
                            .collect::<Vec<_>>()
                            .join(", "),
                    ),
                    expected_subclass: None,
                    actual_subclass: None,
                    description: Some(format!(
                        "Device class {} ({}) does not match any interface class",
                        device.device_class,
                        class_name(device.device_class)
                    )),
                    created_at: chrono::Utc::now(),
                });
            }
        }

        // Check 2: Mass storage device with HID interfaces (classic BadUSB)
        let has_mass_storage = device
            .interfaces
            .iter()
            .any(|i| i.interface_class == class_codes::MASS_STORAGE);
        let has_hid = device
            .interfaces
            .iter()
            .any(|i| i.interface_class == class_codes::HID);

        if has_mass_storage && has_hid {
            for iface in &device.interfaces {
                if iface.interface_class == class_codes::HID {
                    // Check if HID claims to be keyboard/mouse
                    if iface.interface_subclass == hid_subclass::BOOT_INTERFACE
                        && (iface.interface_protocol == hid_protocol::KEYBOARD
                            || iface.interface_protocol == hid_protocol::MOUSE)
                    {
                        detections.push(BadUsbDetection {
                            id: Uuid::new_v4(),
                            event_id: Uuid::nil(),
                            expected_class: Some("Mass Storage".to_string()),
                            actual_class: Some("HID (Keyboard/Mouse)".to_string()),
                            expected_subclass: Some("SCSI".to_string()),
                            actual_subclass: Some("Boot Interface".to_string()),
                            description: Some("Mass storage device presenting HID keyboard/mouse interface - potential BadUSB".to_string()),
                            created_at: chrono::Utc::now(),
                        });
                    }
                }
            }
        }

        // Check 3: Device with multiple HID interfaces where one is keyboard (keystroke injection)
        let hid_keyboards: Vec<_> = device
            .interfaces
            .iter()
            .filter(|i| {
                i.interface_class == class_codes::HID
                    && i.interface_subclass == hid_subclass::BOOT_INTERFACE
                    && i.interface_protocol == hid_protocol::KEYBOARD
            })
            .collect();

        if hid_keyboards.len() > 1 {
            detections.push(BadUsbDetection {
                id: Uuid::new_v4(),
                event_id: Uuid::nil(),
                expected_class: Some("HID".to_string()),
                actual_class: Some("Multiple HID Keyboards".to_string()),
                expected_subclass: None,
                actual_subclass: Some("Boot Keyboard".to_string()),
                description: Some(format!(
                    "Device has {} HID keyboard interfaces - potential keystroke injection",
                    hid_keyboards.len()
                )),
                created_at: chrono::Utc::now(),
            });
        }

        // Check 4: Vendor-specific class with unexpected interfaces
        if device.device_class == class_codes::VENDOR_SPECIFIC {
            for iface in &device.interfaces {
                if iface.interface_class == class_codes::HID
                    && iface.interface_subclass == hid_subclass::BOOT_INTERFACE
                    && iface.interface_protocol == hid_protocol::KEYBOARD
                {
                    detections.push(BadUsbDetection {
                        id: Uuid::new_v4(),
                        event_id: Uuid::nil(),
                        expected_class: Some("Vendor Specific".to_string()),
                        actual_class: Some("HID Keyboard".to_string()),
                        expected_subclass: None,
                        actual_subclass: Some("Boot Keyboard".to_string()),
                        description: Some(
                            "Vendor-specific device presenting HID keyboard interface - suspicious"
                                .to_string(),
                        ),
                        created_at: chrono::Utc::now(),
                    });
                }
            }
        }

        // Check 5: Check against known patterns for this VID/PID
        if let Some(expected) = self.expected_classes.get(&vid_pid) {
            for iface in &device.interfaces {
                if !expected.contains(&iface.interface_class) {
                    detections.push(BadUsbDetection {
                        id: Uuid::new_v4(),
                        event_id: Uuid::nil(),
                        expected_class: Some(
                            expected
                                .iter()
                                .map(|c| class_name(*c))
                                .collect::<Vec<_>>()
                                .join(", "),
                        ),
                        actual_class: Some(class_name(iface.interface_class)),
                        expected_subclass: None,
                        actual_subclass: Some(format!(
                            "Subclass: {}, Protocol: {}",
                            iface.interface_subclass, iface.interface_protocol
                        )),
                        description: Some(format!(
                            "Interface class {} not in expected classes for device {}",
                            class_name(iface.interface_class),
                            vid_pid
                        )),
                        created_at: chrono::Utc::now(),
                    });
                }
            }
        }

        // Check 6: Composite device with too many interfaces (potential enumeration attack)
        if device.interfaces.len() > 8 {
            detections.push(BadUsbDetection {
                id: Uuid::new_v4(),
                event_id: Uuid::nil(),
                expected_class: Some("Normal composite".to_string()),
                actual_class: Some(format!("{} interfaces", device.interfaces.len())),
                expected_subclass: None,
                actual_subclass: None,
                description: Some(
                    "Device has unusually high number of interfaces - possible enumeration attack"
                        .to_string(),
                ),
                created_at: chrono::Utc::now(),
            });
        }

        if !detections.is_empty() {
            warn!(
                "BadUSB detections for {}:{}: {} issues found",
                device.vid,
                device.pid,
                detections.len()
            );
        }

        detections
    }
}

fn class_name(class: u8) -> String {
    match class {
        class_codes::AUDIO => "Audio",
        class_codes::COMMUNICATION => "Communication",
        class_codes::HID => "HID",
        class_codes::PHYSICAL => "Physical",
        class_codes::IMAGE => "Image",
        class_codes::PRINTER => "Printer",
        class_codes::MASS_STORAGE => "Mass Storage",
        class_codes::HUB => "Hub",
        class_codes::CDC_DATA => "CDC Data",
        class_codes::SMART_CARD => "Smart Card",
        class_codes::CONTENT_SECURITY => "Content Security",
        class_codes::VIDEO => "Video",
        class_codes::PERSONAL_HEALTHCARE => "Personal Healthcare",
        class_codes::AUDIO_VIDEO => "Audio/Video",
        class_codes::BILLBOARD => "Billboard",
        class_codes::USB_TYPE_C_BRIDGE => "USB Type-C Bridge",
        class_codes::DIAGNOSTIC_DEVICE => "Diagnostic Device",
        class_codes::WIRELESS_CONTROLLER => "Wireless Controller",
        class_codes::MISCELLANEOUS => "Miscellaneous",
        class_codes::APPLICATION_SPECIFIC => "Application Specific",
        class_codes::VENDOR_SPECIFIC => "Vendor Specific",
        _ => "Unknown",
    }
    .to_string()
}

impl Default for BadUsbDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::UsbInterfaceInfo;

    fn device(device_class: u8, interfaces: &[(u8, u8, u8)]) -> UsbDeviceInfo {
        UsbDeviceInfo {
            vid: "1234".into(),
            pid: "5678".into(),
            serial_number: None,
            device_class,
            device_subclass: 0,
            device_protocol: 0,
            manufacturer: None,
            product: None,
            interfaces: interfaces
                .iter()
                .enumerate()
                .map(|(n, &(class, subclass, protocol))| UsbInterfaceInfo {
                    interface_number: n as u8,
                    interface_class: class,
                    interface_subclass: subclass,
                    interface_protocol: protocol,
                    endpoints: Vec::new(),
                })
                .collect(),
        }
    }

    #[test]
    fn flash_drive_with_keyboard_is_suspicious() {
        let found = BadUsbDetector::new().analyze(&device(0, &[(0x08, 6, 0x50), (0x03, 1, 1)]));
        assert_eq!(found.len(), 1);
    }

    #[test]
    fn plain_and_unreadable_devices_are_clean() {
        let detector = BadUsbDetector::new();
        assert!(detector.analyze(&device(0, &[(0x08, 6, 0x50)])).is_empty());
        assert!(detector.analyze(&device(0x02, &[])).is_empty());
    }
}
