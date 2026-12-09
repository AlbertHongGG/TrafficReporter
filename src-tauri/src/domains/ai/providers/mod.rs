pub mod google_ai_studio;
pub mod registry;

use std::path::PathBuf;

use async_trait::async_trait;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaResolution {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone)]
pub struct ImageInput {
    pub path: PathBuf,
    pub mime_type: String,
}

#[derive(Debug, Clone)]
pub struct VideoInput {
    pub path: PathBuf,
    pub mime_type: String,
}

#[derive(Debug, Clone)]
pub struct GenerateRequest {
    pub system_prompt: String,
    pub user_prompt: String,
    pub images: Vec<ImageInput>,
    pub video: Option<VideoInput>,
    pub media_resolution: MediaResolution,
    pub json_mode: bool,
    pub temperature: f32,
    pub max_output_tokens: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

#[derive(Debug, Clone)]
pub struct GenerateResponse {
    pub text: String,
    pub usage: Option<TokenUsage>,
}

#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    #[error("AI configuration error: {0}")]
    Config(String),
    #[error("Network request failed: {0}")]
    Network(#[from] reqwest::Error),
    #[error("Provider API error: {0}")]
    Api(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[async_trait]
pub trait AiProvider: Send + Sync {
    fn name(&self) -> &'static str;
    fn model(&self) -> &str;
    async fn generate(&self, request: &GenerateRequest) -> Result<GenerateResponse, ProviderError>;
}
