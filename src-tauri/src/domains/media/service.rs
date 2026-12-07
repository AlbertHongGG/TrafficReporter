use std::collections::HashMap;
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::domains::media::history::{EditHistory, EditState};
use crate::domains::media::model::{
    MarkerRect, MediaFile, MediaStatus, MediaWorkspaceSnapshot, ProbedMediaInfo, RoiMarker,
    TimelineClip,
};

pub const MIN_CLIP_DURATION_MS: u32 = 100;
pub const DEFAULT_ZOOM: f64 = 60.0;
pub const DEFAULT_PREVIEW_VOLUME: f64 = 0.85;

#[derive(Default)]
pub struct MediaStore {
    files: Vec<MediaFile>,
    active_file_id: Option<String>,
    revision: u32,
    histories: HashMap<String, EditHistory>,
}

fn capture_edit_state(file: &MediaFile) -> EditState {
    EditState {
        clips: file.clips.clone(),
        selected_clip_ids: file.selected_clip_ids.clone(),
        markers: file.markers.clone(),
    }
}

fn apply_edit_state(file: &mut MediaFile, state: EditState) {
    file.clips = state.clips;
    file.selected_clip_ids = state.selected_clip_ids;
    file.markers = state.markers;
    normalize_clip_selection(file);
}

fn normalize_clip_selection(file: &mut MediaFile) {
    file.selected_clip_ids
        .retain(|id| file.clips.iter().any(|c| &c.id == id));
    if file.clips.len() == 1 {
        file.selected_clip_ids = vec![file.clips[0].id.clone()];
    } else if file.selected_clip_ids.is_empty() {
        if let Some(first) = file.clips.first() {
            file.selected_clip_ids = vec![first.id.clone()];
        }
    }
}

fn clamp_marker_rect(rect: MarkerRect) -> MarkerRect {
    let width = rect.width.clamp(0.02, 1.0);
    let height = rect.height.clamp(0.02, 1.0);
    MarkerRect {
        x: rect.x.clamp(0.0, (1.0 - width).max(0.0)),
        y: rect.y.clamp(0.0, (1.0 - height).max(0.0)),
        width,
        height,
    }
}

impl MediaStore {
    pub fn snapshot(&self) -> MediaWorkspaceSnapshot {
        MediaWorkspaceSnapshot {
            files: self.files.clone(),
            active_file_id: self.active_file_id.clone(),
            revision: self.revision,
        }
    }

    fn bump(&mut self) -> MediaWorkspaceSnapshot {
        self.revision = self.revision.saturating_add(1);
        self.snapshot()
    }

    fn find_file_mut(&mut self, file_id: &str) -> AppResult<&mut MediaFile> {
        self.files
            .iter_mut()
            .find(|f| f.id == file_id)
            .ok_or_else(|| AppError::NotFound(format!("Media file not found: {file_id}")))
    }

    fn sync_history_flags(&mut self, file_id: &str) {
        let (can_undo, can_redo) = self
            .histories
            .get(file_id)
            .map(|h| (h.can_undo(), h.can_redo()))
            .unwrap_or((false, false));
        if let Some(file) = self.files.iter_mut().find(|f| f.id == file_id) {
            file.can_undo = can_undo;
            file.can_redo = can_redo;
        }
    }

    fn record_undo(&mut self, file_id: &str) -> AppResult<()> {
        let state = {
            let file = self.find_file_mut(file_id)?;
            capture_edit_state(file)
        };
        self.histories
            .entry(file_id.to_string())
            .or_default()
            .push_undo(state);
        self.sync_history_flags(file_id);
        Ok(())
    }

