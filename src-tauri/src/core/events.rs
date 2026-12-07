use serde::{Deserialize, Serialize};
use specta::Type;
use tauri_specta::Event;

use crate::domains::media::model::MediaWorkspaceSnapshot;

#[derive(Debug, Clone, Serialize, Deserialize, Type, Event)]
pub struct MediaStateChangedEvent(pub MediaWorkspaceSnapshot);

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
