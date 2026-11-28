use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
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
    let template_path: Option<String> =
        sqlx::query_scalar("SELECT template_path FROM apps WHERE app_id = ?")
            .bind(data.app_id)
            .fetch_optional(&state.db)
            .await?;

    let Some(template_path) = template_path else {
        return Ok((
            StatusCode::NOT_FOUND,
            Json(MessageResponse {
                message: format!("AppID: {} not found!", data.app_id),
            }),
        ));
    };

    let server_id = format!("svr{}", rand::random_range(99999..=999999999_u32));
    let server_dir = format!("./servers/{}", server_id);
    let file_dir = format!("{}/server-files", server_dir);

    let mut tx = state.db.begin().await?;

    sqlx::query("INSERT INTO servers (app_id, server_id) VALUES (?, ?)")
        .bind(data.app_id)
        .bind(&server_id)
        .execute(&mut *tx)
        .await?;

    let result: Result<bool, AppError> = async {
        fs::create_dir_all(&file_dir).await?;

        let template_script = fs::read_to_string(format!("{}/startup.sh", template_path)).await?;
        let template_env = fs::read_to_string(format!("{}/env.txt", template_path)).await?;

        let mut startup_file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o755)
            .open(format!("{}/startup.sh", server_dir))
            .await?;
        startup_file.write_all(template_script.as_bytes()).await?;
        startup_file.flush().await?;

        let mut env_file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o644)
            .open(format!("{}/.env", server_dir))
            .await?;
        env_file.write_all(template_env.as_bytes()).await?;
        env_file.flush().await?;

        let status = Command::new("cp")
            .args(["-a", "--reflink=auto"])
            .arg(format!("./apps/{}/.", data.app_id))
            .arg(&file_dir)
            .status()
            .await?;

        Ok(status.success())
    }
    .await;

    match result {
        Ok(true) => {
            tx.commit().await?;
            Ok((
                StatusCode::CREATED,
                Json(MessageResponse {
                    message: format!("Server {server_id} has been created!"),
                }),
            ))
        }
        Ok(false) => {
            let _ = fs::remove_dir_all(&server_dir).await;
            let _ = tx.rollback().await;
            Ok((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(MessageResponse {
                    message: format!("Failed to copy files for server {server_id}!"),
                }),
            ))
        }
        Err(e) => {
            let _ = fs::remove_dir_all(&server_dir).await;
            let _ = tx.rollback().await;
            Err(e)
        }
    }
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
