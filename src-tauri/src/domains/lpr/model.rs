use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub enum LprProfile {
    Fast,
    #[default]
    Balanced,
    Precision,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LprNormalizedBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LprTrackBox {
    pub timestamp_ms: u32,
    #[serde(rename = "box")]
    pub box_rect: LprNormalizedBox,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LprTarget {
    pub id: String,
    pub label: String,
    pub confidence: u32,
    pub timestamp_ms: u32,
    #[serde(rename = "box")]
    pub box_rect: LprNormalizedBox,
    pub thumbnail_path: Option<String>,
    #[serde(default)]
    pub track: Vec<LprTrackBox>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LprCandidate {
    pub plate: String,
    pub confidence: u32,
    pub support_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LprEvidenceItem {
    pub id: String,
    pub plate: String,
    pub confidence: u32,
    pub timestamp_ms: u32,
    pub image_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LprEngineStatus {
    pub ready: bool,
    pub device: String,
    pub gpu_available: bool,
    pub python_version: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Default)]
#[serde(rename_all = "camelCase")]
pub struct LprSessionSnapshot {
    pub file_id: Option<String>,
    pub selected_target_id: Option<String>,
    pub selected_plate: Option<String>,
    pub confidence: u32,
    pub targets: Vec<LprTarget>,
    pub candidates: Vec<LprCandidate>,
    pub evidence: Vec<LprEvidenceItem>,
}
