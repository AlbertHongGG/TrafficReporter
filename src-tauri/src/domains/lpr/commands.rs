use serde_json::json;
use tauri::{AppHandle, State};
use tauri_specta::Event;

use crate::core::error::{AppError, AppResult};
use crate::core::events::{
    LprProgressEvent, LprProgressPayload, LprStateChangedEvent, PlayerCommandEvent,
};
use crate::core::state::AppState;
use crate::domains::lpr::model::{
    LprEngineStatus, LprNormalizedBox, LprProfile, LprSessionSnapshot,
};
use crate::domains::lpr::protocol::{WorkerAnalysisResponse, WorkerScanResponse};

struct LprTaskGuard<'a>(&'a AppState);

impl Drop for LprTaskGuard<'_> {
    fn drop(&mut self) {
        self.0.finish_lpr();
    }
}

struct AnchorContext {
    video_path: String,
    target_id: Option<String>,
    box_rect: Option<LprNormalizedBox>,
    anchor_timestamp_ms: Option<u32>,
    vehicle_category: String,
}

fn emit_lpr_state(app: &AppHandle, snapshot: LprSessionSnapshot) {
    let _ = LprStateChangedEvent(snapshot).emit(app);
}

fn emit_lpr_progress(app: &AppHandle, active: bool, stage: &str, progress: u32, message: &str) {
    let _ = LprProgressEvent(LprProgressPayload {
        active,
        stage: stage.to_string(),
        progress: progress.min(100),
        message: message.to_string(),
    })
    .emit(app);
}

fn infer_vehicle_category(label: &str) -> &'static str {
    let lower = label.to_lowercase();
    if lower.contains("motorcycle") || lower.contains("scooter") {
        "motorcycle"
    } else if lower.contains("bus") || lower.contains("truck") {
        "commercial"
    } else if lower.contains("car") {
        "car"
    } else {
        "unknown"
    }
}

fn resolve_anchor_context(
    state: &AppState,
    file_id: &str,
    timestamp_ms: u32,
) -> AppResult<AnchorContext> {
    let media = state.read_media()?;
    let file = media
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.id == file_id)
        .ok_or_else(|| AppError::NotFound(format!("Video file not found: {file_id}")))?;
    drop(media);

    // Priority 1: selected LPR target (carries anchor timestamp, box, and vehicle category)
    let lpr = state.read_lpr()?;
    let snap = lpr.snapshot_for(Some(file_id));
    if let Some(tid) = snap.selected_target_id {
        if let Some(target) = snap.targets.iter().find(|t| t.id == tid) {
            let best_point = target
                .track
                .iter()
                .min_by_key(|tb| tb.timestamp_ms.abs_diff(timestamp_ms));
            let (box_rect, anchor_ts) = match best_point {
                Some(pt) => (pt.box_rect, pt.timestamp_ms),
                None => (target.box_rect, target.timestamp_ms),
            };
            return Ok(AnchorContext {
                video_path: file.path,
                target_id: Some(tid),
                box_rect: Some(box_rect),
                anchor_timestamp_ms: Some(anchor_ts),
                vehicle_category: infer_vehicle_category(&target.label).to_string(),
            });
        }
    }
    drop(lpr);

    // Priority 2: manual ROI marker drawn by user on main player
    if let Some(marker) = file.markers.first() {
        return Ok(AnchorContext {
            video_path: file.path,
            target_id: None,
            box_rect: Some(LprNormalizedBox {
                x: marker.x,
                y: marker.y,
                width: marker.width,
                height: marker.height,
            }),
            anchor_timestamp_ms: Some(timestamp_ms),
            vehicle_category: "unknown".to_string(),
        });
    }

    Ok(AnchorContext {
        video_path: file.path,
        target_id: None,
        box_rect: None,
        anchor_timestamp_ms: None,
        vehicle_category: "unknown".to_string(),
    })
}

#[tauri::command]
#[specta::specta]
pub fn lpr_get_snapshot(
    file_id: Option<String>,
    state: State<'_, AppState>,
) -> AppResult<LprSessionSnapshot> {
    let store = state.read_lpr()?;
    Ok(store.snapshot_for(file_id.as_deref()))
}

#[tauri::command]
#[specta::specta]
pub async fn lpr_check_engine(state: State<'_, AppState>) -> AppResult<LprEngineStatus> {
    let worker = std::sync::Arc::clone(&state.lpr_worker);
    let val = tokio::task::spawn_blocking(move || worker.execute("status", json!({}), |_, _, _| {}))
        .await
        .map_err(|e| AppError::Internal(format!("LPR status task panicked: {e}")))??;
    serde_json::from_value(val)
        .map_err(|e| AppError::Internal(format!("Invalid engine status payload: {e}")))
}

