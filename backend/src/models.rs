use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct WhitelistEntry {
    pub id: Uuid,
    pub vid: String,
    pub pid: String,
    pub serial_number: Option<String>,
    pub description: Option<String>,
    pub added_by: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWhitelistEntry {
    pub vid: String,
    pub pid: String,
    pub serial_number: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DeviceEvent {
    pub id: Uuid,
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

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "ENUM", rename_all = "lowercase")]
pub enum EventType {
    Connected,
    Disconnected,
    Blocked,
    Quarantined,
    Approved,
    Whitelisted,
    Suspicious,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDeviceEvent {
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
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct QuarantineDecision {
    pub id: Uuid,
    pub event_id: Uuid,
    pub decision: QuarantineDecisionType,
    pub decided_by: Option<String>,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "ENUM", rename_all = "lowercase")]
pub enum QuarantineDecisionType {
    Approve,
    Block,
    Whitelist,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BadUsbDetection {
    pub id: Uuid,
    pub event_id: Uuid,
    pub expected_class: Option<String>,
    pub actual_class: Option<String>,
    pub expected_subclass: Option<String>,
    pub actual_subclass: Option<String>,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbInterfaceInfo {
    pub interface_number: u8,
    pub interface_class: u8,
    pub interface_subclass: u8,
    pub interface_protocol: u8,
    pub endpoints: Vec<UsbEndpointInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbEndpointInfo {
    pub address: u8,
    pub attributes: u8,
    pub max_packet_size: u16,
    pub interval: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventFilter {
    pub event_type: Option<EventType>,
    pub vid: Option<String>,
    pub pid: Option<String>,
    pub serial_number: Option<String>,
    pub user_name: Option<String>,
    pub date_from: Option<DateTime<Utc>>,
    pub date_to: Option<DateTime<Utc>>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self { success: true, data: Some(data), error: None }
    }
    pub fn err(error: String) -> Self {
        Self { success: false, data: None, error: Some(error) }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub limit: u32,
    pub offset: u32,
}