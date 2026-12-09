use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::core::error::{AppError, AppResult};
use crate::core::process::{apply_no_window, resolve_binary};
use crate::domains::ai::agents::evidence_curator::CandidateFrameInput;

pub fn sample_candidate_timestamps(start_ms: u32, end_ms: u32, count: usize) -> Vec<u32> {
    let padded_start = start_ms.saturating_sub(1500);
    let padded_end = end_ms.saturating_add(1500);
    let span = padded_end.saturating_sub(padded_start).max(200);
    let n = count.clamp(2, 12);
    let step = span as f64 / (n - 1) as f64;

    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let ts = padded_start + (i as f64 * step).round() as u32;
        if out.last().copied() != Some(ts) {
            out.push(ts);
        }
    }
    out
}

pub fn extract_original_frames(
    video_path: &str,
    run_dir: &Path,
    event_index: usize,
    start_ms: u32,
    end_ms: u32,
    count: usize,
    cancel_flag: &AtomicBool,
) -> AppResult<Vec<CandidateFrameInput>> {
    fs::create_dir_all(run_dir)
        .map_err(|e| AppError::Internal(format!("Failed to create AI frame dir: {e}")))?;

    let ffmpeg = resolve_binary("ffmpeg");
    let timestamps = sample_candidate_timestamps(start_ms, end_ms, count);
    let mut frames = Vec::with_capacity(timestamps.len());

    for (idx, ts_ms) in timestamps.into_iter().enumerate() {
        if cancel_flag.load(Ordering::SeqCst) {
            return Err(AppError::InvalidOperation("Cancelled by user".to_string()));
        }

        let out_path: PathBuf = run_dir.join(format!("ev{event_index}_cand_{idx}_{ts_ms}.jpg"));
        let seek_sec = format!("{:.3}", ts_ms as f64 / 1000.0);

        let mut cmd = Command::new(&ffmpeg);
        apply_no_window(&mut cmd);
        cmd.args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-ss",
            &seek_sec,
            "-i",
            video_path,
            "-frames:v",
            "1",
            "-q:v",
            "2",
            "-y",
        ])
        .arg(&out_path);

        let output = cmd
            .output()
            .map_err(|e| AppError::Internal(format!("Failed to run FFmpeg frame extractor: {e}")))?;

        if output.status.success() && out_path.exists() {
            frames.push(CandidateFrameInput {
                timestamp_ms: ts_ms,
                image_path: out_path,
            });
        }
    }

    if frames.is_empty() {
        return Err(AppError::Internal(
            "Unable to extract original evidence frames for the violation window".to_string(),
        ));
    }

    Ok(frames)
}
