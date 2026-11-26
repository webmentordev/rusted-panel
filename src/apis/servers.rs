use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::prelude::FromRow;
use tokio::process::Command;
use tokio::{fs, io::AsyncWriteExt};

use crate::AppState;

pub struct AppError(anyhow::Error);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        eprintln!("request error: {:#}", self.0);
        (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error").into_response()
    }
}

impl<E> From<E> for AppError
where
    E: Into<anyhow::Error>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}

#[derive(Deserialize, Serialize)]
pub struct ServerForm {
    app_id: i32,
}

#[derive(Deserialize, Serialize, FromRow)]
pub struct ServerResponse {
    server_id: String,
    app_id: i32,
}

#[derive(Serialize)]
struct MessageResponse {
    message: String,
}

pub async fn delete_server(
    State(state): State<AppState>,
    Path(server_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let record = sqlx::query("DELETE from servers WHERE server_id = ?")
        .bind(&server_id)
        .execute(&state.db)
        .await?;

    if record.rows_affected() == 0 {
        return Ok((
            StatusCode::NOT_FOUND,
            Json(MessageResponse {
                message: format!("ServerID: {} not found!", server_id),
            }),
        ));
    }

    let server_dir = format!("./servers/{}", server_id);
    let server_script = format!("./scripts/{}.sh", server_id);
    fs::remove_dir_all(&server_dir).await?;
    fs::remove_file(&server_script).await?;

    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: format!("ServerID: {} has been deleted!", server_id),
        }),
    ))
}

pub async fn get_servers(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let servers = sqlx::query_as::<_, ServerResponse>("SELECT * FROM servers")
        .fetch_all(&state.db)
        .await?;

    Ok((StatusCode::OK, Json(json!({"servers": servers}))))
}

pub async fn create_server(
    State(state): State<AppState>,
    Json(data): Json<ServerForm>,
) -> Result<impl IntoResponse, AppError> {
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM apps WHERE app_id = ?)")
        .bind(data.app_id)
        .fetch_one(&state.db)
        .await?;

    if !exists {
        return Ok((
            StatusCode::NOT_FOUND,
            Json(MessageResponse {
                message: format!("AppID: {} not found!", data.app_id),
            }),
        ));
    }

    let server_id = format!("svr{}", rand::random_range(99999..=999999999_u32));
    sqlx::query("INSERT INTO servers (app_id, server_id) VALUES (?, ?)")
        .bind(data.app_id)
        .bind(&server_id)
        .execute(&state.db)
        .await?;

    let server_dir = format!("./servers/{}", server_id);
    fs::create_dir_all(&server_dir).await?;

    let server_script = format!("./scripts/{}.sh", server_id);
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o755)
        .open(&server_script)
        .await?;

    file.write_all(b"#!/bin/bash\n").await?;

    let status = Command::new("cp")
        .args(["-a", "--reflink=auto"])
        .arg(format!("./apps/{}/.", data.app_id))
        .arg(&server_dir)
        .status()
        .await?;

    if !status.success() {
        return Ok((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(MessageResponse {
                message: format!("Failed to copy files for server {server_id}!"),
            }),
        ));
    }

    Ok((
        StatusCode::CREATED,
        Json(MessageResponse {
            message: format!("Server {server_id} has been created!"),
        }),
    ))
}

pub async fn get_server(
    State(state): State<AppState>,
    Path(server_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let record: Option<(String, i32)> =
        sqlx::query_as("SELECT server_id, app_id FROM servers WHERE server_id = ?")
            .bind(&server_id)
            .fetch_optional(&state.db)
            .await?;

    match record {
        Some((server_id, app_id)) => {
            return Ok((
                StatusCode::OK,
                Json(MessageResponse {
                    message: format!("ServerID: {}, AppID {} - Found", server_id, app_id),
                }),
            ));
        }
        _ => {
            return Ok((
                StatusCode::NOT_FOUND,
                Json(MessageResponse {
                    message: format!("ServerID: {}, Not found", server_id),
                }),
            ));
        }
    }
}
