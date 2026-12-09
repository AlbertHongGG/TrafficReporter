pub mod evidence_curator;
pub mod registry;
pub mod video_event_locator;

use std::sync::Arc;
use std::time::Instant;

use chrono::Local;

use crate::domains::ai::config::AiSettings;
use crate::domains::ai::logger::AgentLogger;
use crate::domains::ai::providers::{AiProvider, GenerateRequest, GenerateResponse, ProviderError};

pub struct AgentRuntime {
    pub provider: Arc<dyn AiProvider>,
    pub logger: AgentLogger,
}

impl AgentRuntime {
    pub fn new(agent_name: &'static str, provider: Arc<dyn AiProvider>, settings: &AiSettings) -> Self {
        Self {
            provider,
            logger: AgentLogger::new(
                agent_name,
                settings.log_enabled,
                settings.log_dir.clone(),
                settings.log_max_runs,
            ),
        }
    }

    pub async fn generate(&self, request: &GenerateRequest) -> Result<GenerateResponse, ProviderError> {
        let started_at = Local::now();
        let timer = Instant::now();
        let outcome = self.provider.generate(request).await;
        let duration_ms = timer.elapsed().as_millis() as u64;

        self.logger.record_call(
            self.provider.name(),
            self.provider.model(),
            started_at,
            duration_ms,
            request,
            &outcome,
        );

        outcome
    }
}

/// Strip optional Markdown ```json fences before deserializing LLM structured output.
pub fn extract_json_slice(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(after_open) = trimmed.strip_prefix("```") {
        let without_lang = after_open
            .strip_prefix("json")
            .or_else(|| after_open.strip_prefix("JSON"))
            .unwrap_or(after_open);
        if let Some(end_idx) = without_lang.rfind("```") {
            return without_lang[..end_idx].trim();
        }
    }
    trimmed
}
