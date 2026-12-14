use anyhow::{Context, Result};
use config::{Config as ConfigBuilder, Environment, File};
use serde::Deserialize;
use std::env;
use std::str::FromStr;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub database_url: String,
    pub api_addr: String,
    pub log_level: String,
    pub quarantine_enabled: bool,
    pub auto_block_suspicious: bool,
    pub scan_interval: u64,
}

impl Config {
    pub fn load() -> Result<Self> {
        // Defaults < optional config file < USB_MONITOR__* < plain variables from .env
        let config = ConfigBuilder::builder()
            .set_default(
                "database_url",
                "mysql://usb_monitor:usb_monitor@localhost:3306/usb_monitor",
            )?
            // The API has no authentication, so it must not be exposed by default
            .set_default("api_addr", "127.0.0.1:8080")?
            .set_default("log_level", "info")?
            .set_default("quarantine_enabled", true)?
            .set_default("auto_block_suspicious", true)?
            .set_default("scan_interval", 2)?
            .add_source(File::with_name("config").required(false))
            .add_source(Environment::with_prefix("USB_MONITOR").separator("__"))
            .build()?;

        let mut cfg: Config = config.try_deserialize()?;

        override_from_env("DATABASE_URL", &mut cfg.database_url)?;
        override_from_env("API_ADDR", &mut cfg.api_addr)?;
        override_from_env("RUST_LOG", &mut cfg.log_level)?;
        override_from_env("QUARANTINE_ENABLED", &mut cfg.quarantine_enabled)?;
        override_from_env("AUTO_BLOCK_SUSPICIOUS", &mut cfg.auto_block_suspicious)?;
        override_from_env("SCAN_INTERVAL", &mut cfg.scan_interval)?;
        cfg.scan_interval = cfg.scan_interval.max(1);

        Ok(cfg)
    }
}

fn override_from_env<T>(name: &str, target: &mut T) -> Result<()>
where
    T: FromStr,
    T::Err: std::error::Error + Send + Sync + 'static,
{
    if let Ok(value) = env::var(name) {
        *target = value
            .trim()
            .parse()
            .with_context(|| format!("invalid value for {name}: {value:?}"))?;
    }
    Ok(())
}
