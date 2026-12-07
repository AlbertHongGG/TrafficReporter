use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::domains::media::model::{
    MarkerRect, MediaFile, MediaStatus, MediaWorkspaceSnapshot, ProbedMediaInfo, TimelineClip,
};

pub const MIN_CLIP_DURATION_MS: u32 = 100;
pub const DEFAULT_ZOOM: f64 = 60.0;
pub const DEFAULT_PREVIEW_VOLUME: f64 = 0.85;

#[derive(Default)]
pub struct MediaStore {
    files: Vec<MediaFile>,
    active_file_id: Option<String>,
    revision: u32,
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
                marker_rect: None,
                playhead_ms: 0,
                zoom: DEFAULT_ZOOM,
                preview_muted: false,
                preview_volume: DEFAULT_PREVIEW_VOLUME,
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
        Ok(self.bump())
    }

    pub fn move_clip(
        &mut self,
        file_id: &str,
        clip_id: &str,
        start_ms: u32,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        let file = self.find_file_mut(file_id)?;
        let clip = file
            .clips
            .iter_mut()
            .find(|c| c.id == clip_id)
            .ok_or_else(|| AppError::NotFound(format!("Clip not found: {clip_id}")))?;
        clip.start_ms = start_ms;
        file.clips.sort_by_key(|c| c.start_ms);
        Ok(self.bump())
    }

    pub fn trim_clip_start(
        &mut self,
        file_id: &str,
        clip_id: &str,
        in_point_ms: u32,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        let file = self.find_file_mut(file_id)?;
        let clip = file
            .clips
            .iter_mut()
            .find(|c| c.id == clip_id)
            .ok_or_else(|| AppError::NotFound(format!("Clip not found: {clip_id}")))?;
        let max_in = clip.out_point_ms.saturating_sub(MIN_CLIP_DURATION_MS);
        let next_in = in_point_ms.min(max_in);
        if next_in >= clip.in_point_ms {
            clip.start_ms = clip.start_ms.saturating_add(next_in - clip.in_point_ms);
        } else {
            clip.start_ms = clip.start_ms.saturating_sub(clip.in_point_ms - next_in);
        }
        clip.in_point_ms = next_in;
        Ok(self.bump())
    }

    pub fn trim_clip_end(
        &mut self,
        file_id: &str,
        clip_id: &str,
        out_point_ms: u32,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        let file = self.find_file_mut(file_id)?;
        let max_duration = file.duration_ms.max(MIN_CLIP_DURATION_MS);
        let clip = file
            .clips
            .iter_mut()
            .find(|c| c.id == clip_id)
            .ok_or_else(|| AppError::NotFound(format!("Clip not found: {clip_id}")))?;
        let min_out = clip.in_point_ms.saturating_add(MIN_CLIP_DURATION_MS);
        clip.out_point_ms = out_point_ms.clamp(min_out, max_duration);
        Ok(self.bump())
    }

    pub fn split_clip(
        &mut self,
        file_id: &str,
        clip_id: &str,
        playhead_ms: u32,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        let file = self.find_file_mut(file_id)?;
        let idx = file
            .clips
            .iter()
            .position(|c| c.id == clip_id)
            .ok_or_else(|| AppError::NotFound(format!("Clip not found: {clip_id}")))?;

        let clip = &file.clips[idx];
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
        let file = self.find_file_mut(file_id)?;
        file.clips.retain(|c| !clip_ids.contains(&c.id));
        file.selected_clip_ids.retain(|id| !clip_ids.contains(id));
        Ok(self.bump())
    }

    pub fn set_clips_muted(
        &mut self,
        file_id: &str,
        clip_ids: Vec<String>,
        muted: bool,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        let file = self.find_file_mut(file_id)?;
        for clip in &mut file.clips {
            if clip_ids.is_empty() || clip_ids.contains(&clip.id) {
                clip.muted = muted;
            }
        }
        Ok(self.bump())
    }

    pub fn set_marker(
        &mut self,
        file_id: &str,
        marker: Option<MarkerRect>,
    ) -> AppResult<MediaWorkspaceSnapshot> {
        let file = self.find_file_mut(file_id)?;
        file.marker_rect = marker.map(|m| MarkerRect {
            x: m.x.clamp(0.0, 1.0),
            y: m.y.clamp(0.0, 1.0),
            width: m.width.clamp(0.02, 1.0),
            height: m.height.clamp(0.02, 1.0),
        });
        Ok(self.bump())
    }

    /// High-frequency UI preferences (playhead, zoom, volume) update in-place without
    /// triggering a full workspace broadcast so 60fps playback never loops back.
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
            file.zoom = z.clamp(5.0, 600.0);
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
        }
    }

    #[test]
    fn import_split_trim_and_delete_clip_lifecycle() {
        let mut store = MediaStore::default();
        let snap = store.import_files(vec![sample_probe("C:/video/a.mp4", 10_000)]);
        assert_eq!(snap.files.len(), 1);
        let file_id = snap.active_file_id.clone().unwrap();
        let clip_id = snap.files[0].clips[0].id.clone();

        // Split at 4000ms
        let after_split = store.split_clip(&file_id, &clip_id, 4000).unwrap();
        assert_eq!(after_split.files[0].clips.len(), 2);
        assert_eq!(after_split.files[0].clips[0].out_point_ms, 4000);
        assert_eq!(after_split.files[0].clips[1].start_ms, 4000);
        assert_eq!(after_split.files[0].clips[1].in_point_ms, 4000);

        // Trim start of second clip forward by 500ms
        let second_id = after_split.files[0].clips[1].id.clone();
        let after_trim = store.trim_clip_start(&file_id, &second_id, 4500).unwrap();
        assert_eq!(after_trim.files[0].clips[1].in_point_ms, 4500);
        assert_eq!(after_trim.files[0].clips[1].start_ms, 4500);

        // Delete first clip
        let after_del = store.delete_clips(&file_id, vec![clip_id]).unwrap();
        assert_eq!(after_del.files[0].clips.len(), 1);
    }

    #[test]
    fn split_too_close_to_edge_returns_error() {
        let mut store = MediaStore::default();
        let snap = store.import_files(vec![sample_probe("C:/video/a.mp4", 1000)]);
        let file_id = snap.active_file_id.unwrap();
        let clip_id = snap.files[0].clips[0].id.clone();

        let err = store.split_clip(&file_id, &clip_id, 50).unwrap_err();
        assert!(matches!(err, AppError::InvalidOperation(_)));
    }
}
