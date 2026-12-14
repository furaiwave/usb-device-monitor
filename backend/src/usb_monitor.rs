use anyhow::Result;
use rusb::{Context, Device, UsbContext};
use sqlx::{MySqlPool, Row};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tokio::time::{interval, MissedTickBehavior};
use tracing::{error, info};
use uuid::Uuid;

use crate::badusb::BadUsbDetector;
use crate::config::Config;
use crate::models::{
    BadUsbDetection, ConnectedDevice, Decision, EventType, UsbDeviceInfo, UsbEndpointInfo,
    UsbInterfaceInfo, WhitelistInput,
};
use crate::whitelist::WhitelistManager;

#[derive(Debug, thiserror::Error)]
pub enum DecisionError {
    #[error("Event not found")]
    NotFound,
    #[error("This device is not awaiting a decision")]
    NotPending,
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl From<sqlx::Error> for DecisionError {
    fn from(e: sqlx::Error) -> Self {
        Self::Other(e.into())
    }
}

#[derive(Debug, Clone)]
struct Attached {
    info: UsbDeviceInfo,
    /// Event written when the device appeared
    event_id: Uuid,
}

pub struct UsbMonitor {
    pool: MySqlPool,
    whitelist: Arc<WhitelistManager>,
    badusb_detector: Arc<BadUsbDetector>,
    config: Config,
    attached: RwLock<HashMap<String, Attached>>,
}

impl UsbMonitor {
    pub fn new(
        pool: MySqlPool,
        whitelist: Arc<WhitelistManager>,
        badusb_detector: Arc<BadUsbDetector>,
        config: Config,
    ) -> Self {
        Self {
            pool,
            whitelist,
            badusb_detector,
            config,
            attached: RwLock::new(HashMap::new()),
        }
    }

    pub async fn run(&self) {
        info!("Starting USB monitor");
        let mut ticker = interval(Duration::from_secs(self.config.scan_interval));
        ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);

        loop {
            ticker.tick().await;
            // A failed scan is retried on the next tick; it must not take the API down
            if let Err(e) = self.scan_devices().await {
                error!("Device scan error: {:#}", e);
            }
        }
    }

    async fn scan_devices(&self) -> Result<()> {
        let known: HashMap<String, UsbDeviceInfo> = self
            .attached
            .read()
            .await
            .iter()
            .map(|(key, device)| (key.clone(), device.info.clone()))
            .collect();
        let current = tokio::task::spawn_blocking(move || enumerate(&known)).await??;

        // Disconnected devices
        let gone: Vec<(String, UsbDeviceInfo)> = self
            .attached
            .read()
            .await
            .iter()
            .filter(|(key, _)| !current.contains_key(*key))
            .map(|(key, device)| (key.clone(), device.info.clone()))
            .collect();
        for (key, info) in gone {
            match self.handle_disconnect(&info).await {
                Ok(()) => {
                    self.attached.write().await.remove(&key);
                }
                Err(e) => error!("Failed to record disconnect: {:#}", e),
            }
        }

        // New devices
        for (key, info) in current {
            if self.attached.read().await.contains_key(&key) {
                continue;
            }
            // Only remember the device once it is stored, so a database outage does not lose it
            match self.handle_new_device(&info).await {
                Ok(event_id) => {
                    self.attached
                        .write()
                        .await
                        .insert(key, Attached { info, event_id });
                }
                Err(e) => error!("Failed to record new device: {:#}", e),
            }
        }

        Ok(())
    }

    /// Devices that are currently plugged in, with their access status
    pub async fn connected_devices(&self) -> Result<Vec<ConnectedDevice>> {
        let attached: Vec<(String, Attached)> = self
            .attached
            .read()
            .await
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();

        let mut result = Vec::with_capacity(attached.len());
        for (id, device) in attached {
            let action: Option<String> =
                sqlx::query_scalar("SELECT action_taken FROM device_events WHERE id = ?")
                    .bind(device.event_id.to_string())
                    .fetch_optional(&self.pool)
                    .await?
                    .flatten();
            let whitelisted = self.whitelist.is_allowed(
                &device.info.vid,
                &device.info.pid,
                device.info.serial_number.as_deref(),
            );
            let status = match action.as_deref() {
                Some("blocked_badusb") => "blocked",
                _ if whitelisted => "allowed",
                Some("approved") => "approved",
                Some("quarantined") => "quarantined",
                _ => "blocked",
            };
            result.push(ConnectedDevice {
                id,
                info: device.info,
                event_id: device.event_id,
                status,
            });
        }
        result.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(result)
    }

