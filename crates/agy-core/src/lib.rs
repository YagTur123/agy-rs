pub mod cascade;
pub mod discovery;
pub mod models;

pub use cascade::{AgyClient, ChatMessage, TrajectorySummary};
pub use discovery::CoreConnection;
pub use models::{ClientModelConfig, ModelConfigResponse};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_app_config() {
        let html = r#"<script>window.__APP_CONFIG__ = {"productName":"antigravity-app","csrfToken":"abc-123","appVersion":"2.37.0"};</script>"#;
        let (csrf, ver, prod) = discovery::parse_app_config(html).unwrap();
        assert_eq!(csrf, "abc-123");
        assert_eq!(ver, "2.37.0");
        assert_eq!(prod, "antigravity-app");
    }

    #[test]
    fn test_deserialize_models() {
        let raw = r#"{
            "clientModelConfigs": [
                {
                    "label": "Orchestrator (Neon)",
                    "modelOrAlias": {"model": "MODEL_PLACEHOLDER_M537"},
                    "quotaInfo": {"remainingFraction": 0.91}
                }
            ]
        }"#;
        let parsed: ModelConfigResponse = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.client_model_configs.len(), 1);
        let m = &parsed.client_model_configs[0];
        assert!(m.is_orchestrator());
        assert_eq!(m.quota_percent(), 91);
        assert_eq!(m.id(), "MODEL_PLACEHOLDER_M537");
    }
}
