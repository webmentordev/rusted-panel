use anyhow::{Result, bail};
use std::path::Path;
use tokio::{fs, process::Command};

const FINAL_DIR: &str = "./steamcmd";
const TMP_DIR: &str = "./steamcmd.tmp";
const REQUIRED_FILES: &[&str] = &["steamcmd.sh", "linux32/steamcmd"];

async fn is_installed(dir: &str) -> bool {
    for file in REQUIRED_FILES {
        match fs::metadata(Path::new(dir).join(file)).await {
            Ok(m) if m.is_file() && m.len() > 0 => {}
            _ => return false,
        }
    }
    true
}

pub async fn install_steamcmd() -> Result<()> {
    println!("🏋️ Verifying steamcmd installation...");

    if is_installed(FINAL_DIR).await {
        println!("✅ Steamcmd already installed.");
        return Ok(());
    }

    let _ = fs::remove_dir_all(TMP_DIR).await;
    let _ = fs::remove_dir_all(FINAL_DIR).await;

    println!("🚀 Installing steamcmd! please wait...");

    let status = Command::new("bash")
        .arg("-c")
        .arg(r#"set -o pipefail; mkdir -p ./steamcmd.tmp && curl -sqLf "https://client-update.steamstatic.com/installer/steamcmd_linux.tar.gz" | tar zxf - -C ./steamcmd.tmp"#)
        .status()
        .await?;

    if !status.success() || !is_installed(TMP_DIR).await {
        let _ = fs::remove_dir_all(TMP_DIR).await;
        bail!("steamcmd download/extract failed ({status})");
    }

    fs::rename(TMP_DIR, FINAL_DIR).await?;

    println!("✅ Steamcmd installed.");
    Ok(())
}
