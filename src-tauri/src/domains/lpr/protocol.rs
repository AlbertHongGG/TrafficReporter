use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domains::lpr::model::{LprCandidate, LprEvidenceItem, LprTarget, LprTrackBox};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerRequestEnvelope<'a> {
    #[serde(rename = "type")]
    pub msg_type: &'static str,
    pub id: &'a str,
    pub action: &'a str,
    pub payload: Value,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerControlEnvelope<'a> {
    #[serde(rename = "type")]
    pub msg_type: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<&'a str>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum WorkerOutputMessage {
    Progress {
        id: String,
        stage: String,
        progress: u32,
        message: String,
    },
    Result {
        id: String,
        ok: bool,
        data: Option<Value>,
        error: Option<WorkerErrorDetail>,
    },
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerErrorDetail {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerScanResponse {
    pub targets: Vec<LprTarget>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerAnalysisResponse {
    pub best_plate: Option<String>,
    pub confidence: u32,
    #[serde(default)]
    pub candidates: Vec<LprCandidate>,
    #[serde(default)]
    pub evidence: Vec<LprEvidenceItem>,
    #[serde(default)]
    pub updated_track: Vec<LprTrackBox>,
}
