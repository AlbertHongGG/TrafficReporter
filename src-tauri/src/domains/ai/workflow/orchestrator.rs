use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Deserialize;
use serde_json::json;

use crate::core::error::{AppError, AppResult};
use crate::core::process::resolve_binary;
use crate::domains::ai::agents::evidence_curator::{
    CandidateFrameInput, CurateEvidenceInput, EvidenceCuratorAgent,
};
use crate::domains::ai::agents::video_event_locator::{LocateEventsInput, VideoEventLocatorAgent};
use crate::domains::ai::model::{AiKeyframe, AiVerdict, AiViolationEvent};
use crate::domains::ai::workflow::frame_extractor::extract_original_frames;
use crate::domains::lpr::model::LprNormalizedBox;
use crate::domains::lpr::worker::LprWorkerManager;

pub struct AiTargetSeed {
    pub video_path: String,
    pub target_label: String,
    pub target_plate: Option<String>,
    pub anchor_box: LprNormalizedBox,
    pub anchor_timestamp_ms: u32,
}

pub struct PreparedClipInfo {
    pub clip_path: PathBuf,
    pub target_thumb_path: Option<PathBuf>,
    pub start_ms: u32,
    pub end_ms: u32,
    pub frame_count: u32,
}

pub struct OrchestratedResult {
    pub presence_start_ms: u32,
    pub presence_end_ms: u32,
    pub violations: Vec<AiViolationEvent>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PythonPrepareClipResponse {
    clip_path: String,
    target_thumbnail_path: Option<String>,
    start_ms: u32,
    end_ms: u32,
    frame_count: u32,
}

pub fn map_clip_sec_to_source_ms(
    clip_sec: f64,
    clip_duration_sec: f64,
    presence_start_ms: u32,
    presence_end_ms: u32,
) -> u32 {
    if clip_duration_sec <= 0.0 || presence_end_ms <= presence_start_ms {
        return presence_start_ms;
    }
    let ratio = (clip_sec / clip_duration_sec).clamp(0.0, 1.0);
    let span = (presence_end_ms - presence_start_ms) as f64;
    presence_start_ms + (span * ratio).round() as u32
}

pub fn prepare_review_clip(
    worker: &LprWorkerManager,
    seed: &AiTargetSeed,
    mut on_progress: impl FnMut(u32, String),
) -> AppResult<PreparedClipInfo> {
    let ffmpeg_path = resolve_binary("ffmpeg").to_string_lossy().into_owned();
    let payload = json!({
        "videoPath": seed.video_path,
        "anchorBox": seed.anchor_box,
        "anchorTimestampMs": seed.anchor_timestamp_ms,
        "ffmpegPath": ffmpeg_path,
        "stepMs": 500,
    });

    let val = worker.execute("prepare_ai_clip", payload, |_stage, pct, msg| {
        // Step 0 maps to 5%..40% of overall AI workflow
        let scaled = 5 + ((pct.min(100) * 35) / 100);
        on_progress(scaled, msg);
    })?;

    let parsed: PythonPrepareClipResponse = serde_json::from_value(val)
        .map_err(|e| AppError::Internal(format!("Invalid prepare_ai_clip response: {e}")))?;

    Ok(PreparedClipInfo {
        clip_path: PathBuf::from(parsed.clip_path),
        target_thumb_path: parsed.target_thumbnail_path.map(PathBuf::from),
        start_ms: parsed.start_ms,
        end_ms: parsed.end_ms,
        frame_count: parsed.frame_count.max(1),
    })
}

pub async fn run_evidence_pipeline(
    locator: &VideoEventLocatorAgent,
    curator: &EvidenceCuratorAgent,
    seed: &AiTargetSeed,
    prepared: &PreparedClipInfo,
    optional_prompt: &str,
    run_dir: &PathBuf,
    cancel_flag: &AtomicBool,
    mut on_progress: impl FnMut(u32, String),
) -> AppResult<OrchestratedResult> {
    if cancel_flag.load(Ordering::SeqCst) {
        return Err(AppError::InvalidOperation("Cancelled by user".to_string()));
    }

    let clip_duration_sec = (prepared.frame_count as f64) / 2.0; // Encoded at 2 FPS
    on_progress(45, "AI inspecting 1080p review clip...".to_string());

    let located_events = locator
        .locate(LocateEventsInput {
            review_clip_path: prepared.clip_path.clone(),
            target_thumb_path: prepared.target_thumb_path.clone(),
            clip_duration_sec,
            target_label: seed.target_label.clone(),
            target_plate: seed.target_plate.clone(),
            optional_prompt: optional_prompt.to_string(),
        })
        .await
        .map_err(|e| AppError::InvalidOperation(e.to_string()))?;

    // Clean up review clip MP4 and temporary reference thumbnail once Stage 1 completes
    let _ = fs::remove_file(&prepared.clip_path);
    if let Some(ref thumb) = prepared.target_thumb_path {
        let _ = fs::remove_file(thumb);
    }

    if cancel_flag.load(Ordering::SeqCst) {
        return Err(AppError::InvalidOperation("Cancelled by user".to_string()));
    }

    if located_events.is_empty() {
        on_progress(100, "No clear violation found".to_string());
        return Ok(OrchestratedResult {
            presence_start_ms: prepared.start_ms,
            presence_end_ms: prepared.end_ms,
            violations: vec![AiViolationEvent {
                id: "v-none".to_string(),
                title: "未發現明確違規".to_string(),
                verdict: AiVerdict::NoViolation,
                confidence: 90,
                start_ms: prepared.start_ms,
                end_ms: prepared.end_ms,
                summary: "AI 檢視目標車輛出現區間之連續畫面後，未發現符合描述或明確成立的交通違規行為。".to_string(),
                plate: seed.target_plate.clone(),
                keyframes: vec![],
            }],
        });
    }

    let mut violations = Vec::with_capacity(located_events.len());
    let total_events = located_events.len();

    for (ev_idx, ev) in located_events.into_iter().enumerate() {
        if cancel_flag.load(Ordering::SeqCst) {
            return Err(AppError::InvalidOperation("Cancelled by user".to_string()));
        }

        let start_ms = map_clip_sec_to_source_ms(
            ev.start_sec,
            clip_duration_sec,
            prepared.start_ms,
            prepared.end_ms,
        );
        let end_ms = map_clip_sec_to_source_ms(
            ev.end_sec.max(ev.start_sec + 1.0),
            clip_duration_sec,
            prepared.start_ms,
            prepared.end_ms,
        );

        let pct_extract = 55 + ((ev_idx * 40) / total_events) as u32;
        on_progress(
            pct_extract,
            format!("Extracting original frames ({}/{total_events})...", ev_idx + 1),
        );

        let candidates: Vec<CandidateFrameInput> = tokio::task::spawn_blocking({
            let video_path = seed.video_path.clone();
            let dir = run_dir.clone();
            let flag = AtomicBool::new(cancel_flag.load(Ordering::SeqCst));
            move || extract_original_frames(&video_path, &dir, ev_idx, start_ms, end_ms, 9, &flag)
        })
        .await
        .map_err(|e| AppError::Internal(format!("Frame extractor panicked: {e}")))??;

        let pct_curate = 65 + ((ev_idx * 30) / total_events) as u32;
        on_progress(
            pct_curate,
            format!("Curating evidence chain ({}/{total_events})...", ev_idx + 1),
        );

        let curated = curator
            .curate(CurateEvidenceInput {
                target_thumb_path: None,
                target_label: seed.target_label.clone(),
                target_plate: seed.target_plate.clone(),
                event_title: ev.title.clone(),
                event_reason: ev.reason.clone(),
                optional_prompt: optional_prompt.to_string(),
                frames: candidates.clone(),
            })
            .await
            .map_err(|e| AppError::InvalidOperation(e.to_string()))?;

        let mut kept_indices = HashSet::new();
        let mut keyframes = Vec::new();

        for (k_idx, choice) in curated.selected_frames.into_iter().enumerate() {
            if let Some(cand) = candidates.get(choice.frame_index) {
                if kept_indices.insert(choice.frame_index) {
                    keyframes.push(AiKeyframe {
                        id: format!("kf-{ev_idx}-{k_idx}"),
                        timestamp_ms: cand.timestamp_ms,
                        caption: choice.caption,
                        image_path: cand.image_path.to_string_lossy().into_owned(),
                    });
                }
            }
        }

        // Remove unselected candidate frame JPEGs immediately
        for (idx, cand) in candidates.iter().enumerate() {
            if !kept_indices.contains(&idx) {
                let _ = fs::remove_file(&cand.image_path);
            }
        }

        violations.push(AiViolationEvent {
            id: format!("v-{}", ev_idx + 1),
            title: ev.title,
            verdict: curated.verdict,
            confidence: curated.confidence.min(100),
            start_ms: curated.refined_start_ms,
            end_ms: curated.refined_end_ms.max(curated.refined_start_ms),
            summary: curated.summary,
            plate: seed.target_plate.clone(),
            keyframes,
        });
    }

    on_progress(100, "AI evidence complete".to_string());
    Ok(OrchestratedResult {
        presence_start_ms: prepared.start_ms,
        presence_end_ms: prepared.end_ms,
        violations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use std::sync::{Arc, Mutex};
    use crate::domains::ai::agents::AgentRuntime;
    use crate::domains::ai::providers::{AiProvider, GenerateRequest, GenerateResponse, ProviderError};

    struct MockProvider {
        responses: Mutex<Vec<String>>,
    }

    #[async_trait]
    impl AiProvider for MockProvider {
        fn name(&self) -> &'static str {
            "mock"
        }
        fn model(&self) -> &str {
            "mock-model"
        }
        async fn generate(&self, _req: &GenerateRequest) -> Result<GenerateResponse, ProviderError> {
            let text = self.responses.lock().unwrap().remove(0);
            Ok(GenerateResponse { text, usage: None })
        }
    }

    #[test]
    fn maps_clip_seconds_linearly_to_source_ms() {
        assert_eq!(map_clip_sec_to_source_ms(0.0, 10.0, 20000, 40000), 20000);
        assert_eq!(map_clip_sec_to_source_ms(5.0, 10.0, 20000, 40000), 30000);
        assert_eq!(map_clip_sec_to_source_ms(10.0, 10.0, 20000, 40000), 40000);
    }

    #[tokio::test]
    async fn orchestrator_returns_no_violation_without_calling_curator() {
        use crate::domains::ai::config::AiSettings;

        let provider = Arc::new(MockProvider {
            responses: Mutex::new(vec![r#"{"events":[]}"#.to_string()]),
        });
        let settings = AiSettings {
            log_enabled: false,
            ..Default::default()
        };
        let locator = VideoEventLocatorAgent::new(AgentRuntime::new(
            "video_event_locator",
            provider.clone(),
            &settings,
        ));
        let curator = EvidenceCuratorAgent::new(AgentRuntime::new(
            "evidence_curator",
            provider,
            &settings,
        ));

        let temp_clip = std::env::temp_dir().join("mock_review_clip.mp4");
        let _ = fs::write(&temp_clip, b"dummy");

        let seed = AiTargetSeed {
            video_path: "demo.mp4".into(),
            target_label: "#1 Car".into(),
            target_plate: Some("BMY-9591".into()),
            anchor_box: LprNormalizedBox { x: 0.1, y: 0.2, width: 0.2, height: 0.2 },
            anchor_timestamp_ms: 5000,
        };
        let prepared = PreparedClipInfo {
            clip_path: temp_clip,
            target_thumb_path: None,
            start_ms: 3000,
            end_ms: 9000,
            frame_count: 13,
        };
        let cancel = AtomicBool::new(false);
        let run_dir = std::env::temp_dir().join("ai_test_run");
        let res = run_evidence_pipeline(&locator, &curator, &seed, &prepared, "", &run_dir, &cancel, |_, _| {})
            .await
            .unwrap();

        assert_eq!(res.violations.len(), 1);
        assert_eq!(res.violations[0].verdict, AiVerdict::NoViolation);
    }
}
