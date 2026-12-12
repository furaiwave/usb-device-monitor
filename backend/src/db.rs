use anyhow::Result;
use sqlx::{MySql, Pool, MySqlPool};
use tracing::{info, error};

pub type DbPool = Pool<MySql>;

pub struct Database {
    pool: DbPool,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = MySqlPool::connect(database_url).await?;
        info!("Database connection established");
        Ok(Self { pool })
    }

    pub fn pool(&self) -> &DbPool {
        &self.pool
    }

    pub async fn migrate(&self) -> Result<()> {
        info!("Running database migrations");
        
        // Create tables
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS `whitelist` (
                `id` CHAR(36) NOT NULL PRIMARY KEY,
                `vid` VARCHAR(4) NOT NULL,
                `pid` VARCHAR(4) NOT NULL,
                `serial_number` VARCHAR(255),
                `description` VARCHAR(512),
                `added_by` VARCHAR(255),
                `created_at` TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                `updated_at` TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
                UNIQUE KEY `uk_vid_pid_serial` (`vid`, `pid`, `serial_number`)
            ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
            "#
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS `device_events` (
                `id` CHAR(36) NOT NULL PRIMARY KEY,
                `event_type` ENUM('connected', 'disconnected', 'blocked', 'quarantined', 'approved', 'whitelisted', 'suspicious') NOT NULL,
                `vid` VARCHAR(4) NOT NULL,
                `pid` VARCHAR(4) NOT NULL,
                `serial_number` VARCHAR(255),
                `device_class` VARCHAR(50),
                `device_subclass` VARCHAR(50),
                `device_protocol` VARCHAR(50),
                `manufacturer` VARCHAR(255),
                `product` VARCHAR(255),
                `interfaces_json` JSON,
                `action_taken` VARCHAR(50),
                `user_name` VARCHAR(255),
                `computer_name` VARCHAR(255),
                `details` TEXT,
                `created_at` TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                INDEX `idx_event_type` (`event_type`),
                INDEX `idx_vid_pid` (`vid`, `pid`),
                INDEX `idx_created_at` (`created_at`),
                INDEX `idx_serial` (`serial_number`)
            ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
            "#
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS `quarantine_decisions` (
                `id` CHAR(36) NOT NULL PRIMARY KEY,
                `event_id` CHAR(36) NOT NULL,
                `decision` ENUM('approve', 'block', 'whitelist') NOT NULL,
                `decided_by` VARCHAR(255),
                `reason` TEXT,
                `created_at` TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (`event_id`) REFERENCES `device_events`(`id`) ON DELETE CASCADE
            ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
            "#
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS `badusb_detections` (
                `id` CHAR(36) NOT NULL PRIMARY KEY,
                `event_id` CHAR(36) NOT NULL,
                `expected_class` VARCHAR(50),
                `actual_class` VARCHAR(50),
                `expected_subclass` VARCHAR(50),
                `actual_subclass` VARCHAR(50),
                `description` TEXT,
                `created_at` TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (`event_id`) REFERENCES `device_events`(`id`) ON DELETE CASCADE,
                INDEX `idx_event_id` (`event_id`)
            ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
            "#
        )
        .execute(&self.pool)
        .await?;

        info!("Database migrations completed");
        Ok(())
    }
}