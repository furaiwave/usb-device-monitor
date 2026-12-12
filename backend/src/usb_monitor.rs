use anyhow::Result;
use rusb::{Context, Device, DeviceHandle, DeviceList, UsbContext};
use sqlx::MySqlPool;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::interval;
use tracing::{debug, error, info, warn};
use uuid::Uuid;

use crate::badusb::BadUsbDetector;
use crate::models::{CreateDeviceEvent, DeviceEvent, EventType, UsbDeviceInfo, UsbInterfaceInfo, UsbEndpointInfo, BadUsbDetection};
use crate::whitelist::WhitelistManager;
use crate::config::Config;

#[derive(Debug, Clone)]
pub struct UsbEvent {
    pub device_info: UsbDeviceInfo,
    pub action: UsbAction,
}

#[derive(Debug, Clone)]
pub enum UsbAction {
    Connected,
    Disconnected,
    Blocked,
    Quarantined,
    Approved,
    Whitelisted,
}

pub struct UsbMonitor {
    pool: MySqlPool,
    whitelist: Arc<WhitelistManager>,
    badusb_detector: Arc<BadUsbDetector>,
    config: Config,
    known_devices: Arc<tokio::sync::RwLock<HashMap<String, UsbDeviceInfo>>>,
    event_sender: mpsc::UnboundedSender<UsbEvent>,
}

impl UsbMonitor {
    pub fn new(
        pool: MySqlPool,
        whitelist: Arc<WhitelistManager>,
        badusb_detector: Arc<BadUsbDetector>,
        config: Config,
    ) -> (Self, mpsc::UnboundedReceiver<UsbEvent>) {
        let (tx, rx) = mpsc::unbounded_channel();
        let monitor = Self {
            pool,
            whitelist,
            badusb_detector,
            config,
            known_devices: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
            event_sender: tx,
        };
        (monitor, rx)
    }

    pub async fn run(self) -> Result<()> {
        info!("Starting USB monitor");
        
        // Initialize whitelist cache
        self.whitelist.initialize().await?;

        // Initial device scan
        self.scan_devices().await?;

        // Start periodic scanning
        let mut scan_interval = interval(Duration::from_secs(2));
        
        loop {
            tokio::select! {
                _ = scan_interval.tick() => {
                    if let Err(e) = self.scan_devices().await {
                        error!("Device scan error: {}", e);
                    }
                }
            }
        }
    }

    async fn scan_devices(&self) -> Result<()> {
        let context = Context::new()?;
        let devices = context.devices()?;
        
        let mut current_devices = HashMap::new();
        
        for device in devices.iter() {
            if let Ok(device_info) = self.get_device_info(&device).await {
                let key = format!("{}:{}:{}", 
                    device_info.vid, 
                    device_info.pid, 
                    device_info.serial_number.as_deref().unwrap_or("no-serial")
                );
                current_devices.insert(key.clone(), device_info.clone());
                
                // Check if this is a new device
                let known = self.known_devices.read().await;
                if !known.contains_key(&key) {
                    drop(known);
                    self.handle_new_device(device_info).await?;
                }
            }
        }

        // Check for disconnected devices
        let known = self.known_devices.read().await;
        for (key, device_info) in known.iter() {
            if !current_devices.contains_key(key) {
                self.handle_disconnect(device_info.clone()).await?;
            }
        }
        drop(known);

        // Update known devices
        *self.known_devices.write().await = current_devices;

        Ok(())
    }

