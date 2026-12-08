use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

use tauri::AppHandle;
use tauri_specta::Event;

use crate::core::error::{AppError, AppResult};
use crate::core::events::{ExportProgressEvent, ExportProgressPayload};
use crate::core::process::{apply_no_window, resolve_binary};
use crate::core::state::AppState;
use crate::domains::export::filter_graph::{
    build_timeline_filter_graph, resolve_clip_source_time_ms,
};
use crate::domains::export::model::{
    ExportResult, FrameExportRequest, VideoExportRequest,
};
use crate::domains::export::profiles::{
    build_image_codec_args, build_marker_drawbox_filters, build_video_codec_args,
};

fn emit_progress(app: &AppHandle, phase: &str, progress: f64, detail: &str) {
    let _ = ExportProgressEvent(ExportProgressPayload {
        phase: phase.to_string(),
        progress: progress.clamp(0.0, 1.0),
        detail: detail.to_string(),
    })
    .emit(app);
}

fn ensure_parent_dir(output_path: &str) -> AppResult<()> {
    if let Some(parent) = Path::new(output_path).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|err| {
                AppError::Internal(format!("Failed to create output directory: {err}"))
            })?;
        }
    }
    Ok(())
}

fn file_size_u32(path: &str) -> u32 {
    fs::metadata(path)
        .map(|m| m.len().min(u32::MAX as u64) as u32)
        .unwrap_or(0)
}

pub async fn run_export_frame(
    app: &AppHandle,
    state: &AppState,
    req: FrameExportRequest,
) -> AppResult<ExportResult> {
    let file = {
        let store = state.read_media()?;
        let snap = store.snapshot();
        snap.files
            .into_iter()
            .find(|f| f.id == req.file_id)
            .ok_or_else(|| AppError::NotFound(format!("Media file not found: {}", req.file_id)))?
    };

    let source_ms = resolve_clip_source_time_ms(&file.clips, file.playhead_ms)?;
    let vf = if req.include_markers {
        build_marker_drawbox_filters(&file.markers, file.width, file.height)
    } else {
        None
    };

    let app_handle = app.clone();
    tokio::task::spawn_blocking(move || {
        ensure_parent_dir(&req.output_path)?;
        emit_progress(&app_handle, "frame", 0.25, "Capturing frame...");

        let seek_arg = format!("{:.3}", source_ms as f64 / 1000.0);
        let ffmpeg_bin = resolve_binary("ffmpeg");
        let mut cmd = Command::new(&ffmpeg_bin);
        apply_no_window(&mut cmd);

        cmd.args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-ss",
            &seek_arg,
            "-i",
            &file.path,
            "-frames:v",
            "1",
        ]);
        if let Some(filter) = vf {
            cmd.args(["-vf", &filter]);
        }
        cmd.args(build_image_codec_args(req.format, req.quality));
        cmd.arg(&req.output_path);

        let output = cmd.output().map_err(|err| {
            AppError::Internal(format!(
                "Failed to launch ffmpeg ({}): {err}",
                ffmpeg_bin.display()
            ))
        })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(AppError::Internal(format!(
                "Frame export failed: {}",
                stderr.lines().last().unwrap_or("ffmpeg error")
            )));
        }

        let bytes_written = file_size_u32(&req.output_path);
        emit_progress(&app_handle, "done", 1.0, "Frame exported");
        Ok(ExportResult {
            output_path: req.output_path,
            bytes_written,
        })
    })
    .await
    .map_err(|err| AppError::Internal(format!("Frame export task panicked: {err}")))?
}

