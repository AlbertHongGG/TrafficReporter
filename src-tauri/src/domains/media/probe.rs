use std::path::Path;
use std::process::Command;

use serde::Deserialize;

use crate::core::error::{AppError, AppResult};
use crate::core::process::{apply_no_window, resolve_binary};
use crate::domains::media::model::ProbedMediaInfo;

#[derive(Debug, Deserialize)]
struct FfprobeOutput {
    streams: Option<Vec<FfprobeStream>>,
    format: Option<FfprobeFormat>,
}

#[derive(Debug, Deserialize)]
struct FfprobeStream {
    codec_type: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    r_frame_rate: Option<String>,
    avg_frame_rate: Option<String>,
    duration: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FfprobeFormat {
    duration: Option<String>,
}

fn parse_frame_rate(raw: Option<&str>) -> Option<f64> {
    let text = raw?.trim();
    if text.is_empty() || text == "0/0" {
        return None;
    }
    if let Some((num_str, den_str)) = text.split_once('/') {
        let num: f64 = num_str.parse().ok()?;
        let den: f64 = den_str.parse().ok()?;
        if den > 0.0 && num > 0.0 {
            return Some(num / den);
        }
        return None;
    }
    let val: f64 = text.parse().ok()?;
    (val > 0.0).then_some(val)
}

fn probe_sync(path_str: &str) -> AppResult<ProbedMediaInfo> {
    let path = Path::new(path_str);
    if !path.exists() {
        return Err(AppError::NotFound(format!("File does not exist: {path_str}")));
    }

    let ffprobe_bin = resolve_binary("ffprobe");
    let mut cmd = Command::new(&ffprobe_bin);
    apply_no_window(&mut cmd);
    cmd.args([
        "-v",
        "quiet",
        "-print_format",
        "json",
        "-show_format",
        "-show_streams",
        path_str,
    ]);

    let output = cmd.output().map_err(|err| {
        AppError::MediaProbe(format!(
            "Failed to launch ffprobe ({}): {err}",
            ffprobe_bin.display()
        ))
    })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(AppError::MediaProbe(format!(
            "ffprobe exited with {}: {}",
            output.status,
            stderr.trim()
        )));
    }

    let parsed: FfprobeOutput = serde_json::from_slice(&output.stdout)
        .map_err(|err| AppError::MediaProbe(format!("Invalid ffprobe JSON: {err}")))?;

    let streams = parsed.streams.unwrap_or_default();
    let video_stream = streams
        .iter()
        .find(|s| s.codec_type.as_deref() == Some("video"))
        .ok_or_else(|| AppError::MediaProbe(format!("No video stream found in {path_str}")))?;

    let has_audio = streams
        .iter()
        .any(|s| s.codec_type.as_deref() == Some("audio"));

    let duration_sec = parsed
        .format
        .as_ref()
        .and_then(|f| f.duration.as_deref())
        .or(video_stream.duration.as_deref())
        .and_then(|d| d.parse::<f64>().ok())
        .unwrap_or(0.0);

    let duration_ms = (duration_sec * 1000.0).max(0.0).round() as u32;
    let fps = parse_frame_rate(video_stream.avg_frame_rate.as_deref())
        .or_else(|| parse_frame_rate(video_stream.r_frame_rate.as_deref()))
        .unwrap_or(30.0);

    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path_str)
        .to_string();

    Ok(ProbedMediaInfo {
        name,
        path: path_str.to_string(),
        duration_ms,
        width: video_stream.width.unwrap_or(0),
        height: video_stream.height.unwrap_or(0),
        fps,
        has_audio,
    })
}

pub async fn probe_media_file(path: String) -> AppResult<ProbedMediaInfo> {
    tokio::task::spawn_blocking(move || probe_sync(&path))
        .await
        .map_err(|err| AppError::Internal(format!("Media probe task panicked: {err}")))?
}
