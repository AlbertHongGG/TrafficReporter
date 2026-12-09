use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MarkerRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RoiMarker {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TimelineClip {
    pub id: String,
    pub start_ms: u32,
    pub in_point_ms: u32,
    pub out_point_ms: u32,
    pub muted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum MediaStatus {
    Ready,
    Missing,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MediaFile {
    pub id: String,
    pub name: String,
    pub path: String,
    pub duration_ms: u32,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub has_audio: bool,
    pub status: MediaStatus,
    pub clips: Vec<TimelineClip>,
    pub selected_clip_ids: Vec<String>,
    pub markers: Vec<RoiMarker>,
    pub playhead_ms: u32,
    pub zoom: f64,
    pub preview_muted: bool,
    pub preview_volume: f64,
    pub thumbnail_path: Option<String>,
    pub can_undo: bool,
    pub can_redo: bool,
}

impl MediaFile {
    pub fn timeline_to_source_ms(&self, timeline_ms: u32) -> Option<u32> {
        for clip in &self.clips {
            let duration = clip.out_point_ms.saturating_sub(clip.in_point_ms);
            let end_ms = clip.start_ms.saturating_add(duration);
            if timeline_ms >= clip.start_ms && timeline_ms <= end_ms {
                return Some(clip.in_point_ms.saturating_add(timeline_ms - clip.start_ms));
            }
        }
        None
    }

    pub fn source_to_timeline_ms(&self, source_ms: u32) -> Option<u32> {
        for clip in &self.clips {
            if source_ms >= clip.in_point_ms && source_ms <= clip.out_point_ms {
                return Some(clip.start_ms.saturating_add(source_ms - clip.in_point_ms));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_between_timeline_and_source_time_across_trimmed_clips() {
        let file = MediaFile {
            id: "f1".into(),
            name: "test.mp4".into(),
            path: "test.mp4".into(),
            duration_ms: 30000,
            width: 1920,
            height: 1080,
            fps: 30.0,
            has_audio: true,
            status: MediaStatus::Ready,
            clips: vec![
                TimelineClip {
                    id: "c1".into(),
                    start_ms: 0,
                    in_point_ms: 10000,
                    out_point_ms: 15000,
                    muted: false,
                },
                TimelineClip {
                    id: "c2".into(),
                    start_ms: 7000,
                    in_point_ms: 20000,
                    out_point_ms: 24000,
                    muted: false,
                },
            ],
            selected_clip_ids: vec![],
            markers: vec![],
            playhead_ms: 0,
            zoom: 60.0,
            preview_muted: false,
            preview_volume: 0.85,
            thumbnail_path: None,
            can_undo: false,
            can_redo: false,
        };

        assert_eq!(file.timeline_to_source_ms(2000), Some(12000));
        assert_eq!(file.timeline_to_source_ms(6000), None); // gap
        assert_eq!(file.timeline_to_source_ms(8500), Some(21500));

        assert_eq!(file.source_to_timeline_ms(12000), Some(2000));
        assert_eq!(file.source_to_timeline_ms(18000), None); // cut out
        assert_eq!(file.source_to_timeline_ms(21500), Some(8500));
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MediaWorkspaceSnapshot {
    pub files: Vec<MediaFile>,
    pub active_file_id: Option<String>,
    pub revision: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProbedMediaInfo {
    pub name: String,
    pub path: String,
    pub duration_ms: u32,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub has_audio: bool,
    pub thumbnail_path: Option<String>,
}
