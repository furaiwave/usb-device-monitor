use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::fmt::Hyphenated;
use uuid::Uuid;

// UUID columns are CHAR(36), so they are decoded through the hyphenated text form.

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct WhitelistEntry {
    #[sqlx(try_from = "Hyphenated")]
    pub id: Uuid,
    pub vid: String,
    pub pid: String,
    pub serial_number: Option<String>,
    pub description: Option<String>,
    pub added_by: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WhitelistInput {
    pub vid: String,
    pub pid: String,
    pub serial_number: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct DeviceEvent {
    #[sqlx(try_from = "Hyphenated")]
    pub id: Uuid,
    #[sqlx(try_from = "String")]
    pub event_type: EventType,
    pub vid: String,
    pub pid: String,
    pub serial_number: Option<String>,
    pub device_class: Option<String>,
    pub device_subclass: Option<String>,
    pub device_protocol: Option<String>,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
    pub interfaces_json: Option<serde_json::Value>,
    pub action_taken: Option<String>,
    pub user_name: Option<String>,
    pub computer_name: Option<String>,
    pub details: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EventType {
    Connected,
    Disconnected,
    Blocked,
    Quarantined,
    Approved,
    Whitelisted,
    Suspicious,
}

impl EventType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connected => "connected",
            Self::Disconnected => "disconnected",
            Self::Blocked => "blocked",
            Self::Quarantined => "quarantined",
            Self::Approved => "approved",
            Self::Whitelisted => "whitelisted",
            Self::Suspicious => "suspicious",
        }
    }
}

// sqlx cannot decode a MySQL ENUM column straight into a Rust enum, so it goes through a string
impl TryFrom<String> for EventType {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        [
            Self::Connected,
            Self::Disconnected,
            Self::Blocked,
            Self::Quarantined,
            Self::Approved,
            Self::Whitelisted,
            Self::Suspicious,
        ]
        .into_iter()
        .find(|t| t.as_str() == value)
        .ok_or_else(|| format!("unknown event type: {value}"))
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Decision {
    Approve,
    Block,
    Whitelist,
}

impl Decision {
    /// Value of `quarantine_decisions.decision`
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Approve => "approve",
            Self::Block => "block",
            Self::Whitelist => "whitelist",
        }
    }

    /// Event logged when the decision is taken
    pub fn event_type(self) -> EventType {
        match self {
            Self::Approve => EventType::Approved,
            Self::Block => EventType::Blocked,
            Self::Whitelist => EventType::Whitelisted,
        }
    }
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct BadUsbDetection {
    #[sqlx(try_from = "Hyphenated")]
    pub id: Uuid,
    #[sqlx(try_from = "Hyphenated")]
    pub event_id: Uuid,
    pub expected_class: Option<String>,
    pub actual_class: Option<String>,
    pub expected_subclass: Option<String>,
    pub actual_subclass: Option<String>,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UsbDeviceInfo {
    pub vid: String,
    pub pid: String,
    pub serial_number: Option<String>,
    pub device_class: u8,
    pub device_subclass: u8,
    pub device_protocol: u8,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
    pub interfaces: Vec<UsbInterfaceInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UsbInterfaceInfo {
    pub interface_number: u8,
    pub interface_class: u8,
    pub interface_subclass: u8,
    pub interface_protocol: u8,
    pub endpoints: Vec<UsbEndpointInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UsbEndpointInfo {
    pub address: u8,
    pub attributes: u8,
    pub max_packet_size: u16,
    pub interval: u8,
}

/// A device that is plugged in right now
#[derive(Debug, Clone, Serialize)]
pub struct ConnectedDevice {
    pub id: String,
    #[serde(flatten)]
    pub info: UsbDeviceInfo,
    pub event_id: Uuid,
    pub status: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }
    pub fn err(error: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(error),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub limit: u32,
    pub offset: u32,
}
