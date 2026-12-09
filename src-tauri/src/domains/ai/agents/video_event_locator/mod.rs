pub mod prompts;

use std::path::PathBuf;

use serde::Deserialize;

use crate::domains::ai::agents::{extract_json_slice, AgentRuntime};
use crate::domains::ai::providers::{
    GenerateRequest, ImageInput, MediaResolution, ProviderError, VideoInput,
};

#[derive(Debug, Clone)]
pub struct LocateEventsInput {
    pub review_clip_path: PathBuf,
    pub target_thumb_path: Option<PathBuf>,
    pub clip_duration_sec: f64,
    pub target_label: String,
    pub target_plate: Option<String>,
    pub optional_prompt: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocatedEvent {
    pub title: String,
    pub start_sec: f64,
    pub end_sec: f64,
    #[serde(default)]
    pub key_moments_sec: Vec<f64>,
    #[serde(default)]
    pub reason: String,
}

#[derive(Debug, Deserialize)]
struct LocateEventsPayload {
    #[serde(default)]
    events: Vec<LocatedEvent>,
}

pub struct VideoEventLocatorAgent {
    runtime: AgentRuntime,
}

impl VideoEventLocatorAgent {
    pub fn new(runtime: AgentRuntime) -> Self {
        Self { runtime }
    }

    pub async fn locate(&self, input: LocateEventsInput) -> Result<Vec<LocatedEvent>, ProviderError> {
        self.runtime.logger.info(&format!(
            "locating events with model={}",
            self.runtime.provider.model()
        ));

        let mut images = Vec::new();
        if let Some(thumb) = input.target_thumb_path.filter(|p| p.exists()) {
            images.push(ImageInput {
                path: thumb,
                mime_type: "image/jpeg".to_string(),
            });
        }

        let request = GenerateRequest {
            system_prompt: prompts::SYSTEM_PROMPT.to_string(),
            user_prompt: prompts::build_user_prompt(
                input.clip_duration_sec,
                &input.target_label,
                input.target_plate.as_deref(),
                &input.optional_prompt,
            ),
            images,
            video: Some(VideoInput {
                path: input.review_clip_path,
                mime_type: "video/mp4".to_string(),
            }),
            media_resolution: MediaResolution::Medium,
            json_mode: true,
            temperature: 0.1,
            max_output_tokens: 2048,
        };

        let response = self.runtime.provider.generate(&request).await?;
        let json_str = extract_json_slice(&response.text);
        let parsed: LocateEventsPayload = serde_json::from_str(json_str).map_err(|err| {
            ProviderError::Api(format!("Failed to parse Stage 1 locator JSON: {err}"))
        })?;

        Ok(parsed.events.into_iter().take(3).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_locator_json_even_with_code_fences() {
        let raw = r#"```json
        {"events":[{"title":"未打方向燈右轉","startSec":12.0,"endSec":16.5,"keyMomentsSec":[12.5,14.0],"reason":"ok"}]}
        ```"#;
        let parsed: LocateEventsPayload = serde_json::from_str(extract_json_slice(raw)).unwrap();
        assert_eq!(parsed.events.len(), 1);
        assert_eq!(parsed.events[0].title, "未打方向燈右轉");
    }
}
