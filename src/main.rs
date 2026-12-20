use std::net::SocketAddr;

use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::EnvFilter;
use yxplog_server::{build_app, AppConfig};

fn parse_bind_addr() -> String {
    let mut host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let mut port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" | "-p" => {
                if let Some(val) = args.next() {
                    port = val;
                }
            }
            "--host" => {
                if let Some(val) = args.next() {
                    host = val;
                }
            }
            _ => {
                if let Some(val) = arg.strip_prefix("--port=") {
                    port = val.to_string();
                } else if let Some(val) = arg.strip_prefix("--host=") {
                    host = val.to_string();
                }
            }
        }
    }

    format!("{host}:{port}")
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let app = build_app(AppConfig::default()).expect("failed to initialize server");
    let addr = parse_bind_addr();
    let listener = TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("failed to bind {addr}: {e}"));

    info!("yxplog-server listening on http://{addr}");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .expect("server exited with error");
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
