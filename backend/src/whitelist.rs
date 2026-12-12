use anyhow::Result;
use sqlx::MySqlPool;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tracing::{debug, info, warn};
use uuid::Uuid;

use crate::models::{WhitelistEntry, CreateWhitelistEntry};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DeviceKey {
    pub vid: String,
    pub pid: String,
    pub serial_number: Option<String>,
}

impl DeviceKey {
    pub fn new(vid: String, pid: String, serial_number: Option<String>) -> Self {
        Self {
            vid: vid.to_uppercase(),
            pid: pid.to_uppercase(),
            serial_number: serial_number.map(|s| s.to_uppercase()),
        }
    }

    pub fn matches(&self, other: &DeviceKey) -> bool {
        self.vid == other.vid 
            && self.pid == other.pid 
            && self.serial_number == other.serial_number
    }

    pub fn matches_wildcard_serial(&self, other: &DeviceKey) -> bool {
        self.vid == other.vid 
            && self.pid == other.pid 
            && (self.serial_number.is_none() || self.serial_number == other.serial_number)
    }
}

pub struct WhitelistManager {
    pool: MySqlPool,
    cache: Arc<RwLock<HashMap<DeviceKey, WhitelistEntry>>>,
}

impl WhitelistManager {
    pub fn new(pool: MySqlPool) -> Self {
        Self {
            pool,
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn initialize(&self) -> Result<()> {
        self.refresh_cache().await
    }

    pub async fn refresh_cache(&self) -> Result<()> {
        let entries = sqlx::query_as::<_, WhitelistEntry>(
            "SELECT * FROM whitelist"
        )
        .fetch_all(&self.pool)
        .await?;

        let mut cache = self.cache.write().unwrap();
        cache.clear();
        for entry in entries {
            let key = DeviceKey::new(
                entry.vid.clone(),
                entry.pid.clone(),
                entry.serial_number.clone(),
            );
            cache.insert(key, entry);
        }
        debug!("Whitelist cache refreshed: {} entries", cache.len());
        Ok(())
    }

    pub fn is_allowed(&self, vid: &str, pid: &str, serial: Option<&str>) -> bool {
        let key = DeviceKey::new(vid.to_string(), pid.to_string(), serial.map(|s| s.to_string()));
        let cache = self.cache.read().unwrap();
        
        // Exact match (with serial)
        if cache.contains_key(&key) {
            return true;
        }
        
        // Wildcard serial match (entry without serial allows any serial)
        let wildcard_key = DeviceKey::new(vid.to_string(), pid.to_string(), None);
        if cache.contains_key(&wildcard_key) {
            return true;
        }
        
        false
    }

    pub fn get_entry(&self, vid: &str, pid: &str, serial: Option<&str>) -> Option<WhitelistEntry> {
        let key = DeviceKey::new(vid.to_string(), pid.to_string(), serial.map(|s| s.to_string()));
        let cache = self.cache.read().unwrap();
        
        if let Some(entry) = cache.get(&key) {
            return Some(entry.clone());
        }
        
        let wildcard_key = DeviceKey::new(vid.to_string(), pid.to_string(), None);
        cache.get(&wildcard_key).cloned()
    }

    pub async fn add(&self, entry: CreateWhitelistEntry, added_by: Option<String>) -> Result<WhitelistEntry> {
        let id = Uuid::new_v4();
        let now = chrono::Utc::now();

        let whitelist_entry = WhitelistEntry {
            id,
            vid: entry.vid.to_uppercase(),
            pid: entry.pid.to_uppercase(),
            serial_number: entry.serial_number.map(|s| s.to_uppercase()),
            description: entry.description,
            added_by,
            created_at: now,
            updated_at: now,
        };

        sqlx::query(
            r#"
            INSERT INTO whitelist (id, vid, pid, serial_number, description, added_by, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?)
            ON DUPLICATE KEY UPDATE
                description = VALUES(description),
                added_by = VALUES(added_by),
                updated_at = VALUES(updated_at)
            "#
        )
        .bind(whitelist_entry.id.to_string())
        .bind(&whitelist_entry.vid)
        .bind(&whitelist_entry.pid)
        .bind(&whitelist_entry.serial_number)
        .bind(&whitelist_entry.description)
        .bind(&whitelist_entry.added_by)
        .bind(whitelist_entry.created_at)
        .bind(whitelist_entry.updated_at)
        .execute(&self.pool)
        .await?;

        self.refresh_cache().await?;
        info!("Added whitelist entry: {}:{} ({:?})", whitelist_entry.vid, whitelist_entry.pid, whitelist_entry.serial_number);
        Ok(whitelist_entry)
    }

    pub async fn remove(&self, id: Uuid) -> Result<bool> {
        let result = sqlx::query("DELETE FROM whitelist WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        if result.rows_affected() > 0 {
            self.refresh_cache().await?;
            info!("Removed whitelist entry: {}", id);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub async fn list(&self) -> Result<Vec<WhitelistEntry>> {
        let entries = sqlx::query_as::<_, WhitelistEntry>(
            "SELECT * FROM whitelist ORDER BY created_at DESC"
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(entries)
    }

    pub fn cache_size(&self) -> usize {
        self.cache.read().unwrap().len()
    }
}