use axum::{
    extract::{Query, State, Path},
    http::StatusCode,
    response::Json,
    routing::{get, post, put, delete},
    Router,
};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use std::sync::Arc;
use tracing::{error, info};
use uuid::Uuid;

use crate::badusb::BadUsbDetector;
use crate::models::{
    ApiResponse, BadUsbDetection, CreateDeviceEvent, CreateWhitelistEntry, DeviceEvent, 
    EventFilter, EventType, PaginatedResponse, QuarantineDecision, QuarantineDecisionType,
    WhitelistEntry
};
use crate::usb_monitor::UsbMonitor;
use crate::whitelist::WhitelistManager;

#[derive(Clone)]
pub struct AppState {
    pub pool: MySqlPool,
    pub whitelist: Arc<WhitelistManager>,
    pub badusb_detector: Arc<BadUsbDetector>,
    pub usb_monitor: Arc<UsbMonitor>,
}

pub async fn start_api_server(
    addr: String,
    pool: MySqlPool,
    whitelist: Arc<WhitelistManager>,
    badusb_detector: Arc<BadUsbDetector>,
) -> anyhow::Result<()> {
    let usb_monitor = Arc::new(UsbMonitor::new(
        pool.clone(),
        whitelist.clone(),
        badusb_detector.clone(),
        crate::config::Config::default(),
    ).0);

    let state = AppState {
        pool,
        whitelist,
        badusb_detector,
        usb_monitor,
    };

    let app = Router::new()
        // Health check
        .route("/health", get(health_check))
        // Whitelist endpoints
        .route("/api/whitelist", get(list_whitelist))
        .route("/api/whitelist", post(add_whitelist))
        .route("/api/whitelist/:id", delete(remove_whitelist))
        // Events endpoints
        .route("/api/events", get(list_events))
        .route("/api/events/:id", get(get_event))
        .route("/api/events/stats", get(event_stats))
        // Quarantine decisions
        .route("/api/quarantine/:id/approve", post(approve_quarantine))
        .route("/api/quarantine/:id/block", post(block_quarantine))
        .route("/api/quarantine/:id/whitelist", post(whitelist_quarantine))
        // BadUSB detections
        .route("/api/badusb/:event_id", get(get_badusb_detections))
        // Real-time events (Server-Sent Events)
        .route("/api/events/stream", get(event_stream))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    info!("API server listening on {}", addr);
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health_check() -> Json<ApiResponse<serde_json::Value>> {
    Json(ApiResponse::ok(serde_json::json!({"status": "ok"})))
}

// ===== Whitelist Endpoints =====

async fn list_whitelist(State(state): State<AppState>) -> Json<ApiResponse<Vec<WhitelistEntry>>> {
    match state.whitelist.list().await {
        Ok(entries) => Json(ApiResponse::ok(entries)),
        Err(e) => {
            error!("Failed to list whitelist: {}", e);
            Json(ApiResponse::err(e.to_string()))
        }
    }
}

#[derive(Deserialize)]
struct AddWhitelistRequest {
    vid: String,
    pid: String,
    serial_number: Option<String>,
    description: Option<String>,
}

async fn add_whitelist(
    State(state): State<AppState>,
    Json(payload): Json<AddWhitelistRequest>,
) -> Json<ApiResponse<WhitelistEntry>> {
    let entry = CreateWhitelistEntry {
        vid: payload.vid,
        pid: payload.pid,
        serial_number: payload.serial_number,
        description: payload.description,
    };
    
    match state.whitelist.add(entry, Some("api".to_string())).await {
        Ok(entry) => Json(ApiResponse::ok(entry)),
        Err(e) => {
            error!("Failed to add whitelist entry: {}", e);
            Json(ApiResponse::err(e.to_string()))
        }
    }
}

async fn remove_whitelist(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Json<ApiResponse<bool>> {
    match state.whitelist.remove(id).await {
        Ok(removed) => Json(ApiResponse::ok(removed)),
        Err(e) => {
            error!("Failed to remove whitelist entry: {}", e);
            Json(ApiResponse::err(e.to_string()))
        }
    }
}

// ===== Events Endpoints =====

#[derive(Deserialize)]
struct EventsQuery {
    event_type: Option<String>,
    vid: Option<String>,
    pid: Option<String>,
    serial_number: Option<String>,
    user_name: Option<String>,
    date_from: Option<String>,
    date_to: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
}

async fn list_events(
    State(state): State<AppState>,
    Query(query): Query<EventsQuery>,
) -> Json<ApiResponse<PaginatedResponse<DeviceEvent>>> {
    let limit = query.limit.unwrap_or(50).min(1000);
    let offset = query.offset.unwrap_or(0);

    let mut sql = "SELECT * FROM device_events WHERE 1=1".to_string();
    let mut count_sql = "SELECT COUNT(*) FROM device_events WHERE 1=1".to_string();
    let mut bindings: Vec<String> = Vec::new();

    if let Some(event_type) = &query.event_type {
        sql.push_str(" AND event_type = ?");
        count_sql.push_str(" AND event_type = ?");
        bindings.push(event_type.clone());
    }
    if let Some(vid) = &query.vid {
        sql.push_str(" AND vid = ?");
        count_sql.push_str(" AND vid = ?");
        bindings.push(vid.clone());
    }
    if let Some(pid) = &query.pid {
        sql.push_str(" AND pid = ?");
        count_sql.push_str(" AND pid = ?");
        bindings.push(pid.clone());
    }
    if let Some(serial) = &query.serial_number {
        sql.push_str(" AND serial_number = ?");
        count_sql.push_str(" AND serial_number = ?");
        bindings.push(serial.clone());
    }
    if let Some(user) = &query.user_name {
        sql.push_str(" AND user_name = ?");
        count_sql.push_str(" AND user_name = ?");
        bindings.push(user.clone());
    }
    if let Some(date_from) = &query.date_from {
        sql.push_str(" AND created_at >= ?");
        count_sql.push_str(" AND created_at >= ?");
        bindings.push(date_from.clone());
    }
    if let Some(date_to) = &query.date_to {
        sql.push_str(" AND created_at <= ?");
        count_sql.push_str(" AND created_at <= ?");
        bindings.push(date_to.clone());
    }

    sql.push_str(" ORDER BY created_at DESC LIMIT ? OFFSET ?");

    // Execute count query
    let mut count_query = sqlx::query_scalar::<_, i64>(&count_sql);
    for b in &bindings {
        count_query = count_query.bind(b);
    }
    let total: i64 = match count_query.fetch_one(&state.pool).await {
        Ok(c) => c,
        Err(e) => {
            error!("Failed to count events: {}", e);
            return Json(ApiResponse::err(e.to_string()));
        }
    };

    // Execute data query
    let mut data_query = sqlx::query_as::<_, DeviceEvent>(&sql);
    for b in &bindings {
        data_query = data_query.bind(b);
    }
    data_query = data_query.bind(limit).bind(offset);

    match data_query.fetch_all(&state.pool).await {
        Ok(events) => Json(ApiResponse::ok(PaginatedResponse {
            items: events,
            total: total as u64,
            limit,
            offset,
        })),
        Err(e) => {
            error!("Failed to list events: {}", e);
            Json(ApiResponse::err(e.to_string()))
        }
    }
}

async fn get_event(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Json<ApiResponse<DeviceEvent>> {
    match sqlx::query_as::<_, DeviceEvent>("SELECT * FROM device_events WHERE id = ?")
        .bind(id.to_string())
        .fetch_optional(&state.pool)
        .await
    {
        Ok(Some(event)) => Json(ApiResponse::ok(event)),
        Ok(None) => Json(ApiResponse::err("Event not found".to_string())),
        Err(e) => {
            error!("Failed to get event: {}", e);
            Json(ApiResponse::err(e.to_string()))
        }
    }
}

#[derive(Serialize)]
struct EventStats {
    total: i64,
    connected: i64,
    disconnected: i64,
    blocked: i64,
    quarantined: i64,
    suspicious: i64,
    last_24h: i64,
}

async fn event_stats(State(state): State<AppState>) -> Json<ApiResponse<EventStats>> {
    let stats = EventStats {
        total: sqlx::query_scalar("SELECT COUNT(*) FROM device_events")
            .fetch_one(&state.pool).await.unwrap_or(0),
        connected: sqlx::query_scalar("SELECT COUNT(*) FROM device_events WHERE event_type = 'connected'")
            .fetch_one(&state.pool).await.unwrap_or(0),
        disconnected: sqlx::query_scalar("SELECT COUNT(*) FROM device_events WHERE event_type = 'disconnected'")
            .fetch_one(&state.pool).await.unwrap_or(0),
        blocked: sqlx::query_scalar("SELECT COUNT(*) FROM device_events WHERE event_type = 'blocked'")
            .fetch_one(&state.pool).await.unwrap_or(0),
        quarantined: sqlx::query_scalar("SELECT COUNT(*) FROM device_events WHERE event_type = 'quarantined'")
            .fetch_one(&state.pool).await.unwrap_or(0),
        suspicious: sqlx::query_scalar("SELECT COUNT(*) FROM device_events WHERE event_type = 'suspicious'")
            .fetch_one(&state.pool).await.unwrap_or(0),
        last_24h: sqlx::query_scalar("SELECT COUNT(*) FROM device_events WHERE created_at >= DATE_SUB(NOW(), INTERVAL 24 HOUR)")
            .fetch_one(&state.pool).await.unwrap_or(0),
    };
    Json(ApiResponse::ok(stats))
}

// ===== Quarantine Decisions =====

#[derive(Deserialize)]
struct QuarantineDecisionRequest {
    decided_by: String,
    reason: Option<String>,
}

async fn approve_quarantine(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<QuarantineDecisionRequest>,
) -> Json<ApiResponse<()>> {
    match state.usb_monitor.approve_device(id, payload.decided_by, payload.reason).await {
        Ok(_) => Json(ApiResponse::ok(())),
        Err(e) => {
            error!("Failed to approve device: {}", e);
            Json(ApiResponse::err(e.to_string()))
        }
    }
}

async fn block_quarantine(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<QuarantineDecisionRequest>,
) -> Json<ApiResponse<()>> {
    match state.usb_monitor.block_device(id, payload.decided_by, payload.reason).await {
        Ok(_) => Json(ApiResponse::ok(())),
        Err(e) => {
            error!("Failed to block device: {}", e);
            Json(ApiResponse::err(e.to_string()))
        }
    }
}

async fn whitelist_quarantine(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<QuarantineDecisionRequest>,
) -> Json<ApiResponse<()>> {
    match state.usb_monitor.whitelist_device(id, payload.decided_by, payload.reason).await {
        Ok(_) => Json(ApiResponse::ok(())),
        Err(e) => {
            error!("Failed to whitelist device: {}", e);
            Json(ApiResponse::err(e.to_string()))
        }
    }
}

// ===== BadUSB Detections =====

async fn get_badusb_detections(
    State(state): State<AppState>,
    Path(event_id): Path<Uuid>,
) -> Json<ApiResponse<Vec<BadUsbDetection>>> {
    match sqlx::query_as::<_, BadUsbDetection>(
        "SELECT * FROM badusb_detections WHERE event_id = ? ORDER BY created_at"
    )
    .bind(event_id.to_string())
    .fetch_all(&state.pool)
    .await
    {
        Ok(detections) => Json(ApiResponse::ok(detections)),
        Err(e) => {
            error!("Failed to get BadUSB detections: {}", e);
            Json(ApiResponse::err(e.to_string()))
        }
    }
}

// ===== Event Stream (SSE) =====

async fn event_stream(
    State(_state): State<AppState>,
) -> axum::response::Sse<impl futures::Stream<Item = Result<axum::response::sse::Event, std::convert::Infallible>>> {
    use futures::stream;
    use std::time::Duration;
    
    // For now, return a simple heartbeat stream
    // In production, this would connect to the USB monitor's event channel
    let stream = stream::unfold((), |_| async {
        tokio::time::sleep(Duration::from_secs(30)).await;
        Some((Ok(axum::response::sse::Event::default().comment("heartbeat")), ()))
    });
    
    axum::response::Sse::new(stream).keep_alive(
        axum::response::sse::KeepAlive::new().interval(Duration::from_secs(30))
    )
}