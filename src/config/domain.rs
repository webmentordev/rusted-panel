use anyhow::Result;

pub async fn setup_domain() -> Result<String> {
    dotenvy::dotenv().ok();
    let domain = std::env::var("DOMAIN").unwrap_or("0.0.0.0:7556".to_string());
    Ok(domain)
}
