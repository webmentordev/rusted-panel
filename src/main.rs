mod apis;
mod config;
mod tables;

use anyhow::Result;
use axum::{
    Router,
    response::IntoResponse,
    routing::{get, post},
};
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
    let (domain, _frontend) = config::domain::setup_domain().await?;

    let options = SqliteConnectOptions::new()
        .filename("./hosting.db")
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));

    let pool = SqlitePool::connect_with(options).await?;
    tables::apps::create_apps_table(&pool).await?;
    tables::servers::create_servers_table(&pool).await?;

    let state = AppState { db: pool };

    let server_apis = Router::new()
        .route(
            "/",
            get(apis::servers::get_servers).post(apis::servers::create_server),
        )
        .route(
            "/{server_id}",
            get(apis::servers::get_server).delete(apis::servers::delete_server),
        );
    let apps_apis = Router::new()
        .route("/", get(apis::apps::get_apps).post(apis::apps::create_app))
        .route(
            "/{app_id}",
            get(apis::apps::get_app)
                .delete(apis::apps::delete_app)
                .patch(apis::apps::update_app),
        )
        .route("/{app_id}/files/update", post(apis::apps::update_app));

    let all_api_routes = Router::new()
        .nest("/servers", server_apis)
        .nest("/apps", apps_apis);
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
