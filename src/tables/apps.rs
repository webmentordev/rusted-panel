use anyhow::Result;
use sqlx::SqlitePool;

pub async fn create_apps_table(pool: &SqlitePool) -> Result<()> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS apps (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            app_id      INTEGER NOT NULL UNIQUE,
            name        TEXT    NOT NULL,
            status      TEXT    NOT NULL DEFAULT 'not_installed',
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
        INSERT OR IGNORE INTO apps (app_id, name)
        VALUES (?, ?)
        "#,
    )
    .bind(258550_i64)
    .bind("Rust Server")
    .execute(pool)
    .await?;

    Ok(())
}