    pub fn import_files(&mut self, probed_list: Vec<ProbedMediaInfo>) -> MediaWorkspaceSnapshot {
        let mut last_id: Option<String> = None;

        for info in probed_list {
            if let Some(existing) = self.files.iter_mut().find(|f| f.path == info.path) {
                existing.name = info.name;
                existing.duration_ms = info.duration_ms;
                existing.width = info.width;
                existing.height = info.height;
                existing.fps = info.fps;
                existing.has_audio = info.has_audio;
                existing.thumbnail_path = info.thumbnail_path;
                existing.status = MediaStatus::Ready;
                last_id = Some(existing.id.clone());
                continue;
            }

            let file_id = Uuid::new_v4().to_string();
            let clip_id = Uuid::new_v4().to_string();
            let initial_clip = TimelineClip {
                id: clip_id.clone(),
                start_ms: 0,
                in_point_ms: 0,
                out_point_ms: info.duration_ms.max(MIN_CLIP_DURATION_MS),
                muted: false,
            };

            self.files.push(MediaFile {
                id: file_id.clone(),
                name: info.name,
                path: info.path,
                duration_ms: info.duration_ms,
                width: info.width,
                height: info.height,
                fps: info.fps,
                has_audio: info.has_audio,
                status: MediaStatus::Ready,
                clips: vec![initial_clip],
                selected_clip_ids: vec![clip_id],
                markers: Vec::new(),
                playhead_ms: 0,
                zoom: DEFAULT_ZOOM,
                preview_muted: false,
                preview_volume: DEFAULT_PREVIEW_VOLUME,
                thumbnail_path: info.thumbnail_path,
                can_undo: false,
                can_redo: false,
            });
            last_id = Some(file_id);
        }

        if let Some(id) = last_id {
            self.active_file_id = Some(id);
        }

        self.bump()
    }

    pub fn relink_file(
        &mut self,
        file_id: &str,
        info: ProbedMediaInfo,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        let file = self.find_file_mut(file_id)?;
        file.name = info.name;
        file.path = info.path;
        file.duration_ms = info.duration_ms;
        file.width = info.width;
        file.height = info.height;
        file.fps = info.fps;
        file.has_audio = info.has_audio;
        file.thumbnail_path = info.thumbnail_path;
        file.status = MediaStatus::Ready;
        Ok(self.bump())
    }

    pub fn remove_file(&mut self, file_id: &str) -> AppResult<MediaWorkspaceSnapshot> {
        let idx = self
            .files
            .iter()
            .position(|f| f.id == file_id)
            .ok_or_else(|| AppError::NotFound(format!("Media file not found: {file_id}")))?;
        self.files.remove(idx);
        self.histories.remove(file_id);

        if self.active_file_id.as_deref() == Some(file_id) {
            self.active_file_id = self
                .files
                .get(idx)
                .or_else(|| self.files.last())
                .map(|f| f.id.clone());
        }

        Ok(self.bump())
    }

    pub fn set_active_file(&mut self, file_id: &str) -> AppResult<MediaWorkspaceSnapshot> {
        if !self.files.iter().any(|f| f.id == file_id) {
            return Err(AppError::NotFound(format!("Media file not found: {file_id}")));
        }
        self.active_file_id = Some(file_id.to_string());
        Ok(self.bump())
    }

    pub fn select_clips(
        &mut self,
        file_id: &str,
        clip_ids: Vec<String>,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        let file = self.find_file_mut(file_id)?;
        file.selected_clip_ids = clip_ids;
        normalize_clip_selection(file);
        Ok(self.bump())
    }

    pub fn move_clip(
        &mut self,
        file_id: &str,
        clip_id: &str,
        start_ms: u32,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        {
            let file = self.find_file_mut(file_id)?;
            if !file.clips.iter().any(|c| c.id == clip_id) {
                return Err(AppError::NotFound(format!("Clip not found: {clip_id}")));
            }
        }
        self.record_undo(file_id)?;
        let file = self.find_file_mut(file_id)?;
        if let Some(clip) = file.clips.iter_mut().find(|c| c.id == clip_id) {
            clip.start_ms = start_ms;
        }
        file.clips.sort_by_key(|c| c.start_ms);
        Ok(self.bump())
    }