    async fn get_device_info(&self, device: &Device<Context>) -> Result<UsbDeviceInfo> {
        let device_desc = device.device_descriptor()?;
        let vid = format!("{:04X}", device_desc.vendor_id());
        let pid = format!("{:04X}", device_desc.product_id());
        
        let serial_number = device_desc.serial_number_string_index()
            .and_then(|idx| device.open().ok().and_then(|h| h.read_string_descriptor(idx, rusb::constants::LANGID_EN).ok()))
            .and_then(|s| Some(s.to_string()));

        let manufacturer = device_desc.manufacturer_string_index()
            .and_then(|idx| device.open().ok().and_then(|h| h.read_string_descriptor(idx, rusb::constants::LANGID_EN).ok()))
            .and_then(|s| Some(s.to_string()));

        let product = device_desc.product_string_index()
            .and_then(|idx| device.open().ok().and_then(|h| h.read_string_descriptor(idx, rusb::constants::LANGID_EN).ok()))
            .and_then(|s| Some(s.to_string()));

        let mut interfaces = Vec::new();
        
        // Try to get configuration and interfaces
        if let Ok(config_desc) = device.active_config_descriptor() {
            for interface in config_desc.interfaces() {
                for interface_desc in interface.descriptors() {
                    let mut endpoints = Vec::new();
                    for endpoint_desc in interface_desc.endpoint_descriptors() {
                        endpoints.push(UsbEndpointInfo {
                            address: endpoint_desc.address(),
                            attributes: endpoint_desc.attributes(),
                            max_packet_size: endpoint_desc.max_packet_size(),
                            interval: endpoint_desc.interval(),
                        });
                    }
                    
                    interfaces.push(UsbInterfaceInfo {
                        interface_number: interface_desc.interface_number(),
                        interface_class: interface_desc.class_code(),
                        interface_subclass: interface_desc.sub_class_code(),
                        interface_protocol: interface_desc.protocol_code(),
                        endpoints,
                    });
                }
            }
        }

        Ok(UsbDeviceInfo {
            vid,
            pid,
            serial_number,
            device_class: device_desc.class_code(),
            device_subclass: device_desc.sub_class_code(),
            device_protocol: device_desc.protocol_code(),
            manufacturer,
            product,
            interfaces,
        })
    }

    async fn handle_new_device(&self, device_info: UsbDeviceInfo) -> Result<()> {
        info!("New USB device detected: {}:{} ({:?})", device_info.vid, device_info.pid, device_info.serial_number);
        
        let user_name = whoami::username();
        let computer_name = whoami::devicename();
        
        // Check whitelist
        let is_whitelisted = self.whitelist.is_allowed(&device_info.vid, &device_info.pid, device_info.serial_number.as_deref());
        
        // Check BadUSB
        let badusb_detections = self.badusb_detector.analyze(&device_info);
        let is_suspicious = !badusb_detections.is_empty();
        
        let (event_type, action_taken) = if is_suspicious && self.config.auto_block_suspicious {
            (EventType::Suspicious, "blocked_badusb".to_string())
        } else if is_whitelisted {
            (EventType::Connected, "allowed".to_string())
        } else if self.config.quarantine_enabled {
            (EventType::Quarantined, "quarantined".to_string())
        } else {
            (EventType::Blocked, "blocked".to_string())
        };

        // Create event record
        let event_id = Uuid::new_v4();
        let event = CreateDeviceEvent {
            event_type: event_type.clone(),
            vid: device_info.vid.clone(),
            pid: device_info.pid.clone(),
            serial_number: device_info.serial_number.clone(),
            device_class: Some(format!("0x{:02X}", device_info.device_class)),
            device_subclass: Some(format!("0x{:02X}", device_info.device_subclass)),
            device_protocol: Some(format!("0x{:02X}", device_info.device_protocol)),
            manufacturer: device_info.manufacturer.clone(),
            product: device_info.product.clone(),
            interfaces_json: Some(serde_json::to_value(&device_info.interfaces)?),
            action_taken: Some(action_taken.clone()),
            user_name: Some(user_name.clone()),
            computer_name: Some(computer_name.clone()),
            details: if is_suspicious {
                Some(format!("BadUSB detections: {}", badusb_detections.len()))
            } else if !is_whitelisted {
                Some("Device not in whitelist".to_string())
            } else {
                None
            },
        };

        // Save event to database
        self.save_event(event_id, &event).await?;

        // Save BadUSB detections
        for mut detection in badusb_detections {
            detection.event_id = event_id;
            self.save_badusb_detection(&detection).await?;
        }

        // Send event to channel for real-time updates
        let usb_event = UsbEvent {
            device_info,
            action: match event_type {
                EventType::Connected => UsbAction::Connected,
                EventType::Blocked => UsbAction::Blocked,
                EventType::Quarantined => UsbAction::Quarantined,
                EventType::Suspicious => UsbAction::Blocked,
                _ => UsbAction::Connected,
            },
        };
        
        let _ = self.event_sender.send(usb_event);

        Ok(())
    }

