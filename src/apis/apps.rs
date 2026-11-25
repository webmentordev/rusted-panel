use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::prelude::FromRow;
use tokio::fs;

use crate::{AppState, config::apps::*};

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
pub struct AppsForm {
    app_id: i32,
    name: String,
}

#[derive(Deserialize, Serialize, FromRow)]
pub struct AppResponse {
    app_id: i32,
    name: String,
    status: String,
    message: String,
}

#[derive(Serialize)]
struct MessageResponse {
    message: String,
}

pub async fn delete_app(
    State(state): State<AppState>,
    Path(app_id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let record = sqlx::query("DELETE from apps WHERE app_id = ?")
        .bind(&app_id)
        .execute(&state.db)
        .await?;

    if record.rows_affected() == 0 {
        return Ok((
            StatusCode::NOT_FOUND,
            Json(MessageResponse {
                message: format!("AppID: {} not found!", app_id),
            }),
        ));
    }

    let app_dir = format!("./apps/{}", &app_id);
    fs::remove_dir_all(&app_dir).await?;

    Ok((
        StatusCode::OK,
        Json(MessageResponse {
            message: format!("AppID: {} has been deleted!", app_id),
        }),
    ))
}

pub async fn get_apps(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let apps = sqlx::query_as::<_, AppResponse>("SELECT * FROM apps")
        .fetch_all(&state.db)
        .await?;

    Ok((StatusCode::OK, Json(json!({"apps": apps}))))
}

pub async fn create_app(
    State(state): State<AppState>,
    Json(data): Json<AppsForm>,
) -> Result<impl IntoResponse, AppError> {
    let record: Option<(i32, String)> =
        sqlx::query_as("SELECT app_id, name FROM apps WHERE app_id = ?")
            .bind(data.app_id)
            .fetch_optional(&state.db)
            .await?;

    if let Some((app_id, name)) = record {
        return Ok((
            StatusCode::CONFLICT,
            Json(MessageResponse {
                message: format!("AppID: {}, {} already exists!", app_id, name),
            }),
        ));
    }

    sqlx::query("INSERT INTO apps (app_id, name) VALUES (?, ?)")
        .bind(&data.app_id)
        .bind(&data.name)
        .execute(&state.db)
        .await?;

    let app_dir = format!("./apps/{}", &data.app_id);
    fs::create_dir_all(&app_dir).await?;

    let db = state.db.clone();
    let app_id = data.app_id;
    tokio::spawn(async move {
        if let Err(e) = install_app_files(app_id, db).await {
            eprintln!("Installation of app {} failed: {:?}", app_id, e);
        }
    });

    Ok((
        StatusCode::CREATED,
        Json(MessageResponse {
            message: format!("App {} has been created!", data.app_id),
        }),
    ))
}

pub async fn get_app(
    State(state): State<AppState>,
    Path(app_id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let record: Option<(i32, String)> =
        sqlx::query_as("SELECT app_id, name FROM apps WHERE app_id = ?")
            .bind(&app_id)
            .fetch_optional(&state.db)
            .await?;

    match record {
        Some((app_id, name)) => {
            return Ok((
                StatusCode::OK,
                Json(MessageResponse {
                    message: format!("AppID: {}, {} - Found", app_id, name),
                }),
            ));
        }
        _ => {
            return Ok((
                StatusCode::NOT_FOUND,
                Json(MessageResponse {
                    message: format!("AppID: {}, Not found", app_id),
                }),
            ));
        }
    }
}

pub async fn update_app(
    State(state): State<AppState>,
    Path(app_id): Path<i32>,
) -> Result<impl IntoResponse, AppError> {
    let record: Option<(String,)> = sqlx::query_as("SELECT status FROM apps WHERE app_id = ?")
        .bind(app_id)
        .fetch_optional(&state.db)
        .await?;

    let Some((status,)) = record else {
        return Ok((
            StatusCode::NOT_FOUND,
            Json(MessageResponse {
                message: format!("AppID: {} not found!", app_id),
            }),
        ));
    };

    if status == "installing" || status == "updating" {
        return Ok((
            StatusCode::CONFLICT,
            Json(MessageResponse {
                message: format!("AppID: {} is currently {}!", app_id, status),
            }),
        ));
    }

    let db = state.db.clone();
    tokio::spawn(async move {
        if let Err(e) = update_app_files(app_id, db).await {
            eprintln!("Update of app {} failed: {:?}", app_id, e);
        }
    });

    Ok((
        StatusCode::ACCEPTED,
        Json(MessageResponse {
            message: format!("Update for app {} started!", app_id),
        }),
    ))
}