    pub fn trim_clip_start(
        &mut self,
        file_id: &str,
        clip_id: &str,
        in_point_ms: u32,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        {
            let file = self.find_file_mut(file_id)?;
            if !file.clips.iter().any(|c| c.id == clip_id) {
                return Err(AppError::NotFound(format!("Clip not found: {clip_id}")));
            }
        }
        self.record_undo(file_id)?;
        let file = self.find_file_mut(file_id)?;
        if let Some(clip) = file.clips.iter_mut().find(|c| c.id == clip_id) {
            let max_in = clip.out_point_ms.saturating_sub(MIN_CLIP_DURATION_MS);
            let next_in = in_point_ms.min(max_in);
            if next_in >= clip.in_point_ms {
                clip.start_ms = clip.start_ms.saturating_add(next_in - clip.in_point_ms);
            } else {
                clip.start_ms = clip.start_ms.saturating_sub(clip.in_point_ms - next_in);
            }
            clip.in_point_ms = next_in;
        }
        Ok(self.bump())
    }

    pub fn trim_clip_end(
        &mut self,
        file_id: &str,
        clip_id: &str,
        out_point_ms: u32,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        {
            let file = self.find_file_mut(file_id)?;
            if !file.clips.iter().any(|c| c.id == clip_id) {
                return Err(AppError::NotFound(format!("Clip not found: {clip_id}")));
            }
        }
        self.record_undo(file_id)?;
        let file = self.find_file_mut(file_id)?;
        let max_duration = file.duration_ms.max(MIN_CLIP_DURATION_MS);
        if let Some(clip) = file.clips.iter_mut().find(|c| c.id == clip_id) {
            let min_out = clip.in_point_ms.saturating_add(MIN_CLIP_DURATION_MS);
            clip.out_point_ms = out_point_ms.clamp(min_out, max_duration);
        }
        Ok(self.bump())
    }

    pub fn split_clip(
        &mut self,
        file_id: &str,
        clip_id: &str,
        playhead_ms: u32,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        {
            let file = self.find_file_mut(file_id)?;
            let clip = file
                .clips
                .iter()
                .find(|c| c.id == clip_id)
                .ok_or_else(|| AppError::NotFound(format!("Clip not found: {clip_id}")))?;
            let clip_duration = clip.out_point_ms.saturating_sub(clip.in_point_ms);
            let offset_ms = playhead_ms.saturating_sub(clip.start_ms);
            if playhead_ms < clip.start_ms
                || offset_ms < MIN_CLIP_DURATION_MS
                || clip_duration.saturating_sub(offset_ms) < MIN_CLIP_DURATION_MS
            {
                return Err(AppError::InvalidOperation(
                    "Playhead is too close to clip boundary to split".to_string(),
                ));
            }
        }

        self.record_undo(file_id)?;
        let file = self.find_file_mut(file_id)?;
        let idx = file
            .clips
            .iter()
            .position(|c| c.id == clip_id)
            .ok_or_else(|| AppError::NotFound(format!("Clip not found: {clip_id}")))?;
        let clip = &file.clips[idx];
        let offset_ms = playhead_ms.saturating_sub(clip.start_ms);
        let split_source_ms = clip.in_point_ms.saturating_add(offset_ms);
        let right_id = Uuid::new_v4().to_string();
        let right_clip = TimelineClip {
            id: right_id.clone(),
            start_ms: clip.start_ms.saturating_add(offset_ms),
            in_point_ms: split_source_ms,
            out_point_ms: clip.out_point_ms,
            muted: clip.muted,
        };

        file.clips[idx].out_point_ms = split_source_ms;
        file.clips.insert(idx + 1, right_clip);
        file.selected_clip_ids = vec![right_id];
        Ok(self.bump())
    }

    pub fn delete_clips(
        &mut self,
        file_id: &str,
        clip_ids: Vec<String>,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        if clip_ids.is_empty() {
            return Ok(self.snapshot());
        }
        {
            let file = self.find_file_mut(file_id)?;
            let remaining = file
                .clips
                .iter()
                .filter(|c| !clip_ids.contains(&c.id))
                .count();
            if remaining == 0 {
                return Err(AppError::InvalidOperation(
                    "Cannot delete the last remaining segment".to_string(),
                ));
            }
        }

        self.record_undo(file_id)?;
        let file = self.find_file_mut(file_id)?;
        file.clips.retain(|c| !clip_ids.contains(&c.id));
        normalize_clip_selection(file);
        Ok(self.bump())
    }

