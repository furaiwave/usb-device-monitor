mod config;
mod db;
mod usb_monitor;
mod whitelist;
mod badusb;
mod api;
mod models;

use anyhow::Result;
use std::sync::Arc;
use tracing::{error, info};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::Config;
use crate::db::Database;
use crate::usb_monitor::UsbMonitor;
use crate::api::start_api_server;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info,usb_device_monitor=debug").into(),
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
    
    // Initialize BadUSB detector
    let badusb_detector = Arc::new(badusb::BadUsbDetector::new());

    // Start USB monitor
    let monitor = UsbMonitor::new(
        db.pool().clone(),
        whitelist.clone(),
        badusb_detector.clone(),
        config.clone(),
    );
    
    let monitor_handle = tokio::spawn(async move {
        if let Err(e) = monitor.run().await {
            error!("USB monitor error: {}", e);
        }
    });

    // Start API server
    let api_handle = tokio::spawn(async move {
        if let Err(e) = start_api_server(config.api_addr, db.pool().clone(), whitelist, badusb_detector).await {
            error!("API server error: {}", e);
        }
    });

    // Wait for both tasks
    tokio::select! {
        _ = monitor_handle => {
            error!("USB monitor stopped unexpectedly");
        }
        _ = api_handle => {
            error!("API server stopped unexpectedly");
        }
        _ = tokio::signal::ctrl_c() => {
            info!("Shutdown signal received");
        }
    }

    info!("Shutting down USB Device Monitor Service");
    Ok(())
}