    /// True if the last permanent decision for this device was "block"
    async fn is_blocked(&self, info: &UsbDeviceInfo) -> Result<bool> {
        let row = sqlx::query(
            r#"
            SELECT CAST(q.decision AS CHAR) AS decision
            FROM quarantine_decisions q
            JOIN device_events e ON e.id = q.event_id
            WHERE e.vid = ? AND e.pid = ? AND e.serial_number <=> ?
              AND q.decision IN ('block', 'whitelist')
            ORDER BY q.created_at DESC
            LIMIT 1
            "#,
        )
        .bind(&info.vid)
        .bind(&info.pid)
        .bind(&info.serial_number)
        .fetch_optional(&self.pool)
        .await?;

        Ok(match row {
            Some(row) => row.try_get::<String, _>("decision")? == "block",
            None => false,
        })
    }

    async fn handle_new_device(&self, info: &UsbDeviceInfo) -> Result<Uuid> {
        info!(
            "New USB device detected: {}:{} ({:?})",
            info.vid, info.pid, info.serial_number
        );

        let is_whitelisted =
            self.whitelist
                .is_allowed(&info.vid, &info.pid, info.serial_number.as_deref());
        let detections = self.badusb_detector.analyze(info);
        let is_suspicious = !detections.is_empty();

        let (event_type, action_taken, details) =
            if is_suspicious && self.config.auto_block_suspicious {
                (
                    EventType::Suspicious,
                    "blocked_badusb",
                    Some(format!("BadUSB detections: {}", detections.len())),
                )
            } else if is_whitelisted {
                (
                    EventType::Connected,
                    "allowed",
                    is_suspicious.then(|| format!("BadUSB detections: {}", detections.len())),
                )
            } else if self.is_blocked(info).await? {
                (
                    EventType::Blocked,
                    "blocked",
                    Some("Device was blocked by an administrator".to_string()),
                )
            } else if self.config.quarantine_enabled {
                (
                    EventType::Quarantined,
                    "quarantined",
                    Some("Device not in whitelist".to_string()),
                )
            } else {
                (
                    EventType::Blocked,
                    "blocked",
                    Some("Device not in whitelist".to_string()),
                )
            };

        self.save_event(
            info,
            event_type,
            action_taken,
            details.as_deref(),
            &detections,
        )
        .await
    }

    async fn handle_disconnect(&self, info: &UsbDeviceInfo) -> Result<()> {
        info!(
            "USB device disconnected: {}:{} ({:?})",
            info.vid, info.pid, info.serial_number
        );
        self.save_event(info, EventType::Disconnected, "disconnected", None, &[])
            .await?;
        Ok(())
    }

