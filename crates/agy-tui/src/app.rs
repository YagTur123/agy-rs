use agy_core::{AgyClient, ChatMessage, ClientModelConfig, TrajectorySummary};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Normal,
    ModelPicker,
}

pub struct App {
    pub client: AgyClient,
    pub mode: Mode,
    pub models: Vec<ClientModelConfig>,
    pub active_model_idx: usize,
    pub picker_idx: usize,
    pub trajectories: Vec<(String, TrajectorySummary)>,
    pub active_cascade_id: Option<String>,
    pub messages: Vec<ChatMessage>,
    pub input: String,
    pub scroll: u16,
    pub status: String,
    pub should_quit: bool,
}

impl App {
    pub fn new(
        client: AgyClient,
        models: Vec<ClientModelConfig>,
        trajectories: Vec<(String, TrajectorySummary)>,
    ) -> Self {
        let active_cascade_id = trajectories.first().map(|(id, _)| id.clone());
        let status = format!(
            "Connected v{} on :{} | {} models",
            client.connection().app_version,
            client.connection().port,
            models.len()
        );
        Self {
            client,
            mode: Mode::Normal,
            models,
            active_model_idx: 0,
            picker_idx: 0,
            trajectories,
            active_cascade_id,
            messages: Vec::new(),
            input: String::new(),
            scroll: 0,
            status,
            should_quit: false,
        }
    }

    pub fn active_model(&self) -> Option<&ClientModelConfig> {
        self.models.get(self.active_model_idx)
    }

    pub fn next_picker(&mut self) {
        if !self.models.is_empty() {
            self.picker_idx = (self.picker_idx + 1) % self.models.len();
        }
    }

    pub fn prev_picker(&mut self) {
        if !self.models.is_empty() {
            self.picker_idx = if self.picker_idx == 0 {
                self.models.len() - 1
            } else {
                self.picker_idx - 1
            };
        }
    }

    pub async fn refresh(&mut self) {
        if let Ok(m) = self.client.get_models().await {
            self.models = m.client_model_configs;
        }
        if let Ok(t) = self.client.list_trajectories().await {
            self.trajectories = t;
        }
        if let Some(ref cid) = self.active_cascade_id {
            if let Ok(msgs) = self.client.get_trajectory_messages(cid).await {
                self.messages = msgs;
            }
        }
        self.status = format!("Refreshed ({} models)", self.models.len());
    }

    pub async fn send_current_input(&mut self) {
        let text = self.input.trim().to_string();
        if text.is_empty() {
            return;
        }
        let model_id = match self.active_model() {
            Some(m) => m.id().to_string(),
            None => {
                self.status = "No model selected".to_string();
                return;
            }
        };
        self.input.clear();
        self.messages.push(ChatMessage {
            role: "user".to_string(),
            text: text.clone(),
        });

        let cid = match &self.active_cascade_id {
            Some(id) => id.clone(),
            None => match self.client.start_cascade().await {
                Ok(id) => {
                    self.active_cascade_id = Some(id.clone());
                    id
                }
                Err(e) => {
                    self.status = format!("StartCascade error: {}", e);
                    return;
                }
            },
        };

        if let Err(e) = self.client.send_message(&cid, &text, &model_id).await {
            self.status = format!("Send error: {}", e);
            return;
        }
        self.status = format!("Sent to {} — polling...", model_id);
        if let Ok(msgs) = self.client.get_trajectory_messages(&cid).await {
            if !msgs.is_empty() {
                self.messages = msgs;
            }
        }
    }
}
