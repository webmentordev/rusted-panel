use anyhow::Result;
use sqlx::SqlitePool;

pub async fn create_apps_table(pool: &SqlitePool) -> Result<()> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS apps (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            app_id      INTEGER NOT NULL UNIQUE,
            name        TEXT    NOT NULL,
            template_path        TEXT    NOT NULL,
            is_installing        BOOLEAN    NOT NULL DEFAULT false,
            is_updating        BOOLEAN    NOT NULL DEFAULT false,
            is_failed        BOOLEAN    NOT NULL DEFAULT false,
            status      TEXT    NOT NULL DEFAULT 'installation_pending',
            message     TEXT    NOT NULL DEFAULT 'Installation is pending',
            created_at  TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at  TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await?;

    seed_apps(pool).await?;

    Ok(())
}

pub async fn seed_apps(pool: &SqlitePool) -> Result<()> {
    sqlx::query(
        r#"
        INSERT OR IGNORE INTO apps (app_id, name, template_path)
        VALUES (?, ?, ?)
        "#,
    )
    .bind(258550_i64)
    .bind("Rust Server")
    .bind("./templates/rust")
    .execute(pool)
    .await?;

    Ok(())
}
