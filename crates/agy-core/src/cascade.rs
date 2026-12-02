use crate::discovery::{build_loopback_client, CoreConnection};
use crate::models::ModelConfigResponse;
use anyhow::{Context, Result};
use reqwest::Client;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct AgyClient {
    conn: CoreConnection,
    http: Client,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TrajectorySummary {
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub step_count: u32,
    #[serde(default)]
    pub last_modified_time: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct AllTrajectoriesResponse {
    #[serde(default)]
    trajectory_summaries: HashMap<String, TrajectorySummary>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct StartCascadeResponse {
    #[serde(default)]
    cascade_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub text: String,
}

impl AgyClient {
    pub fn new(conn: CoreConnection) -> Result<Self> {
        Ok(Self {
            conn,
            http: build_loopback_client()?,
        })
    }

    pub fn connection(&self) -> &CoreConnection {
        &self.conn
    }

    async fn rpc<T: DeserializeOwned>(&self, method: &str, body: Value) -> Result<T> {
        let url = format!(
            "{}/exa.language_server_pb.LanguageServerService/{}",
            self.conn.base_url, method
        );
        let resp = self
            .http
            .post(&url)
            .header("Content-Type", "application/json")
            .header("x-codeium-csrf-token", &self.conn.csrf_token)
            .json(&body)
            .send()
            .await
            .with_context(|| format!("RPC {} failed", method))?;

        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            anyhow::bail!("RPC {} HTTP {}: {}", method, status, text);
        }
        serde_json::from_str(&text)
            .with_context(|| format!("RPC {} JSON decode failed: {}", method, text))
    }

    pub async fn get_models(&self) -> Result<ModelConfigResponse> {
        self.rpc("GetCascadeModelConfigData", json!({})).await
    }

    pub async fn list_trajectories(&self) -> Result<Vec<(String, TrajectorySummary)>> {
        let resp: AllTrajectoriesResponse =
            self.rpc("GetAllCascadeTrajectories", json!({})).await?;
        let mut items: Vec<(String, TrajectorySummary)> =
            resp.trajectory_summaries.into_iter().collect();
        items.sort_by(|a, b| b.1.last_modified_time.cmp(&a.1.last_modified_time));
        Ok(items)
    }

    pub async fn start_cascade(&self) -> Result<String> {
        let resp: StartCascadeResponse = self.rpc("StartCascade", json!({})).await?;
        anyhow::ensure!(!resp.cascade_id.is_empty(), "StartCascade returned empty id");
        Ok(resp.cascade_id)
    }

    pub async fn send_message(
        &self,
        cascade_id: &str,
        text: &str,
        model_id: &str,
    ) -> Result<()> {
        let body = json!({
            "cascadeId": cascade_id,
            "items": [{ "text": text }],
            "cascadeConfig": {
                "plannerConfig": {
                    "requestedModel": {
                        "model": model_id
                    }
                }
            }
        });
        let _: Value = self.rpc("SendUserCascadeMessage", body).await?;
        Ok(())
    }

    pub async fn get_trajectory_messages(&self, cascade_id: &str) -> Result<Vec<ChatMessage>> {
        let body = json!({ "cascadeId": cascade_id });
        let val: Value = self.rpc("GetCascadeTrajectorySteps", body).await?;
        let mut out = Vec::new();
        if let Some(steps) = val.get("steps").and_then(|s| s.as_array()) {
            for step in steps {
                if let Some(user_input) = step.get("userInput") {
                    if let Some(items) = user_input.get("items").and_then(|i| i.as_array()) {
                        let txt: String = items
                            .iter()
                            .filter_map(|it| it.get("text").and_then(|t| t.as_str()))
                            .collect::<Vec<_>>()
                            .join("\n");
                        if !txt.is_empty() {
                            out.push(ChatMessage {
                                role: "user".to_string(),
                                text: txt,
                            });
                        }
                    }
                } else if let Some(resp) = step.get("plannerResponse") {
                    if let Some(txt) = resp.get("response").and_then(|r| r.as_str()) {
                        if !txt.is_empty() {
                            out.push(ChatMessage {
                                role: "assistant".to_string(),
                                text: txt.to_string(),
                            });
                        }
                    }
                }
            }
        }
        Ok(out)
    }
}
