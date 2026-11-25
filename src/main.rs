mod apis;
mod config;
mod tables;

use anyhow::Result;
use axum::routing::post;
use axum::{Router, response::IntoResponse, routing::get};
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::net::TcpListener;

#[derive(Clone)]
struct AppState {
    db: SqlitePool,
}

#[tokio::main]
async fn main() -> Result<()> {
    config::folders::setup_folders().await?;
    config::steamcmd::install_steamcmd().await?;
    let domain = config::domain::setup_domain().await?;

    let options = SqliteConnectOptions::new()
        .filename("./hosting.db")
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));

    let pool = SqlitePool::connect_with(options).await?;
    tables::apps::create_apps_table(&pool).await?;
    tables::servers::create_servers_table(&pool).await?;

    let state = AppState { db: pool };

    let server_apis = Router::new().route("/create/{app_id}", post(apis::servers::create_server));

    let all_api_routes = Router::new().nest("/servers", server_apis);
    let app = Router::new()
        .nest("/api", all_api_routes)
        .route("/health", get(health))
        .with_state(state);

    let addr: SocketAddr = domain.parse()?;
    let listener = TcpListener::bind(addr).await?;

    println!("🚀 Server running at: {}", addr);

    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> impl IntoResponse {
    "System is working!".to_string()
}
