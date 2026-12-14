mod api;
mod badusb;
mod config;
mod db;
mod models;
mod usb_monitor;
mod whitelist;

use anyhow::Result;
use std::sync::Arc;
use tracing::{error, info};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::api::start_api_server;
use crate::config::Config;
use crate::db::Database;
use crate::usb_monitor::UsbMonitor;

#[tokio::main]
async fn main() -> Result<()> {
    // .env has to be loaded before the log filter is built, otherwise RUST_LOG from it is ignored
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info,usb_device_monitor=debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Starting USB Device Monitor Service");

    // Load configuration
    let config = Config::load()?;
    info!("Configuration loaded");

    // Initialize database connection
    let db = Database::new(&config.database_url).await?;
    db.migrate().await?;
    info!("Database connected and migrated");

    // Initialize whitelist manager
    let whitelist = Arc::new(whitelist::WhitelistManager::new(db.pool().clone()));
    whitelist.initialize().await?;

    // Initialize BadUSB detector
    let badusb_detector = Arc::new(badusb::BadUsbDetector::new());

    // The monitor is shared between the scan loop and the API
    let monitor = Arc::new(UsbMonitor::new(
        db.pool().clone(),
        whitelist.clone(),
        badusb_detector,
        config.clone(),
    ));

    let scan_monitor = monitor.clone();
    let monitor_handle = tokio::spawn(async move { scan_monitor.run().await });

    // Start API server
    let pool = db.pool().clone();
    let api_handle =
        tokio::spawn(async move { start_api_server(config, pool, whitelist, monitor).await });

    // Wait for both tasks
    tokio::select! {
        result = monitor_handle => {
            error!("USB monitor stopped unexpectedly: {:?}", result);
            anyhow::bail!("USB monitor stopped");
        }
        result = api_handle => {
            error!("API server stopped unexpectedly: {:?}", result);
            anyhow::bail!("API server stopped");
        }
        _ = tokio::signal::ctrl_c() => {
            info!("Shutdown signal received");
        }
    }

    info!("Shutting down USB Device Monitor Service");
    Ok(())
}