    pub fn set_clips_muted(
        &mut self,
        file_id: &str,
        clip_ids: Vec<String>,
        muted: bool,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        {
            let file = self.find_file_mut(file_id)?;
            if file.clips.is_empty() {
                return Ok(self.snapshot());
            }
        }
        self.record_undo(file_id)?;
        let file = self.find_file_mut(file_id)?;
        for clip in &mut file.clips {
            if clip_ids.is_empty() || clip_ids.contains(&clip.id) {
                clip.muted = muted;
            }
        }
        Ok(self.bump())
    }

    pub fn add_marker(
        &mut self,
        file_id: &str,
        rect: Option<MarkerRect>,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        let count = self.find_file_mut(file_id)?.markers.len();
        self.record_undo(file_id)?;
        let stagger = ((count % 5) as f64) * 0.03;
        let base = rect.unwrap_or(MarkerRect {
            x: 0.32 + stagger,
            y: 0.32 + stagger,
            width: 0.28,
            height: 0.28,
        });
        let clamped = clamp_marker_rect(base);
        let file = self.find_file_mut(file_id)?;
        file.markers.push(RoiMarker {
            id: Uuid::new_v4().to_string(),
            x: clamped.x,
            y: clamped.y,
            width: clamped.width,
            height: clamped.height,
        });
        Ok(self.bump())
    }

    pub fn update_marker(
        &mut self,
        file_id: &str,
        marker_id: &str,
        rect: MarkerRect,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        {
            let file = self.find_file_mut(file_id)?;
            if !file.markers.iter().any(|m| m.id == marker_id) {
                return Err(AppError::NotFound(format!("Marker not found: {marker_id}")));
            }
        }
        self.record_undo(file_id)?;
        let clamped = clamp_marker_rect(rect);
        let file = self.find_file_mut(file_id)?;
        if let Some(marker) = file.markers.iter_mut().find(|m| m.id == marker_id) {
            marker.x = clamped.x;
            marker.y = clamped.y;
            marker.width = clamped.width;
            marker.height = clamped.height;
        }
        Ok(self.bump())
    }

    pub fn remove_marker(
        &mut self,
        file_id: &str,
        marker_id: &str,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        {
            let file = self.find_file_mut(file_id)?;
            if !file.markers.iter().any(|m| m.id == marker_id) {
                return Err(AppError::NotFound(format!("Marker not found: {marker_id}")));
            }
        }
        self.record_undo(file_id)?;
        let file = self.find_file_mut(file_id)?;
        file.markers.retain(|m| m.id != marker_id);
        Ok(self.bump())
    }

    pub fn clear_markers(&mut self, file_id: &str) -> AppResult<MediaWorkspaceSnapshot> {
        {
            let file = self.find_file_mut(file_id)?;
            if file.markers.is_empty() {
                return Ok(self.snapshot());
            }
        }
        self.record_undo(file_id)?;
        let file = self.find_file_mut(file_id)?;
        file.markers.clear();
        Ok(self.bump())
    }

    pub fn undo(&mut self, file_id: &str) -> AppResult<MediaWorkspaceSnapshot> {
        let current = {
            let file = self.find_file_mut(file_id)?;
            capture_edit_state(file)
        };
        let prev = self
            .histories
            .get_mut(file_id)
            .and_then(|h| h.undo(current))
            .ok_or_else(|| AppError::InvalidOperation("Nothing to undo".to_string()))?;

        let file = self.find_file_mut(file_id)?;
        apply_edit_state(file, prev);
        self.sync_history_flags(file_id);
        Ok(self.bump())
    }

