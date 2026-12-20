pub mod api;
pub mod dxcc;
pub mod status;
pub mod store;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{ConnectInfo, Request, State};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::Router;
use http::header::{CONTENT_LENGTH, CONTENT_TYPE, USER_AGENT};
use http::{HeaderValue, Method};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::api::{ApiServer, ServerState};
use crate::dxcc::DxccDatabase;
use crate::status::StatusTracker;
use crate::store::Store;

tokio::task_local! {
    pub static CLIENT_IP: String;
}

pub struct AppConfig {
    pub db_path: PathBuf,
    pub contests_dir: PathBuf,
    pub templates_path: PathBuf,
    pub dxcc_path: PathBuf,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            db_path: PathBuf::from("./db.json"),
            contests_dir: PathBuf::from("./contests_data"),
            templates_path: PathBuf::from("./settings/templates.json"),
            dxcc_path: PathBuf::from("./settings/dxcc.json"),
        }
    }
}

pub fn build_app(config: AppConfig) -> std::io::Result<Router> {
    let store = Store::load(config.db_path, config.contests_dir, config.templates_path)?;
    let dxcc = DxccDatabase::load(&config.dxcc_path);
    let status = StatusTracker::new();

    let state = Arc::new(ServerState {
        store,
        dxcc,
        status,
    });
    let server = ApiServer {
        state: Arc::clone(&state),
    };

    let router = yxplog_openapi::server::new(server)
        .layer(middleware::from_fn_with_state(state, request_middleware))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    Ok(router)
}

async fn request_middleware(
    State(state): State<Arc<ServerState>>,
    mut req: Request,
    next: Next,
) -> Response {
    let ip = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ci| ci.0.ip().to_string())
        .unwrap_or_else(|| "unknown".to_string());

    let path = req.uri().path().to_string();
    if !path.starts_with("/api/get")
        && let Some(ua) = req
            .headers()
            .get(USER_AGENT)
            .and_then(|v| v.to_str().ok())
            .filter(|v| !v.is_empty())
    {
        let prefix: String = ua.chars().take(50).collect();
        let session_id = format!("{ip}-{prefix}");
        state.status.record_activity(
            session_id,
            format!("Visitor ({ip})"),
            ua.to_string(),
            Some(path.clone()),
        );
    }

    // Legacy JS fetch() clients send JSON strings without an explicit Content-Type header.
    if req.method() == Method::POST
        && matches!(
            path.as_str(),
            "/api/register" | "/api/get" | "/api/edit" | "/api/search" | "/api/contests"
        )
    {
        let needs_json_ct = match req.headers().get(CONTENT_TYPE).and_then(|v| v.to_str().ok()) {
            None => true,
            Some(ct) => ct.starts_with("text/plain"),
        };
        if needs_json_ct {
            req.headers_mut()
                .insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        }

        // Allow empty-body POST to /api/get and /api/search by treating it as `{}`.
        if matches!(path.as_str(), "/api/get" | "/api/search") {
            let is_empty = req
                .headers()
                .get(CONTENT_LENGTH)
                .and_then(|v| v.to_str().ok())
                .is_some_and(|v| v == "0");
            if is_empty {
                *req.body_mut() = Body::from("{}");
                req.headers_mut()
                    .insert(CONTENT_LENGTH, HeaderValue::from_static("2"));
            }
        }
    }

    CLIENT_IP.scope(ip, next.run(req)).await
}
