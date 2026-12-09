pub mod prompts;

use std::path::PathBuf;

use serde::Deserialize;

use crate::domains::ai::agents::{extract_json_slice, AgentRuntime};
use crate::domains::ai::model::AiVerdict;
use crate::domains::ai::providers::{GenerateRequest, ImageInput, MediaResolution, ProviderError};

#[derive(Debug, Clone)]
pub struct CandidateFrameInput {
    pub timestamp_ms: u32,
    pub image_path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct CurateEvidenceInput {
    pub target_thumb_path: Option<PathBuf>,
    pub target_label: String,
    pub target_plate: Option<String>,
    pub event_title: String,
    pub event_reason: String,
    pub optional_prompt: String,
    pub frames: Vec<CandidateFrameInput>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CuratedFrameChoice {
    pub frame_index: usize,
    pub caption: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CuratedEvidence {
    pub verdict: AiVerdict,
    pub confidence: u32,
    pub refined_start_ms: u32,
    pub refined_end_ms: u32,
    pub summary: String,
    #[serde(default)]
    pub selected_frames: Vec<CuratedFrameChoice>,
}

pub struct EvidenceCuratorAgent {
    runtime: AgentRuntime,
}

impl EvidenceCuratorAgent {
    pub fn new(runtime: AgentRuntime) -> Self {
        Self { runtime }
    }

    pub async fn curate(&self, input: CurateEvidenceInput) -> Result<CuratedEvidence, ProviderError> {
        self.runtime.logger.info(&format!(
            "curating {} frames with model={}",
            input.frames.len(),
            self.runtime.provider.model()
        ));

        let mut images = Vec::with_capacity(input.frames.len() + 1);
        if let Some(thumb) = input.target_thumb_path.filter(|p| p.exists()) {
            images.push(ImageInput {
                path: thumb,
                mime_type: "image/jpeg".to_string(),
            });
        }
        for f in &input.frames {
            images.push(ImageInput {
                path: f.image_path.clone(),
                mime_type: "image/jpeg".to_string(),
            });
        }

        let timestamps: Vec<u32> = input.frames.iter().map(|f| f.timestamp_ms).collect();
        let request = GenerateRequest {
            system_prompt: prompts::SYSTEM_PROMPT.to_string(),
            user_prompt: prompts::build_user_prompt(
                &input.event_title,
                &input.event_reason,
                &input.optional_prompt,
                &input.target_label,
                input.target_plate.as_deref(),
                &timestamps,
            ),
            images,
            video: None,
            media_resolution: MediaResolution::High,
            json_mode: true,
            temperature: 0.1,
            max_output_tokens: 2048,
        };

        let response = self.runtime.provider.generate(&request).await?;
        let json_str = extract_json_slice(&response.text);
        serde_json::from_str(json_str).map_err(|err| {
            ProviderError::Api(format!("Failed to parse Stage 2 curator JSON: {err}"))
        })
    }
}
