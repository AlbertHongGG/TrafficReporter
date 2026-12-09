pub mod evidence_curator;
pub mod registry;
pub mod video_event_locator;

use std::sync::Arc;

use crate::domains::ai::logger::AgentLogger;
use crate::domains::ai::providers::AiProvider;

pub struct AgentRuntime {
    pub provider: Arc<dyn AiProvider>,
    pub logger: AgentLogger,
}

impl AgentRuntime {
    pub fn new(agent_name: &'static str, provider: Arc<dyn AiProvider>) -> Self {
        Self {
            provider,
            logger: AgentLogger::new(agent_name),
        }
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
