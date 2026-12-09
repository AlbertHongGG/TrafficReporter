use std::fs;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Manager, State};
use tauri_specta::Event;

use crate::core::error::{AppError, AppResult};
use crate::core::events::{AiProgressEvent, AiProgressPayload, AiStateChangedEvent};
use crate::core::state::AppState;
use crate::domains::ai::agents::registry::AgentRegistry;
use crate::domains::ai::config::{AiSettings, ADVANCED_CURATOR_MODEL};
use crate::domains::ai::model::{AiProviderStatus, AiSessionSnapshot};
use crate::domains::ai::providers::registry::ProviderRegistry;
use crate::domains::ai::workflow::orchestrator::{
    prepare_review_clip, run_evidence_pipeline, AiTargetSeed,
};

struct AiTaskGuard<'a>(&'a AppState);

impl Drop for AiTaskGuard<'_> {
    fn drop(&mut self) {
        self.0.finish_ai();
    }
}

fn emit_ai_state(app: &AppHandle, snapshot: AiSessionSnapshot) {
    let _ = AiStateChangedEvent(snapshot).emit(app);
}

fn emit_ai_progress(app: &AppHandle, file_id: &str, active: bool, progress: u32, message: &str) {
    let _ = AiProgressEvent(AiProgressPayload {
        file_id: file_id.to_string(),
        active,
        progress: progress.min(100),
        message: message.to_string(),
    })
    .emit(app);
}

fn load_ai_settings(app: &AppHandle) -> AiSettings {
    let config_dir = app.path().app_config_dir().ok();
    AiSettings::load(config_dir.as_ref())
}

fn resolve_target_seed(state: &AppState, file_id: &str) -> AppResult<AiTargetSeed> {
    let media = state.read_media()?;
    let file = media
        .snapshot()
        .files
        .into_iter()
        .find(|f| f.id == file_id)
        .ok_or_else(|| AppError::NotFound(format!("Video file not found: {file_id}")))?;
    drop(media);

    let lpr = state.read_lpr()?;
    let lpr_snap = lpr.snapshot_for(Some(file_id));
    let target_id = lpr_snap.selected_target_id.ok_or_else(|| {
        AppError::InvalidOperation("Please select a target vehicle first".to_string())
    })?;
    let target = lpr_snap
        .targets
        .iter()
        .find(|t| t.id == target_id)
        .ok_or_else(|| AppError::NotFound("Selected target not found".to_string()))?;

    Ok(AiTargetSeed {
        video_path: file.path,
        target_label: target.label.clone(),
        target_plate: lpr_snap.selected_plate.clone(),
        anchor_box: target.box_rect,
        anchor_timestamp_ms: target.timestamp_ms,
    })
}

#[tauri::command]
#[specta::specta]
pub fn ai_get_snapshot(
    file_id: Option<String>,
    state: State<'_, AppState>,
) -> AppResult<AiSessionSnapshot> {
    Ok(state.read_ai()?.snapshot_for(file_id.as_deref()))
}

#[tauri::command]
#[specta::specta]
pub fn ai_check_status(app: AppHandle) -> AppResult<AiProviderStatus> {
    let settings = load_ai_settings(&app);
    let (provider_name, default_model) = settings.resolve_for_agent("video_event_locator");
    let (_, curator_model) = settings.resolve_for_agent("evidence_curator");

    match ProviderRegistry::create(&provider_name, &default_model, &settings) {
        Ok(_) => Ok(AiProviderStatus {
            ready: true,
            provider_name,
            default_model,
            curator_model,
            message: format!("Ready (advanced: {ADVANCED_CURATOR_MODEL})"),
        }),
        Err(err) => Ok(AiProviderStatus {
            ready: false,
            provider_name,
            default_model,
            curator_model,
            message: err.to_string(),
        }),
    }
}

#[tauri::command]
#[specta::specta]
pub async fn ai_run_evidence(
    file_id: String,
    prompt: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<AiSessionSnapshot> {
    state.try_begin_ai(&file_id)?;
    let _guard = AiTaskGuard(state.inner());

    let seed = resolve_target_seed(state.inner(), &file_id)?;
    let settings = load_ai_settings(&app);
    let locator = AgentRegistry::create_video_event_locator(&settings)
        .map_err(|e| AppError::InvalidOperation(e.to_string()))?;
    let curator = AgentRegistry::create_evidence_curator(&settings)
        .map_err(|e| AppError::InvalidOperation(e.to_string()))?;

    emit_ai_progress(&app, &file_id, true, 5, "Locating target appearance...");

    let worker = std::sync::Arc::clone(&state.lpr_worker);
    let progress_app = app.clone();
    let progress_fid = file_id.clone();
    let prepared = tokio::task::spawn_blocking({
        let seed_ref = AiTargetSeed {
            video_path: seed.video_path.clone(),
            target_label: seed.target_label.clone(),
            target_plate: seed.target_plate.clone(),
            anchor_box: seed.anchor_box,
            anchor_timestamp_ms: seed.anchor_timestamp_ms,
        };
        move || {
            prepare_review_clip(&worker, &seed_ref, |pct, msg| {
                emit_ai_progress(&progress_app, &progress_fid, true, pct, &msg);
            })
        }
    })
    .await
    .map_err(|e| AppError::Internal(format!("AI clip prep panicked: {e}")))?;

    let prepared = match prepared {
        Ok(p) => p,
        Err(e) => {
            emit_ai_progress(&app, &file_id, false, 0, "");
            return Err(e);
        }
    };

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let run_dir: PathBuf = std::env::temp_dir()
        .join("traffic_reporter_ai_cache")
        .join(format!("{file_id}_{nonce}"));

    let pipeline_res = run_evidence_pipeline(
        &locator,
        &curator,
        &seed,
        &prepared,
        &prompt,
        &run_dir,
        state.ai_cancel_flag(),
        |pct, msg| emit_ai_progress(&app, &file_id, true, pct, &msg),
    )
    .await;

    emit_ai_progress(&app, &file_id, false, 0, "");
    let result = pipeline_res?;

    let snapshot = state.write_ai()?.apply_result(
        &file_id,
        prompt,
        Some(seed.target_label),
        seed.target_plate,
        result.presence_start_ms,
        result.presence_end_ms,
        result.violations,
    );
    emit_ai_state(&app, snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn ai_select_violation(
    file_id: String,
    violation_id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<AiSessionSnapshot> {
    let snapshot = state.write_ai()?.select_violation(&file_id, &violation_id);
    emit_ai_state(&app, snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn ai_cancel_task(state: State<'_, AppState>) -> AppResult<()> {
    state.ai_cancel_flag().store(true, Ordering::SeqCst);
    state.lpr_worker.cancel_active();
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn ai_reset_session(
    file_id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<AiSessionSnapshot> {
    state.cancel_ai_if_file(&file_id);
    let snapshot = state.write_ai()?.reset_file(&file_id);
    emit_ai_state(&app, snapshot.clone());
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn ai_save_keyframe(source_path: String, destination_path: String) -> AppResult<()> {
    fs::copy(&source_path, &destination_path)
        .map_err(|e| AppError::Internal(format!("Failed to save evidence image: {e}")))?;
    Ok(())
}
