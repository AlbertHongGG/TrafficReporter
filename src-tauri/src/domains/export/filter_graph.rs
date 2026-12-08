use crate::core::error::{AppError, AppResult};
use crate::domains::export::model::ResolutionCap;
use crate::domains::media::model::TimelineClip;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineFilterPlan {
    pub filter_complex: String,
    pub video_map: String,
    pub audio_map: Option<String>,
    pub total_duration_ms: u32,
}

pub fn resolve_clip_source_time_ms(clips: &[TimelineClip], playhead_ms: u32) -> AppResult<u32> {
    for clip in clips {
        let duration = clip.out_point_ms.saturating_sub(clip.in_point_ms);
        let end = clip.start_ms.saturating_add(duration);
        if playhead_ms >= clip.start_ms && playhead_ms <= end {
            return Ok(clip.in_point_ms.saturating_add(playhead_ms - clip.start_ms));
        }
    }
    Err(AppError::InvalidOperation(
        "Playhead is not inside any active clip segment".to_string(),
    ))
}

pub fn build_timeline_filter_graph(
    clips: &[TimelineClip],
    has_source_audio: bool,
    resolution: ResolutionCap,
    source_height: u32,
) -> AppResult<TimelineFilterPlan> {
    if clips.is_empty() {
        return Err(AppError::InvalidOperation(
            "No clips available to export".to_string(),
        ));
    }

    let include_audio = has_source_audio && clips.iter().any(|c| !c.muted);
    let mut parts = Vec::new();
    let mut v_labels = Vec::with_capacity(clips.len());
    let mut a_labels = Vec::with_capacity(clips.len());
    let mut total_duration_ms: u32 = 0;

    for (idx, clip) in clips.iter().enumerate() {
        let dur_ms = clip.out_point_ms.saturating_sub(clip.in_point_ms);
        if dur_ms == 0 {
            continue;
        }
        total_duration_ms = total_duration_ms.saturating_add(dur_ms);

        let in_s = clip.in_point_ms as f64 / 1000.0;
        let out_s = clip.out_point_ms as f64 / 1000.0;
        let dur_s = dur_ms as f64 / 1000.0;

        let v_label = format!("[v{idx}]");
        parts.push(format!(
            "[0:v]trim=start={in_s:.3}:end={out_s:.3},setpts=PTS-STARTPTS{v_label}"
        ));
        v_labels.push(v_label);

        if include_audio {
            let a_label = format!("[a{idx}]");
            if clip.muted {
                parts.push(format!(
                    "anullsrc=r=48000:cl=stereo,atrim=duration={dur_s:.3}{a_label}"
                ));
            } else {
                parts.push(format!(
                    "[0:a]atrim=start={in_s:.3}:end={out_s:.3},asetpts=PTS-STARTPTS{a_label}"
                ));
            }
            a_labels.push(a_label);
        }
    }

    if v_labels.is_empty() {
        return Err(AppError::InvalidOperation(
            "All clips have zero duration".to_string(),
        ));
    }

    let count = v_labels.len();
    let needs_scale = resolution
        .max_height()
        .is_some_and(|cap_h| source_height > cap_h);

    let v_pre_scale = if count == 1 && !needs_scale {
        v_labels[0].clone()
    } else if count == 1 {
        v_labels[0].clone()
    } else {
        parts.push(format!(
            "{}concat=n={count}:v=1:a=0[vcat]",
            v_labels.join("")
        ));
        "[vcat]".to_string()
    };

    let video_map = if let Some(cap_h) = resolution.max_height().filter(|_| needs_scale) {
        parts.push(format!(
            "{v_pre_scale}scale=-2:{cap_h}:flags=lanczos[vout]"
        ));
        "[vout]".to_string()
    } else {
        v_pre_scale
    };

    let audio_map = if include_audio {
        if count == 1 {
            Some(a_labels[0].clone())
        } else {
            parts.push(format!(
                "{}concat=n={count}:v=0:a=1[aout]",
                a_labels.join("")
            ));
            Some("[aout]".to_string())
        }
    } else {
        None
    };

    Ok(TimelineFilterPlan {
        filter_complex: parts.join(";"),
        video_map,
        audio_map,
        total_duration_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_multi_clip_concat_with_muted_gap_and_1080p_scale() {
        let clips = vec![
            TimelineClip {
                id: "c1".into(),
                start_ms: 0,
                in_point_ms: 1000,
                out_point_ms: 4000,
                muted: false,
            },
            TimelineClip {
                id: "c2".into(),
                start_ms: 3000,
                in_point_ms: 5000,
                out_point_ms: 7000,
                muted: true,
            },
        ];

        let plan =
            build_timeline_filter_graph(&clips, true, ResolutionCap::P1080, 2160).unwrap();
        assert_eq!(plan.total_duration_ms, 5000);
        assert_eq!(plan.video_map, "[vout]");
        assert_eq!(plan.audio_map.as_deref(), Some("[aout]"));
        assert!(plan.filter_complex.contains("anullsrc"));
        assert!(plan.filter_complex.contains("scale=-2:1080:flags=lanczos"));
    }

    #[test]
    fn omits_audio_map_when_all_clips_muted() {
        let clips = vec![TimelineClip {
            id: "c1".into(),
            start_ms: 0,
            in_point_ms: 0,
            out_point_ms: 3000,
            muted: true,
        }];
        let plan =
            build_timeline_filter_graph(&clips, true, ResolutionCap::Original, 1080).unwrap();
        assert_eq!(plan.audio_map, None);
        assert_eq!(plan.video_map, "[v0]");
    }
}