#[tauri::command]
#[specta::specta]
pub async fn lpr_scan_targets(
    file_id: String,
    timestamp_ms: u32,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<LprSessionSnapshot> {
    state.try_begin_lpr()?;
    let _guard = LprTaskGuard(state.inner());

    let ctx = resolve_anchor_context(state.inner(), &file_id, timestamp_ms)?;
    emit_lpr_progress(&app, true, "detect", 10, "Scanning vehicles...");

    let worker = std::sync::Arc::clone(&state.lpr_worker);
    let progress_app = app.clone();
    let worker_res = tokio::task::spawn_blocking(move || {
        worker.execute(
            "scan_targets",
            json!({ "videoPath": ctx.video_path, "timestampMs": timestamp_ms }),
            |stage, pct, msg| emit_lpr_progress(&progress_app, true, &stage, pct, &msg),
        )
    })
    .await
    .map_err(|e| AppError::Internal(format!("LPR scan task panicked: {e}")))?;

    emit_lpr_progress(&app, false, "idle", 0, "");
    let value = worker_res?;
    let parsed: WorkerScanResponse = serde_json::from_value(value)
        .map_err(|e| AppError::Internal(format!("Invalid scan_targets payload: {e}")))?;

    let snapshot = state.write_lpr()?.set_targets(&file_id, parsed.targets);
    emit_lpr_state(&app, snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn lpr_select_target(
    file_id: String,
    target_id: Option<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<LprSessionSnapshot> {
    let snapshot = state.write_lpr()?.select_target(&file_id, target_id);
    emit_lpr_state(&app, snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub async fn lpr_analyze_frame(
    file_id: String,
    timestamp_ms: u32,
    profile: LprProfile,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<LprSessionSnapshot> {
    state.try_begin_lpr()?;
    let _guard = LprTaskGuard(state.inner());

    let ctx = resolve_anchor_context(state.inner(), &file_id, timestamp_ms)?;
    emit_lpr_progress(&app, true, "decode", 10, "Analyzing frame...");

    let analyzed_target_id = ctx.target_id.clone();
    let worker = std::sync::Arc::clone(&state.lpr_worker);
    let progress_app = app.clone();
    let worker_res = tokio::task::spawn_blocking(move || {
        worker.execute(
            "analyze_frame",
            json!({
                "videoPath": ctx.video_path,
                "timestampMs": timestamp_ms,
                "roiBox": ctx.box_rect,
                "profile": profile,
                "vehicleCategory": ctx.vehicle_category,
            }),
            |stage, pct, msg| emit_lpr_progress(&progress_app, true, &stage, pct, &msg),
        )
    })
    .await
    .map_err(|e| AppError::Internal(format!("LPR frame task panicked: {e}")))?;

    emit_lpr_progress(&app, false, "idle", 0, "");
    let value = worker_res?;
    let parsed: WorkerAnalysisResponse = serde_json::from_value(value)
        .map_err(|e| AppError::Internal(format!("Invalid analyze_frame payload: {e}")))?;

    let snapshot = state.write_lpr()?.apply_analysis(
        &file_id,
        analyzed_target_id.as_deref(),
        parsed.best_plate,
        parsed.confidence,
        parsed.candidates,
        parsed.evidence,
        parsed.updated_track,
    );
    emit_lpr_state(&app, snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub async fn lpr_analyze_interval(
    file_id: String,
    start_ms: u32,
    end_ms: u32,
    profile: LprProfile,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<LprSessionSnapshot> {
    if end_ms <= start_ms {
        return Err(AppError::InvalidOperation(
            "Range end must be greater than range start".to_string(),
        ));
    }

    state.try_begin_lpr()?;
    let _guard = LprTaskGuard(state.inner());

    let ctx = resolve_anchor_context(state.inner(), &file_id, start_ms)?;
    emit_lpr_progress(&app, true, "sample", 5, "Starting range analysis...");

    let analyzed_target_id = ctx.target_id.clone();
    let worker = std::sync::Arc::clone(&state.lpr_worker);
    let progress_app = app.clone();
    let worker_res = tokio::task::spawn_blocking(move || {
        worker.execute(
            "analyze_interval",
            json!({
                "videoPath": ctx.video_path,
                "startMs": start_ms,
                "endMs": end_ms,
                "anchorBox": ctx.box_rect,
                "anchorTimestampMs": ctx.anchor_timestamp_ms,
                "profile": profile,
                "vehicleCategory": ctx.vehicle_category,
            }),
            |stage, pct, msg| emit_lpr_progress(&progress_app, true, &stage, pct, &msg),
        )
    })
    .await
    .map_err(|e| AppError::Internal(format!("LPR range task panicked: {e}")))?;

    emit_lpr_progress(&app, false, "idle", 0, "");
    let value = worker_res?;
    let parsed: WorkerAnalysisResponse = serde_json::from_value(value)
        .map_err(|e| AppError::Internal(format!("Invalid analyze_interval payload: {e}")))?;

    let snapshot = state.write_lpr()?.apply_analysis(
        &file_id,
        analyzed_target_id.as_deref(),
        parsed.best_plate,
        parsed.confidence,
        parsed.candidates,
        parsed.evidence,
        parsed.updated_track,
    );
    emit_lpr_state(&app, snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn lpr_select_candidate(
    file_id: String,
    plate: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<LprSessionSnapshot> {
    let snapshot = state.write_lpr()?.select_candidate(&file_id, &plate);
    emit_lpr_state(&app, snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn lpr_cancel_task(state: State<'_, AppState>) -> AppResult<()> {
    state.lpr_worker.cancel_active();
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn lpr_reset_session(
    file_id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<LprSessionSnapshot> {
    let snapshot = state.write_lpr()?.reset_file(&file_id);
    emit_lpr_state(&app, snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn lpr_seek_main_player(file_id: String, time_ms: u32, app: AppHandle) -> AppResult<()> {
    let _ = PlayerCommandEvent::SeekTo { file_id, time_ms }.emit(&app);
    Ok(())
}
