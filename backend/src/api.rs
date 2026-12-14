use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
    routing::{get, post, put},
    Router,
};
use chrono::{DateTime, Duration as ChronoDuration, DurationRound, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{MySql, MySqlPool, QueryBuilder};
use std::sync::Arc;
use std::time::Instant;
use tracing::{error, info};
use uuid::Uuid;

use crate::config::Config;
use crate::models::{
    ApiResponse, BadUsbDetection, ConnectedDevice, Decision, DeviceEvent, EventType,
    PaginatedResponse, WhitelistEntry, WhitelistInput,
};
use crate::usb_monitor::{DecisionError, UsbMonitor};
use crate::whitelist::{WhitelistError, WhitelistManager};

#[derive(Clone)]
pub struct AppState {
    pool: MySqlPool,
    whitelist: Arc<WhitelistManager>,
    usb_monitor: Arc<UsbMonitor>,
    config: Arc<Config>,
    started_at: Instant,
}

struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        if self.0.is_server_error() {
            error!("API request failed: {}", self.1);
        }
        (self.0, Json(ApiResponse::<()>::err(self.1))).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        Self(StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(e: anyhow::Error) -> Self {
        Self(StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
    }
}

impl From<WhitelistError> for ApiError {
    fn from(e: WhitelistError) -> Self {
        let status = match e {
            WhitelistError::InvalidId(_) => StatusCode::BAD_REQUEST,
            WhitelistError::NotFound => StatusCode::NOT_FOUND,
            WhitelistError::Duplicate => StatusCode::CONFLICT,
            WhitelistError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        Self(status, e.to_string())
    }
}

impl From<DecisionError> for ApiError {
    fn from(e: DecisionError) -> Self {
        let status = match e {
            DecisionError::NotFound => StatusCode::NOT_FOUND,
            DecisionError::NotPending => StatusCode::CONFLICT,
            DecisionError::Other(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        Self(status, e.to_string())
    }
}

type ApiResult<T> = Result<Json<ApiResponse<T>>, ApiError>;

fn ok<T>(data: T) -> ApiResult<T> {
    Ok(Json(ApiResponse::ok(data)))
}

pub async fn start_api_server(
    config: Config,
    pool: MySqlPool,
    whitelist: Arc<WhitelistManager>,
    usb_monitor: Arc<UsbMonitor>,
) -> anyhow::Result<()> {
    let addr = config.api_addr.clone();
    let state = AppState {
        pool,
        whitelist,
        usb_monitor,
        config: Arc::new(config),
        started_at: Instant::now(),
    };

    let app = Router::new()
        // Health check
        .route("/health", get(health_check))
        .route("/api/health", get(health_check))
        // Whitelist endpoints
        .route("/api/whitelist", get(list_whitelist).post(add_whitelist))
        .route(
            "/api/whitelist/:id",
            put(update_whitelist).delete(remove_whitelist),
        )
        // Devices plugged in right now
        .route("/api/devices", get(list_devices))
        // Events endpoints
        .route("/api/events", get(list_events))
        .route("/api/events/stats", get(event_stats))
        .route("/api/events/timeline", get(event_timeline))
        .route("/api/events/:id", get(get_event))
        // Quarantine decisions
        .route("/api/quarantine/:id/approve", post(approve_quarantine))
        .route("/api/quarantine/:id/block", post(block_quarantine))
        .route("/api/quarantine/:id/whitelist", post(whitelist_quarantine))
        // BadUSB detections
        .route("/api/badusb", get(list_badusb_detections))
        .route("/api/badusb/:event_id", get(get_badusb_detections))
        // Effective configuration (read only, without credentials)
        .route("/api/settings", get(get_settings))
        // Real-time events (Server-Sent Events)
        .route("/api/events/stream", get(event_stream))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    info!("API server listening on {}", addr);
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health_check() -> ApiResult<serde_json::Value> {
    ok(serde_json::json!({"status": "ok"}))
}

// ===== Whitelist Endpoints =====

async fn list_whitelist(State(state): State<AppState>) -> ApiResult<Vec<WhitelistEntry>> {
    ok(state.whitelist.list().await?)
}

async fn add_whitelist(
    State(state): State<AppState>,
    Json(payload): Json<WhitelistInput>,
) -> ApiResult<WhitelistEntry> {
    ok(state
        .whitelist
        .add(payload, Some("api".to_string()))
        .await?)
}

async fn update_whitelist(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<WhitelistInput>,
) -> ApiResult<WhitelistEntry> {
    ok(state.whitelist.update(id, payload).await?)
}

async fn remove_whitelist(State(state): State<AppState>, Path(id): Path<Uuid>) -> ApiResult<bool> {
    state.whitelist.remove(id).await?;
    ok(true)
}

// ===== Devices =====

async fn list_devices(State(state): State<AppState>) -> ApiResult<Vec<ConnectedDevice>> {
    ok(state.usb_monitor.connected_devices().await?)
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

/// An empty query parameter means "no filter"
fn non_empty(value: &Option<String>) -> Option<&str> {
    value.as_deref().map(str::trim).filter(|v| !v.is_empty())
}

fn parse_date(value: &Option<String>) -> Result<Option<DateTime<Utc>>, ApiError> {
    non_empty(value)
        .map(|v| {
            DateTime::parse_from_rfc3339(v)
                .map(|d| d.with_timezone(&Utc))
                .map_err(|_| ApiError(StatusCode::BAD_REQUEST, format!("Invalid date: {v}")))
        })
        .transpose()
}

fn push_filters(
    builder: &mut QueryBuilder<'_, MySql>,
    query: &EventsQuery,
    date_from: Option<DateTime<Utc>>,
    date_to: Option<DateTime<Utc>>,
) {
    builder.push(" WHERE 1=1");
    for (column, value) in [
        ("event_type", &query.event_type),
        ("vid", &query.vid),
        ("pid", &query.pid),
        ("serial_number", &query.serial_number),
        ("user_name", &query.user_name),
    ] {
        if let Some(value) = non_empty(value) {
            builder.push(format!(" AND {column} = "));
            builder.push_bind(value.to_string());
        }
    }
    if let Some(date) = date_from {
        builder.push(" AND created_at >= ");
        builder.push_bind(date);
    }
    if let Some(date) = date_to {
        builder.push(" AND created_at <= ");
        builder.push_bind(date);
    }
}

async fn list_events(
    State(state): State<AppState>,
    Query(query): Query<EventsQuery>,
) -> ApiResult<PaginatedResponse<DeviceEvent>> {
    let limit = query.limit.unwrap_or(50).clamp(1, 1000);
    let offset = query.offset.unwrap_or(0);
    let date_from = parse_date(&query.date_from)?;
    let date_to = parse_date(&query.date_to)?;

    let mut count = QueryBuilder::new("SELECT COUNT(*) FROM device_events");
    push_filters(&mut count, &query, date_from, date_to);
    let total: i64 = count.build_query_scalar().fetch_one(&state.pool).await?;

    let mut select = QueryBuilder::new("SELECT * FROM device_events");
    push_filters(&mut select, &query, date_from, date_to);
    select.push(" ORDER BY created_at DESC, id LIMIT ");
    select.push_bind(limit);
    select.push(" OFFSET ");
    select.push_bind(offset);
    let items = select
        .build_query_as::<DeviceEvent>()
        .fetch_all(&state.pool)
        .await?;

    ok(PaginatedResponse {
        items,
        total: total as u64,
        limit,
        offset,
    })
}

async fn get_event(State(state): State<AppState>, Path(id): Path<Uuid>) -> ApiResult<DeviceEvent> {
    match sqlx::query_as::<_, DeviceEvent>("SELECT * FROM device_events WHERE id = ?")
        .bind(id.to_string())
        .fetch_optional(&state.pool)
        .await?
    {
        Some(event) => ok(event),
        None => Err(ApiError(
            StatusCode::NOT_FOUND,
            "Event not found".to_string(),
        )),
    }
}

#[derive(Serialize, sqlx::FromRow)]
struct EventStats {
    total: i64,
    connected: i64,
    disconnected: i64,
    blocked: i64,
    quarantined: i64,
    suspicious: i64,
    last_24h: i64,
}

async fn event_stats(State(state): State<AppState>) -> ApiResult<EventStats> {
    let stats = sqlx::query_as::<_, EventStats>(
        r#"
        SELECT
            COUNT(*) AS total,
            CAST(COALESCE(SUM(event_type = 'connected'), 0) AS SIGNED) AS connected,
            CAST(COALESCE(SUM(event_type = 'disconnected'), 0) AS SIGNED) AS disconnected,
            CAST(COALESCE(SUM(event_type = 'blocked'), 0) AS SIGNED) AS blocked,
            CAST(COALESCE(SUM(event_type = 'quarantined'), 0) AS SIGNED) AS quarantined,
            CAST(COALESCE(SUM(event_type = 'suspicious'), 0) AS SIGNED) AS suspicious,
            CAST(COALESCE(SUM(created_at >= NOW() - INTERVAL 24 HOUR), 0) AS SIGNED) AS last_24h
        FROM device_events
        "#,
    )
    .fetch_one(&state.pool)
    .await?;
    ok(stats)
}

#[derive(Serialize, Clone)]
struct TimelineBucket {
    start: DateTime<Utc>,
    connected: i64,
    disconnected: i64,
    blocked: i64,
    quarantined: i64,
    suspicious: i64,
}

/// Events of the last 24 clock hours in hourly buckets, oldest first
async fn event_timeline(State(state): State<AppState>) -> ApiResult<Vec<TimelineBucket>> {
    // Buckets start on the hour, the last one is the current hour
    let current_hour = Utc::now()
        .duration_trunc(ChronoDuration::hours(1))
        .map_err(anyhow::Error::from)?;
    let from = current_hour - ChronoDuration::hours(23);
    let rows: Vec<(DateTime<Utc>, String)> =
        sqlx::query_as("SELECT created_at, event_type FROM device_events WHERE created_at >= ?")
            .bind(from)
            .fetch_all(&state.pool)
            .await?;

    let mut buckets: Vec<TimelineBucket> = (0..24)
        .map(|i| TimelineBucket {
            start: from + ChronoDuration::hours(i),
            connected: 0,
            disconnected: 0,
            blocked: 0,
            quarantined: 0,
            suspicious: 0,
        })
        .collect();

    for (created_at, event_type) in rows {
        let index = (created_at - from).num_hours().clamp(0, 23) as usize;
        let bucket = &mut buckets[index];
        match EventType::try_from(event_type).map_err(anyhow::Error::msg)? {
            EventType::Connected => bucket.connected += 1,
            EventType::Disconnected => bucket.disconnected += 1,
            EventType::Blocked => bucket.blocked += 1,
            EventType::Quarantined => bucket.quarantined += 1,
            EventType::Suspicious => bucket.suspicious += 1,
            EventType::Approved | EventType::Whitelisted => {}
        }
    }
    ok(buckets)
}

// ===== Quarantine Decisions =====

#[derive(Deserialize)]
struct QuarantineDecisionRequest {
    decided_by: String,
    reason: Option<String>,
}

async fn decide(
    state: AppState,
    id: Uuid,
    decision: Decision,
    payload: QuarantineDecisionRequest,
) -> ApiResult<bool> {
    state
        .usb_monitor
        .decide(
            id,
            decision,
            &payload.decided_by,
            non_empty(&payload.reason),
        )
        .await?;
    ok(true)
}

async fn approve_quarantine(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<QuarantineDecisionRequest>,
) -> ApiResult<bool> {
    decide(state, id, Decision::Approve, payload).await
}

async fn block_quarantine(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<QuarantineDecisionRequest>,
) -> ApiResult<bool> {
    decide(state, id, Decision::Block, payload).await
}

async fn whitelist_quarantine(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<QuarantineDecisionRequest>,
) -> ApiResult<bool> {
    decide(state, id, Decision::Whitelist, payload).await
}

// ===== BadUSB Detections =====

async fn list_badusb_detections(State(state): State<AppState>) -> ApiResult<Vec<BadUsbDetection>> {
    ok(sqlx::query_as::<_, BadUsbDetection>(
        "SELECT * FROM badusb_detections ORDER BY created_at DESC LIMIT 1000",
    )
    .fetch_all(&state.pool)
    .await?)
}

async fn get_badusb_detections(
    State(state): State<AppState>,
    Path(event_id): Path<Uuid>,
) -> ApiResult<Vec<BadUsbDetection>> {
    ok(sqlx::query_as::<_, BadUsbDetection>(
        "SELECT * FROM badusb_detections WHERE event_id = ? ORDER BY created_at",
    )
    .bind(event_id.to_string())
    .fetch_all(&state.pool)
    .await?)
}

// ===== Settings =====

#[derive(Serialize)]
struct Settings {
    quarantine_enabled: bool,
    auto_block_suspicious: bool,
    scan_interval: u64,
    log_level: String,
    api_addr: String,
    database: String,
    database_version: String,
    backend_version: &'static str,
    platform: String,
    uptime_seconds: u64,
}

async fn get_settings(State(state): State<AppState>) -> ApiResult<Settings> {
    let config = &state.config;
    let database_version: String = sqlx::query_scalar("SELECT CAST(VERSION() AS CHAR)")
        .fetch_one(&state.pool)
        .await?;
    // Everything before '@' is the user name and password
    let database = config
        .database_url
        .rsplit_once('@')
        .map_or("-", |(_, rest)| rest)
        .to_string();

    ok(Settings {
        quarantine_enabled: config.quarantine_enabled,
        auto_block_suspicious: config.auto_block_suspicious,
        scan_interval: config.scan_interval,
        log_level: config.log_level.clone(),
        api_addr: config.api_addr.clone(),
        database,
        database_version,
        backend_version: env!("CARGO_PKG_VERSION"),
        platform: format!("{} ({})", std::env::consts::OS, std::env::consts::ARCH),
        uptime_seconds: state.started_at.elapsed().as_secs(),
    })
}

// ===== Event Stream (SSE) =====

async fn event_stream() -> axum::response::Sse<
    impl futures::Stream<Item = Result<axum::response::sse::Event, std::convert::Infallible>>,
> {
    use futures::stream;

    // Only keeps the connection alive; no events are pushed yet
    axum::response::Sse::new(stream::pending()).keep_alive(
        axum::response::sse::KeepAlive::new().interval(std::time::Duration::from_secs(30)),
    )
}
