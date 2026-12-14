use anyhow::Result;
use sqlx::MySqlPool;
use std::collections::HashMap;
use std::sync::RwLock;
use tracing::{debug, info};
use uuid::Uuid;

use crate::models::{WhitelistEntry, WhitelistInput};

#[derive(Debug, thiserror::Error)]
pub enum WhitelistError {
    #[error("{0} must be exactly 4 hexadecimal digits")]
    InvalidId(&'static str),
    #[error("Whitelist entry not found")]
    NotFound,
    #[error("An entry for this VID/PID/serial number already exists")]
    Duplicate,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct DeviceKey {
    vid: String,
    pid: String,
    serial_number: Option<String>,
}

impl DeviceKey {
    fn new(vid: &str, pid: &str, serial_number: Option<&str>) -> Self {
        Self {
            vid: vid.to_uppercase(),
            pid: pid.to_uppercase(),
            serial_number: serial_number.map(str::to_uppercase),
        }
    }
}

/// Upper-cases the ids and turns an empty serial number into "any serial"
fn normalize(mut entry: WhitelistInput) -> Result<WhitelistInput, WhitelistError> {
    for (name, value) in [("VID", &mut entry.vid), ("PID", &mut entry.pid)] {
        *value = value.trim().to_uppercase();
        if value.len() != 4 || !value.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(WhitelistError::InvalidId(name));
        }
    }
    entry.serial_number = entry
        .serial_number
        .map(|s| s.trim().to_uppercase())
        .filter(|s| !s.is_empty());
    entry.description = entry.description.filter(|s| !s.trim().is_empty());
    Ok(entry)
}

pub struct WhitelistManager {
    pool: MySqlPool,
    cache: RwLock<HashMap<DeviceKey, WhitelistEntry>>,
}

impl WhitelistManager {
    pub fn new(pool: MySqlPool) -> Self {
        Self {
            pool,
            cache: RwLock::new(HashMap::new()),
        }
    }

    pub async fn initialize(&self) -> Result<()> {
        self.refresh_cache().await?;
        Ok(())
    }

    async fn refresh_cache(&self) -> Result<(), sqlx::Error> {
        let entries = sqlx::query_as::<_, WhitelistEntry>("SELECT * FROM whitelist")
            .fetch_all(&self.pool)
            .await?;

        let mut cache = self.cache.write().unwrap();
        cache.clear();
        for entry in entries {
            let key = DeviceKey::new(&entry.vid, &entry.pid, entry.serial_number.as_deref());
            cache.insert(key, entry);
        }
        debug!("Whitelist cache refreshed: {} entries", cache.len());
        Ok(())
    }

    /// An entry without a serial number allows any serial of that VID/PID
    pub fn is_allowed(&self, vid: &str, pid: &str, serial: Option<&str>) -> bool {
        let cache = self.cache.read().unwrap();
        cache.contains_key(&DeviceKey::new(vid, pid, serial))
            || cache.contains_key(&DeviceKey::new(vid, pid, None))
    }

    /// MySQL unique keys ignore NULL, so duplicates of wildcard entries are checked here
    async fn find_id(&self, entry: &WhitelistInput) -> Result<Option<String>, sqlx::Error> {
        sqlx::query_scalar(
            "SELECT id FROM whitelist WHERE vid = ? AND pid = ? AND serial_number <=> ? LIMIT 1",
        )
        .bind(&entry.vid)
        .bind(&entry.pid)
        .bind(&entry.serial_number)
        .fetch_optional(&self.pool)
        .await
    }

    async fn get(&self, id: &str) -> Result<WhitelistEntry, WhitelistError> {
        sqlx::query_as::<_, WhitelistEntry>("SELECT * FROM whitelist WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(WhitelistError::NotFound)
    }

    /// Adds an entry, or updates the description if the device is already listed
    pub async fn add(
        &self,
        entry: WhitelistInput,
        added_by: Option<String>,
    ) -> Result<WhitelistEntry, WhitelistError> {
        let entry = normalize(entry)?;
        let id = match self.find_id(&entry).await? {
            Some(id) => {
                sqlx::query("UPDATE whitelist SET description = ?, added_by = ? WHERE id = ?")
                    .bind(&entry.description)
                    .bind(&added_by)
                    .bind(&id)
                    .execute(&self.pool)
                    .await?;
                id
            }
            None => {
                let id = Uuid::new_v4().to_string();
                sqlx::query(
                    "INSERT INTO whitelist (id, vid, pid, serial_number, description, added_by) VALUES (?, ?, ?, ?, ?, ?)",
                )
                .bind(&id)
                .bind(&entry.vid)
                .bind(&entry.pid)
                .bind(&entry.serial_number)
                .bind(&entry.description)
                .bind(&added_by)
                .execute(&self.pool)
                .await?;
                id
            }
        };

        self.refresh_cache().await?;
        info!(
            "Added whitelist entry: {}:{} ({:?})",
            entry.vid, entry.pid, entry.serial_number
        );
        self.get(&id).await
    }

    pub async fn update(
        &self,
        id: Uuid,
        entry: WhitelistInput,
    ) -> Result<WhitelistEntry, WhitelistError> {
        let entry = normalize(entry)?;
        let id = id.to_string();
        self.get(&id).await?;
        if self.find_id(&entry).await?.is_some_and(|other| other != id) {
            return Err(WhitelistError::Duplicate);
        }

        sqlx::query(
            "UPDATE whitelist SET vid = ?, pid = ?, serial_number = ?, description = ? WHERE id = ?",
        )
        .bind(&entry.vid)
        .bind(&entry.pid)
        .bind(&entry.serial_number)
        .bind(&entry.description)
        .bind(&id)
        .execute(&self.pool)
        .await?;

        self.refresh_cache().await?;
        info!("Updated whitelist entry: {}", id);
        self.get(&id).await
    }

    pub async fn remove(&self, id: Uuid) -> Result<(), WhitelistError> {
        let result = sqlx::query("DELETE FROM whitelist WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(WhitelistError::NotFound);
        }
        self.refresh_cache().await?;
        info!("Removed whitelist entry: {}", id);
        Ok(())
    }

    pub async fn list(&self) -> Result<Vec<WhitelistEntry>, WhitelistError> {
        Ok(
            sqlx::query_as::<_, WhitelistEntry>("SELECT * FROM whitelist ORDER BY created_at DESC")
                .fetch_all(&self.pool)
                .await?,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(vid: &str, pid: &str, serial: Option<&str>) -> WhitelistInput {
        WhitelistInput {
            vid: vid.into(),
            pid: pid.into(),
            serial_number: serial.map(Into::into),
            description: None,
        }
    }

    #[test]
    fn normalizes_ids_and_empty_serial() {
        let entry = normalize(input(" 046d", "c52b", Some("  "))).unwrap();
        assert_eq!((entry.vid.as_str(), entry.pid.as_str()), ("046D", "C52B"));
        assert_eq!(entry.serial_number, None);
    }

    #[test]
    fn rejects_malformed_ids() {
        assert!(normalize(input("46D", "C52B", None)).is_err());
        assert!(normalize(input("046D", "XXXX", None)).is_err());
    }
}
