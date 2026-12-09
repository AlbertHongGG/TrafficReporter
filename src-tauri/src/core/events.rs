use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

use crate::domains::ai::model::AiSessionSnapshot;
use crate::domains::lpr::model::LprSessionSnapshot;
use crate::domains::media::model::MediaWorkspaceSnapshot;

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub struct MediaStateChangedEvent(pub MediaWorkspaceSnapshot);

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct PlayheadSyncedEvent {
    pub file_id: String,
    pub playhead_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum PlayerCommandEvent {
    SeekTo {
        #[serde(rename = "fileId")]
        file_id: String,
        #[serde(rename = "timeMs")]
        time_ms: u32,
    },
    SetPlaying {
        #[serde(rename = "fileId")]
        file_id: String,
        playing: bool,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExportProgressPayload {
    pub phase: String,
    pub progress: f64,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub struct ExportProgressEvent(pub ExportProgressPayload);

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub struct LprStateChangedEvent(pub LprSessionSnapshot);

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LprProgressPayload {
    pub file_id: String,
    pub active: bool,
    pub stage: String,
    pub progress: u32,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub struct LprProgressEvent(pub LprProgressPayload);

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub struct AiStateChangedEvent(pub AiSessionSnapshot);

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AiProgressPayload {
    pub file_id: String,
    pub active: bool,
    pub progress: u32,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub struct AiProgressEvent(pub AiProgressPayload);
