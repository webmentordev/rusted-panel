use anyhow::Result;

pub async fn setup_domain() -> Result<(String, String)> {
    dotenvy::dotenv().ok();
    let domain = std::env::var("DOMAIN").unwrap_or("0.0.0.0:7556".to_string());
    let frontend = std::env::var("FRONTEND").unwrap_or("http://localhost:3000".to_string());
    Ok((domain, frontend))
}
