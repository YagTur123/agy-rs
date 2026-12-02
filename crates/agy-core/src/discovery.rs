use anyhow::{Context, Result};
use regex::Regex;
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct CoreConnection {
    pub port: u16,
    pub base_url: String,
    pub csrf_token: String,
    pub app_version: String,
    pub product_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AppConfigRaw {
    #[serde(default)]
    csrf_token: String,
    #[serde(default)]
    app_version: String,
    #[serde(default)]
    product_name: String,
}

pub fn build_loopback_client() -> Result<Client> {
    Client::builder()
        // Core serves self-signed TLS strictly on 127.0.0.1.
        .danger_accept_invalid_certs(true)
        .no_proxy()
        .build()
        .context("failed to build reqwest client")
}

pub fn parse_app_config(html: &str) -> Result<(String, String, String)> {
    let re = Regex::new(r#"window\.__APP_CONFIG__\s*=\s*(\{[^\n<]+\})\s*;"#)?;
    let caps = re
        .captures(html)
        .context("window.__APP_CONFIG__ not found in core index.html")?;
    let raw: AppConfigRaw =
        serde_json::from_str(&caps[1]).context("failed to parse __APP_CONFIG__ JSON")?;
    anyhow::ensure!(!raw.csrf_token.is_empty(), "empty csrfToken in __APP_CONFIG__");
    Ok((raw.csrf_token, raw.app_version, raw.product_name))
}

impl CoreConnection {
    pub async fn discover(port: u16) -> Result<Self> {
        let base_url = format!("https://127.0.0.1:{}", port);
        let client = build_loopback_client()?;
        let html = client
            .get(format!("{}/", base_url))
            .send()
            .await
            .with_context(|| format!("failed to connect to core at {}", base_url))?
            .error_for_status()
            .context("core returned HTTP error")?
            .text()
            .await?;

        let (csrf_token, app_version, product_name) = parse_app_config(&html)?;
        Ok(Self {
            port,
            base_url,
            csrf_token,
            app_version,
            product_name,
        })
    }
}