    async fn handle_disconnect(&self, device_info: UsbDeviceInfo) -> Result<()> {
        info!("USB device disconnected: {}:{} ({:?})", device_info.vid, device_info.pid, device_info.serial_number);
        
        let user_name = whoami::username();
        let computer_name = whoami::devicename();
        
        let event = CreateDeviceEvent {
            event_type: EventType::Disconnected,
            vid: device_info.vid.clone(),
            pid: device_info.pid.clone(),
            serial_number: device_info.serial_number.clone(),
            device_class: Some(format!("0x{:02X}", device_info.device_class)),
            device_subclass: Some(format!("0x{:02X}", device_info.device_subclass)),
            device_protocol: Some(format!("0x{:02X}", device_info.device_protocol)),
            manufacturer: device_info.manufacturer.clone(),
            product: device_info.product.clone(),
            interfaces_json: Some(serde_json::to_value(&device_info.interfaces)?),
            action_taken: Some("disconnected".to_string()),
            user_name: Some(user_name),
            computer_name: Some(computer_name),
            details: None,
        };

        let event_id = Uuid::new_v4();
        self.save_event(event_id, &event).await?;

        let usb_event = UsbEvent {
            device_info,
            action: UsbAction::Disconnected,
        };
        
        let _ = self.event_sender.send(usb_event);

        Ok(())
    }

    async fn save_event(&self, event_id: Uuid, event: &CreateDeviceEvent) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO device_events 
            (id, event_type, vid, pid, serial_number, device_class, device_subclass, device_protocol,
             manufacturer, product, interfaces_json, action_taken, user_name, computer_name, details)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(event_id.to_string())
        .bind(format!("{:?}", event.event_type).to_lowercase())
        .bind(&event.vid)
        .bind(&event.pid)
        .bind(&event.serial_number)
        .bind(&event.device_class)
        .bind(&event.device_subclass)
        .bind(&event.device_protocol)
        .bind(&event.manufacturer)
        .bind(&event.product)
        .bind(&event.interfaces_json)
        .bind(&event.action_taken)
        .bind(&event.user_name)
        .bind(&event.computer_name)
        .bind(&event.details)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }

    async fn save_badusb_detection(&self, detection: &BadUsbDetection) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO badusb_detections 
            (id, event_id, expected_class, actual_class, expected_subclass, actual_subclass, description)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(detection.id.to_string())
        .bind(detection.event_id.to_string())
        .bind(&detection.expected_class)
        .bind(&detection.actual_class)
        .bind(&detection.expected_subclass)
        .bind(&detection.actual_subclass)
        .bind(&detection.description)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }

    /// Approve a quarantined device (one-time allow)
    pub async fn approve_device(&self, event_id: Uuid, decided_by: String, reason: Option<String>) -> Result<()> {
        self.save_quarantine_decision(event_id, crate::models::QuarantineDecisionType::Approve, decided_by, reason).await?;
        self.update_event_action(event_id, "approved").await?;
        Ok(())
    }

    /// Block a quarantined device permanently
    pub async fn block_device(&self, event_id: Uuid, decided_by: String, reason: Option<String>) -> Result<()> {
        self.save_quarantine_decision(event_id, crate::models::QuarantineDecisionType::Block, decided_by, reason).await?;
        self.update_event_action(event_id, "blocked").await?;
        Ok(())
    }

    /// Add device to whitelist
    pub async fn whitelist_device(&self, event_id: Uuid, decided_by: String, reason: Option<String>) -> Result<()> {
        // Get the event to extract device info
        let event = sqlx::query_as::<_, DeviceEvent>(
            "SELECT * FROM device_events WHERE id = ?"
        )
        .bind(event_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        if let Some(event) = event {
            self.whitelist.add(
                crate::models::CreateWhitelistEntry {
                    vid: event.vid,
                    pid: event.pid,
                    serial_number: event.serial_number,
                    description: reason.or_else(|| event.details),
                },
                Some(decided_by),
            ).await?;
            
            self.save_quarantine_decision(event_id, crate::models::QuarantineDecisionType::Whitelist, decided_by, reason).await?;
            self.update_event_action(event_id, "whitelisted").await?;
        }
        
        Ok(())
    }

    async fn save_quarantine_decision(
        &self, 
        event_id: Uuid, 
        decision: crate::models::QuarantineDecisionType,
        decided_by: String,
        reason: Option<String>
    ) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO quarantine_decisions (id, event_id, decision, decided_by, reason)
            VALUES (?, ?, ?, ?, ?)
            "#
        )
        .bind(Uuid::new_v4().to_string())
        .bind(event_id.to_string())
        .bind(format!("{:?}", decision).to_lowercase())
        .bind(decided_by)
        .bind(reason)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }

    async fn update_event_action(&self, event_id: Uuid, action: &str) -> Result<()> {
        sqlx::query(
            "UPDATE device_events SET action_taken = ? WHERE id = ?"
        )
        .bind(action)
        .bind(event_id.to_string())
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
}