pub async fn run_export_video(
    app: &AppHandle,
    state: tauri::State<'_, AppState>,
    req: VideoExportRequest,
) -> AppResult<ExportResult> {
    state.export_control.try_begin()?;

    let file = {
        let store = state.read_media();
        match store {
            Ok(guard) => {
                let snap = guard.snapshot();
                snap.files
                    .into_iter()
                    .find(|f| f.id == req.file_id)
                    .ok_or_else(|| {
                        AppError::NotFound(format!("Media file not found: {}", req.file_id))
                    })
            }
            Err(err) => Err(err),
        }
    };

    let file = match file {
        Ok(f) => f,
        Err(err) => {
            state.export_control.finish();
            return Err(err);
        }
    };

    let plan = match build_timeline_filter_graph(
        &file.clips,
        file.has_audio,
        req.resolution,
        file.height,
    ) {
        Ok(p) => p,
        Err(err) => {
            state.export_control.finish();
            return Err(err);
        }
    };

    let app_handle = app.clone();
    let control = &state.export_control;
    // Clone Arc-like access? AppState is managed by Tauri, so we clone handle via app.state::<AppState>() inside spawn_blocking
    let res = tokio::task::spawn_blocking(move || {
        use tauri::Manager;
        let state_ref = app_handle.state::<AppState>();
        let result = execute_video_ffmpeg(&app_handle, &state_ref, &file.path, &req, &plan);
        state_ref.export_control.finish();
        result
    })
    .await
    .map_err(|err| {
        control.finish();
        AppError::Internal(format!("Video export task panicked: {err}"))
    })?;

    res
}

fn execute_video_ffmpeg(
    app: &AppHandle,
    state: &AppState,
    source_path: &str,
    req: &VideoExportRequest,
    plan: &crate::domains::export::filter_graph::TimelineFilterPlan,
) -> AppResult<ExportResult> {
    ensure_parent_dir(&req.output_path)?;
    emit_progress(app, "encoding", 0.01, "Starting encoder...");

    let ffmpeg_bin = resolve_binary("ffmpeg");
    let mut cmd = Command::new(&ffmpeg_bin);
    apply_no_window(&mut cmd);

    cmd.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-y",
        "-i",
        source_path,
        "-filter_complex",
        &plan.filter_complex,
        "-map",
        &plan.video_map,
    ]);
    if let Some(ref a_map) = plan.audio_map {
        cmd.args(["-map", a_map]);
    }

    cmd.args(build_video_codec_args(
        req.format,
        req.codec,
        req.quality,
        plan.audio_map.is_some(),
    ));
    cmd.args(["-progress", "pipe:1", "-nostats", &req.output_path]);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|err| {
        AppError::Internal(format!(
            "Failed to launch ffmpeg ({}): {err}",
            ffmpeg_bin.display()
        ))
    })?;

    state.export_control.set_child_pid(Some(child.id()));

    // Always drain stderr on a background thread so Windows pipe buffers never deadlock
    // and real FFmpeg errors are preserved on failure.
    let stderr_handle = child.stderr.take().map(|stderr| {
        std::thread::spawn(move || {
            let mut lines = Vec::new();
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                let trimmed = line.trim().to_string();
                if !trimmed.is_empty() {
                    lines.push(trimmed);
                }
            }
            lines.join(" | ")
        })
    });

    let total_us = (plan.total_duration_ms as f64) * 1000.0;
    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            if state.export_control.is_cancelled() {
                let _ = child.kill();
                break;
            }
            if let Some(us_str) = line.strip_prefix("out_time_us=") {
                if let Ok(us) = us_str.trim().parse::<f64>() {
                    if total_us > 0.0 {
                        let ratio = (us / total_us).clamp(0.01, 0.99);
                        emit_progress(app, "encoding", ratio, "Encoding video...");
                    }
                }
            }
        }
    }

    let status = child
        .wait()
        .map_err(|err| AppError::Internal(format!("Failed to wait for ffmpeg: {err}")))?;

    let stderr_text = stderr_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();

    if state.export_control.is_cancelled() {
        let _ = fs::remove_file(&req.output_path);
        emit_progress(app, "cancelled", 0.0, "Export cancelled");
        return Err(AppError::InvalidOperation("Export cancelled".to_string()));
    }

    if !status.success() {
        let _ = fs::remove_file(&req.output_path);
        let detail = if stderr_text.is_empty() {
            format!("exit code {}", status.code().unwrap_or(-1))
        } else {
            stderr_text
        };
        return Err(AppError::Internal(format!("Video export failed: {detail}")));
    }

    let bytes_written = file_size_u32(&req.output_path);
    emit_progress(app, "done", 1.0, "Video exported");
    Ok(ExportResult {
        output_path: req.output_path.clone(),
        bytes_written,
    })
}