    pub fn redo(&mut self, file_id: &str) -> AppResult<MediaWorkspaceSnapshot> {
        let current = {
            let file = self.find_file_mut(file_id)?;
            capture_edit_state(file)
        };
        let next = self
            .histories
            .get_mut(file_id)
            .and_then(|h| h.redo(current))
            .ok_or_else(|| AppError::InvalidOperation("Nothing to redo".to_string()))?;

        let file = self.find_file_mut(file_id)?;
        apply_edit_state(file, next);
        self.sync_history_flags(file_id);
        Ok(self.bump())
    }

    pub fn update_viewport_prefs(
        &mut self,
        file_id: &str,
        playhead_ms: Option<u32>,
        zoom: Option<f64>,
        preview_muted: Option<bool>,
        preview_volume: Option<f64>,
    ) -> AppResult<()> {
        let file = self.find_file_mut(file_id)?;
        if let Some(ms) = playhead_ms {
            file.playhead_ms = ms;
        }
        if let Some(z) = zoom {
            file.zoom = z.clamp(5.0, 4000.0);
        }
        if let Some(muted) = preview_muted {
            file.preview_muted = muted;
        }
        if let Some(vol) = preview_volume {
            file.preview_volume = vol.clamp(0.0, 1.0);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_probe(path: &str, duration_ms: u32) -> ProbedMediaInfo {
        ProbedMediaInfo {
            name: "clip.mp4".to_string(),
            path: path.to_string(),
            duration_ms,
            width: 1920,
            height: 1080,
            fps: 30.0,
            has_audio: true,
            thumbnail_path: None,
        }
    }

    #[test]
    fn single_clip_remains_selected_even_if_cleared() {
        let mut store = MediaStore::default();
        let snap = store.import_files(vec![sample_probe("C:/video/a.mp4", 5_000)]);
        let file_id = snap.active_file_id.unwrap();
        let clip_id = snap.files[0].clips[0].id.clone();

        let after_clear = store.select_clips(&file_id, Vec::new()).unwrap();
        assert_eq!(after_clear.files[0].selected_clip_ids, vec![clip_id]);
    }

    #[test]
    fn cannot_delete_last_remaining_clip_and_supports_undo_redo() {
        let mut store = MediaStore::default();
        let snap = store.import_files(vec![sample_probe("C:/video/a.mp4", 10_000)]);
        let file_id = snap.active_file_id.clone().unwrap();
        let clip_id = snap.files[0].clips[0].id.clone();

        // Deleting the only clip must fail
        let err = store.delete_clips(&file_id, vec![clip_id.clone()]).unwrap_err();
        assert!(matches!(err, AppError::InvalidOperation(_)));

        // Split, then delete one, then undo & redo
        let after_split = store.split_clip(&file_id, &clip_id, 4000).unwrap();
        assert_eq!(after_split.files[0].clips.len(), 2);
        assert!(after_split.files[0].can_undo);

        let after_del = store.delete_clips(&file_id, vec![clip_id]).unwrap();
        assert_eq!(after_del.files[0].clips.len(), 1);

        let after_undo = store.undo(&file_id).unwrap();
        assert_eq!(after_undo.files[0].clips.len(), 2);
        assert!(after_undo.files[0].can_redo);

        let after_redo = store.redo(&file_id).unwrap();
        assert_eq!(after_redo.files[0].clips.len(), 1);
    }

    #[test]
    fn multi_marker_crud_and_undo() {
        let mut store = MediaStore::default();
        let snap = store.import_files(vec![sample_probe("C:/video/a.mp4", 5_000)]);
        let file_id = snap.active_file_id.unwrap();

        let s1 = store.add_marker(&file_id, None).unwrap();
        let s2 = store.add_marker(&file_id, None).unwrap();
        assert_eq!(s2.files[0].markers.len(), 2);

        let m1_id = s1.files[0].markers[0].id.clone();
        let s3 = store.remove_marker(&file_id, &m1_id).unwrap();
        assert_eq!(s3.files[0].markers.len(), 1);

        let s4 = store.undo(&file_id).unwrap();
        assert_eq!(s4.files[0].markers.len(), 2);

        let s5 = store.clear_markers(&file_id).unwrap();
        assert_eq!(s5.files[0].markers.len(), 0);
    }
}