    /// Stores an event together with its BadUSB findings
    async fn save_event(
        &self,
        info: &UsbDeviceInfo,
        event_type: EventType,
        action_taken: &str,
        details: Option<&str>,
        detections: &[BadUsbDetection],
    ) -> Result<Uuid> {
        let event_id = Uuid::new_v4();
        let mut tx = self.pool.begin().await?;

        sqlx::query(
            r#"
            INSERT INTO device_events
            (id, event_type, vid, pid, serial_number, device_class, device_subclass, device_protocol,
             manufacturer, product, interfaces_json, action_taken, user_name, computer_name, details)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(event_id.to_string())
        .bind(event_type.as_str())
        .bind(&info.vid)
        .bind(&info.pid)
        .bind(&info.serial_number)
        .bind(format!("0x{:02X}", info.device_class))
        .bind(format!("0x{:02X}", info.device_subclass))
        .bind(format!("0x{:02X}", info.device_protocol))
        .bind(&info.manufacturer)
        .bind(&info.product)
        .bind(sqlx::types::Json(&info.interfaces))
        .bind(action_taken)
        .bind(whoami::username())
        .bind(whoami::devicename())
        .bind(details)
        .execute(&mut *tx)
        .await?;

        for detection in detections {
            sqlx::query(
                r#"
                INSERT INTO badusb_detections
                (id, event_id, expected_class, actual_class, expected_subclass, actual_subclass, description)
                VALUES (?, ?, ?, ?, ?, ?, ?)
                "#,
            )
            .bind(detection.id.to_string())
            .bind(event_id.to_string())
            .bind(&detection.expected_class)
            .bind(&detection.actual_class)
            .bind(&detection.expected_subclass)
            .bind(&detection.actual_subclass)
            .bind(&detection.description)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(event_id)
    }

    /// Applies an administrator decision to a quarantined device
    pub async fn decide(
        &self,
        event_id: Uuid,
        decision: Decision,
        decided_by: &str,
        reason: Option<&str>,
    ) -> Result<(), DecisionError> {
        let event = sqlx::query(
            "SELECT vid, pid, serial_number, details, action_taken FROM device_events WHERE id = ?",
        )
        .bind(event_id.to_string())
        .fetch_optional(&self.pool)
        .await?
        .ok_or(DecisionError::NotFound)?;

        if event
            .try_get::<Option<String>, _>("action_taken")?
            .as_deref()
            != Some("quarantined")
        {
            return Err(DecisionError::NotPending);
        }

        if let Decision::Whitelist = decision {
            self.whitelist
                .add(
                    WhitelistInput {
                        vid: event.try_get("vid")?,
                        pid: event.try_get("pid")?,
                        serial_number: event.try_get("serial_number")?,
                        description: match reason {
                            Some(reason) => Some(reason.to_string()),
                            None => event.try_get("details")?,
                        },
                    },
                    Some(decided_by.to_string()),
                )
                .await
                .map_err(|e| DecisionError::Other(e.into()))?;
        }

        let action = decision.event_type().as_str();
        let mut tx = self.pool.begin().await?;

        // The condition makes two simultaneous decisions on one event impossible
        let updated = sqlx::query(
            "UPDATE device_events SET action_taken = ? WHERE id = ? AND action_taken = 'quarantined'",
        )
        .bind(action)
        .bind(event_id.to_string())
        .execute(&mut *tx)
        .await?;
        if updated.rows_affected() == 0 {
            return Err(DecisionError::NotPending);
        }

        sqlx::query(
            "INSERT INTO quarantine_decisions (id, event_id, decision, decided_by, reason) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(event_id.to_string())
        .bind(decision.as_str())
        .bind(decided_by)
        .bind(reason)
        .execute(&mut *tx)
        .await?;

        // The decision itself is an event in the audit log
        sqlx::query(
            r#"
            INSERT INTO device_events
            (id, event_type, vid, pid, serial_number, device_class, device_subclass, device_protocol,
             manufacturer, product, interfaces_json, action_taken, user_name, computer_name, details)
            SELECT ?, ?, vid, pid, serial_number, device_class, device_subclass, device_protocol,
                   manufacturer, product, interfaces_json, ?, ?, computer_name, ?
            FROM device_events WHERE id = ?
            "#,
        )
        .bind(Uuid::new_v4().to_string())
        .bind(action)
        .bind(action)
        .bind(decided_by)
        .bind(reason)
        .bind(event_id.to_string())
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }
}

/// Blocking enumeration of the USB bus. Already known devices are not opened again.
fn enumerate(known: &HashMap<String, UsbDeviceInfo>) -> Result<HashMap<String, UsbDeviceInfo>> {
    let context = Context::new()?;
    let mut current = HashMap::new();

    for device in context.devices()?.iter() {
        // Root hubs are part of the computer, not something that was plugged in
        if device.port_number() == 0 {
            continue;
        }
        let Ok(descriptor) = device.device_descriptor() else {
            continue;
        };
        // Bus and address tell apart identical devices without a serial number
        let key = format!(
            "{}:{}:{:04X}:{:04X}",
            device.bus_number(),
            device.address(),
            descriptor.vendor_id(),
            descriptor.product_id()
        );
        let info = match known.get(&key) {
            Some(info) => info.clone(),
            None => device_info(&device, &descriptor),
        };
        current.insert(key, info);
    }

    Ok(current)
}

fn device_info(device: &Device<Context>, descriptor: &rusb::DeviceDescriptor) -> UsbDeviceInfo {
    let handle = device.open().ok();
    let read_string = |index: Option<u8>| -> Option<String> {
        let text = handle.as_ref()?.read_string_descriptor_ascii(index?).ok()?;
        let text = text.trim_matches(|c: char| c.is_whitespace() || c == '\0');
        (!text.is_empty()).then(|| text.to_string())
    };

    let mut interfaces = Vec::new();
    if let Ok(config) = device.active_config_descriptor() {
        for interface in config.interfaces() {
            // Alternate settings describe the same interface, counting each one
            // would report ordinary webcams and headsets as suspicious
            let Some(setting) = interface.descriptors().next() else {
                continue;
            };
            interfaces.push(UsbInterfaceInfo {
                interface_number: setting.interface_number(),
                interface_class: setting.class_code(),
                interface_subclass: setting.sub_class_code(),
                interface_protocol: setting.protocol_code(),
                endpoints: setting
                    .endpoint_descriptors()
                    .map(|endpoint| UsbEndpointInfo {
                        address: endpoint.address(),
                        attributes: endpoint.transfer_type() as u8,
                        max_packet_size: endpoint.max_packet_size(),
                        interval: endpoint.interval(),
                    })
                    .collect(),
            });
        }
    }

    UsbDeviceInfo {
        vid: format!("{:04X}", descriptor.vendor_id()),
        pid: format!("{:04X}", descriptor.product_id()),
        serial_number: read_string(descriptor.serial_number_string_index()),
        device_class: descriptor.class_code(),
        device_subclass: descriptor.sub_class_code(),
        device_protocol: descriptor.protocol_code(),
        manufacturer: read_string(descriptor.manufacturer_string_index()),
        product: read_string(descriptor.product_string_index()),
        interfaces,
    }
}
