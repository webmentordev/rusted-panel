use anyhow::Result;
use sqlx::SqlitePool;

pub async fn create_servers_table(pool: &SqlitePool) -> Result<()> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS servers (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            app_id      INTEGER NOT NULL REFERENCES apps(app_id) ON DELETE CASCADE,
            server_id   TEXT    NOT NULL UNIQUE,
            status      VARCHAR(255) NOT NULL DEFAULT 'pending_setup',
            is_installed BOOLEAN NOT NULL DEFAULT 0,
            is_frozen   BOOLEAN NOT NULL DEFAULT 0,
            created_at  TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at  TEXT    NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await?;

    Ok(())
}
