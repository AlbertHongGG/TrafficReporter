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

fn resolve_video_path_and_roi(
    state: &AppState,
    file_id: &str,
    timestamp_ms: u32,
) -> AppResult<(String, Option<LprNormalizedBox>)> {
    let media = state.read_media()?;
    let file = media
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.id == file_id)
        .ok_or_else(|| AppError::NotFound(format!("Video file not found: {file_id}")))?;
    drop(media);

    // Priority 1: currently selected LPR target box nearest to timestamp_ms
    let lpr = state.read_lpr()?;
    let snap = lpr.snapshot_for(Some(file_id));
    if let Some(tid) = snap.selected_target_id.as_deref() {
        if let Some(target) = snap.targets.iter().find(|t| t.id == tid) {
            let best_box = target
                .track
                .iter()
                .min_by_key(|tb| tb.timestamp_ms.abs_diff(timestamp_ms))
                .map(|tb| tb.box_rect)
                .unwrap_or(target.box_rect);
            return Ok((file.path, Some(best_box)));
        }
    }
    drop(lpr);

    // Priority 2: manual ROI marker drawn by user on main player
    if let Some(marker) = file.markers.first() {
        return Ok((
            file.path,
            Some(LprNormalizedBox {
                x: marker.x,
                y: marker.y,
                width: marker.width,
                height: marker.height,
            }),
        ));
    }

    Ok((file.path, None))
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

    let (video_path, _) = resolve_video_path_and_roi(state.inner(), &file_id, timestamp_ms)?;
    emit_lpr_progress(&app, true, "detect", 10, "Scanning vehicles...");

    let worker = std::sync::Arc::clone(&state.lpr_worker);
    let progress_app = app.clone();
    let worker_res = tokio::task::spawn_blocking(move || {
        worker.execute(
            "scan_targets",
            json!({ "videoPath": video_path, "timestampMs": timestamp_ms }),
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

    let (video_path, roi_box) = resolve_video_path_and_roi(state.inner(), &file_id, timestamp_ms)?;
    emit_lpr_progress(&app, true, "decode", 10, "Analyzing frame...");

    let worker = std::sync::Arc::clone(&state.lpr_worker);
    let progress_app = app.clone();
    let worker_res = tokio::task::spawn_blocking(move || {
        worker.execute(
            "analyze_frame",
            json!({
                "videoPath": video_path,
                "timestampMs": timestamp_ms,
                "roiBox": roi_box,
                "profile": profile,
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
        parsed.best_plate,
        parsed.confidence,
        parsed.candidates,
        parsed.evidence,
        parsed.targets,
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

    let (video_path, anchor_box) = resolve_video_path_and_roi(state.inner(), &file_id, start_ms)?;
    emit_lpr_progress(&app, true, "sample", 5, "Starting range analysis...");

    let worker = std::sync::Arc::clone(&state.lpr_worker);
    let progress_app = app.clone();
    let worker_res = tokio::task::spawn_blocking(move || {
        worker.execute(
            "analyze_interval",
            json!({
                "videoPath": video_path,
                "startMs": start_ms,
                "endMs": end_ms,
                "anchorBox": anchor_box,
                "profile": profile,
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
        parsed.best_plate,
        parsed.confidence,
        parsed.candidates,
        parsed.evidence,
        parsed.targets,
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
