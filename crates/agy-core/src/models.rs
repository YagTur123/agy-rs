use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ModelConfigResponse {
    #[serde(default)]
    pub client_model_configs: Vec<ClientModelConfig>,
    #[serde(default)]
    pub grouped_models: HashMap<String, GroupedModel>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientModelConfig {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub model_or_alias: ModelOrAlias,
    #[serde(default)]
    pub quota_info: Option<QuotaInfo>,
    #[serde(default)]
    pub tag_title: Option<String>,
    #[serde(default)]
    pub tag_description: Option<String>,
    #[serde(default)]
    pub supports_images: bool,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ModelOrAlias {
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub alias: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct QuotaInfo {
    #[serde(default)]
    pub remaining_fraction: f64,
    #[serde(default)]
    pub reset_time: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GroupedModel {
    #[serde(default)]
    pub display_name: String,
}

impl ClientModelConfig {
    pub fn id(&self) -> &str {
        if !self.model_or_alias.model.is_empty() {
            &self.model_or_alias.model
        } else {
            self.model_or_alias.alias.as_deref().unwrap_or("")
        }
    }

    pub fn is_orchestrator(&self) -> bool {
        self.label.to_ascii_lowercase().contains("orchestrator")
    }

    pub fn quota_percent(&self) -> u8 {
        match &self.quota_info {
            Some(q) => (q.remaining_fraction.clamp(0.0, 1.0) * 100.0).round() as u8,
            None => 0,
        }
    }
}
