use anyhow::Result;
use config::{Config as ConfigBuilder, Environment, File};
use serde::Deserialize;
use std::env;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub database_url: String,
    pub api_addr: String,
    pub log_level: String,
    pub quarantine_enabled: bool,
    pub auto_block_suspicious: bool,
}

impl Config {
    pub fn load() -> Result<Self> {
        // Load .env file if exists
        dotenvy::dotenv().ok();

        let config = ConfigBuilder::builder()
            .add_source(File::with_name("config").required(false))
            .add_source(Environment::with_prefix("USB_MONITOR").separator("__"))
            .build()?;

        let mut cfg: Config = config.try_deserialize()?;

        // Override with environment variables if set
        if let Ok(url) = env::var("DATABASE_URL") {
            cfg.database_url = url;
        }
        if let Ok(addr) = env::var("API_ADDR") {
            cfg.api_addr = addr;
        }
        if let Ok(level) = env::var("RUST_LOG") {
            cfg.log_level = level;
        }

        Ok(cfg)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            database_url: "mysql://usb_monitor:usb_monitor@localhost:3306/usb_monitor".to_string(),
            api_addr: "0.0.0.0:8080".to_string(),
            log_level: "info".to_string(),
            quarantine_enabled: true,
            auto_block_suspicious: true,
        }
    }
}