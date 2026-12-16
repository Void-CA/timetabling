use std::env;

use axum::Router;
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "timetabling=info,tower_http=info".into()),
        )
        .init();

    let db_path = env::var("TIMETABLING_DB").unwrap_or_else(|_| "timetabling.sqlite".to_string());
    let workspaces = timetabling::workspace::WorkspaceService::with_sqlite(&db_path)?;

    let app = Router::new()
        .nest("/api/v1", timetabling::api::router_with_service(workspaces))
        .fallback_service(ServeDir::new("web/dist").fallback(ServeFile::new("web/dist/index.html")))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    tracing::info!("workspace persistido en SQLite: {db_path}");

    let port = env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let address = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&address).await?;

    tracing::info!("servidor en http://{address}");

    axum::serve(listener, app).await?;

    Ok(())
}
