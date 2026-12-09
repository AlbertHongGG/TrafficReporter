use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum AiVerdict {
    Confirmed,
    NeedsReview,
    NoViolation,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AiProviderStatus {
    pub ready: bool,
    pub provider_name: String,
    pub default_model: String,
    pub curator_model: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AiKeyframe {
    pub id: String,
    pub timestamp_ms: u32,
    pub caption: String,
    pub image_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AiViolationEvent {
    pub id: String,
    pub title: String,
    pub verdict: AiVerdict,
    pub confidence: u32,
    pub start_ms: u32,
    pub end_ms: u32,
    pub summary: String,
    pub plate: Option<String>,
    pub keyframes: Vec<AiKeyframe>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct AiSessionSnapshot {
    pub file_id: Option<String>,
    pub prompt: String,
    pub target_label: Option<String>,
    pub target_plate: Option<String>,
    pub presence_start_ms: Option<u32>,
    pub presence_end_ms: Option<u32>,
    pub selected_violation_id: Option<String>,
    pub violations: Vec<AiViolationEvent>,
}
