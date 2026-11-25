use anyhow::Result;
use tokio::fs;

pub async fn setup_folders() -> Result<()> {
    fs::create_dir_all("./servers").await?;
    fs::create_dir_all("./apps").await?;
    fs::create_dir_all("./steamcmd").await?;
    fs::create_dir_all("./scripts").await?;
    Ok(())
}
