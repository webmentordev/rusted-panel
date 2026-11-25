use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use tokio::fs;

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

pub async fn create_server(
    State(state): State<AppState>,
    Path(app_id): Path<i64>,
) -> Result<impl IntoResponse, AppError> {
    let server_id = format!("svr{}", rand::random_range(99999..=999999999_u32));

    sqlx::query("INSERT INTO servers (app_id, server_id) VALUES (?, ?)")
        .bind(app_id)
        .bind(&server_id)
        .execute(&state.db)
        .await?;

    let server_dir = format!("./servers/{}", server_id);
    fs::create_dir_all(&server_dir).await?;

    Ok((
        StatusCode::CREATED,
        format!("Server {server_id} has been created!"),
    ))
}
