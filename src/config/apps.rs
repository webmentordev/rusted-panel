use anyhow::Result;
use sqlx::SqlitePool;
use tokio::process::Command;

#[derive(Debug, Clone, Copy)]
enum AppStatus {
    Failed,
    Installing,
    Updating,
    Installed,
}

impl AppStatus {
    fn as_str(&self) -> &'static str {
        match self {
            AppStatus::Installing => "installing",
            AppStatus::Updating => "updating",
            AppStatus::Installed => "installed",
            AppStatus::Failed => "failed",
        }
    }
}

async fn run_steamcmd(
    app_id: i32,
    db: &SqlitePool,
    in_progress: (AppStatus, &str),
    success_msg: &str,
) -> Result<()> {
    update_app_status(db, app_id, in_progress.0, in_progress.1).await?;

    let app_id_str = app_id.to_string();
    let install_dir = format!("../apps/{}", app_id);

    let result = Command::new("./steamcmd/steamcmd.sh")
        .args([
            "+force_install_dir",
            &install_dir,
            "+login",
            "anonymous",
            "+app_update",
            &app_id_str,
            "validate",
            "+quit",
        ])
        .status()
        .await;

    match result {
        Ok(status) if status.success() => {
            update_app_status(db, app_id, AppStatus::Installed, success_msg).await?;
        }
        Ok(status) => {
            let msg = format!("steamcmd exited with {}", status);
            update_app_status(db, app_id, AppStatus::Failed, &msg).await?;
        }
        Err(e) => {
            let msg = format!("Failed to run steamcmd: {}", e);
            update_app_status(db, app_id, AppStatus::Failed, &msg).await?;
        }
    }
    Ok(())
}

pub async fn install_app_files(app_id: i32, db: SqlitePool) -> Result<()> {
    run_steamcmd(
        app_id,
        &db,
        (AppStatus::Installing, "Installation in progress"),
        "Installation completed",
    )
    .await
}

pub async fn update_app_files(app_id: i32, db: SqlitePool) -> Result<()> {
    run_steamcmd(
        app_id,
        &db,
        (AppStatus::Updating, "Update in progress"),
        "Update completed",
    )
    .await
}

async fn update_app_status(
    db: &SqlitePool,
    app_id: i32,
    status: AppStatus,
    message: &str,
) -> Result<()> {
    sqlx::query(
        "UPDATE apps
         SET status = ?,
             message = ?,
             is_installing = ?,
             is_updating = ?,
             is_failed = ?,
             updated_at = CURRENT_TIMESTAMP
         WHERE app_id = ?",
    )
    .bind(status.as_str())
    .bind(message)
    .bind(matches!(status, AppStatus::Installing))
    .bind(matches!(status, AppStatus::Updating))
    .bind(matches!(status, AppStatus::Failed))
    .bind(app_id)
    .execute(db)
    .await?;
    Ok(())
}
