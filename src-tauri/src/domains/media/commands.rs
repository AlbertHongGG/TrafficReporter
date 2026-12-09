use tauri::{AppHandle, State};
use tauri_specta::Event;

use crate::core::error::AppResult;
use crate::core::events::{
    AiStateChangedEvent, LprStateChangedEvent, MediaStateChangedEvent, PlayheadSyncedEvent,
};
use crate::core::state::AppState;
use crate::domains::media::model::{MarkerRect, MediaWorkspaceSnapshot};
use crate::domains::media::probe::probe_media_file;

fn emit_snapshot(app: &AppHandle, snapshot: &MediaWorkspaceSnapshot) -> AppResult<()> {
    MediaStateChangedEvent(snapshot.clone())
        .emit(app)
        .map_err(|err| crate::core::error::AppError::Internal(format!("Emit failed: {err}")))
}

#[tauri::command]
#[specta::specta]
pub fn media_get_snapshot(state: State<'_, AppState>) -> AppResult<MediaWorkspaceSnapshot> {
    Ok(state.read_media()?.snapshot())
}

#[tauri::command]
#[specta::specta]
pub async fn media_import_files(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> AppResult<MediaWorkspaceSnapshot> {
    let mut probed = Vec::with_capacity(paths.len());
    for path in paths {
        probed.push(probe_media_file(path).await?);
    }

    let snapshot = {
        let mut store = state.write_media()?;
        store.import_files(probed)
    };
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub async fn media_relink_file(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
    path: String,
) -> AppResult<MediaWorkspaceSnapshot> {
    state.cancel_lpr_if_file(&file_id);
    state.cancel_ai_if_file(&file_id);
    let info = probe_media_file(path).await?;
    let snapshot = {
        let mut store = state.write_media()?;
        store.relink_file(&file_id, info)?
    };
    if let Ok(mut lpr) = state.write_lpr() {
        let cleared = lpr.reset_file(&file_id);
        let _ = LprStateChangedEvent(cleared).emit(&app);
    }
    if let Ok(mut ai) = state.write_ai() {
        let cleared = ai.reset_file(&file_id);
        let _ = AiStateChangedEvent(cleared).emit(&app);
    }
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_remove_file(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
) -> AppResult<MediaWorkspaceSnapshot> {
    state.cancel_lpr_if_file(&file_id);
    state.cancel_ai_if_file(&file_id);
    let snapshot = state.write_media()?.remove_file(&file_id)?;
    if let Ok(mut lpr) = state.write_lpr() {
        let cleared = lpr.remove_file(&file_id);
        let _ = LprStateChangedEvent(cleared).emit(&app);
    }
    if let Ok(mut ai) = state.write_ai() {
        let cleared = ai.remove_file(&file_id);
        let _ = AiStateChangedEvent(cleared).emit(&app);
    }
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_set_active_file(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
) -> AppResult<MediaWorkspaceSnapshot> {
    let snapshot = state.write_media()?.set_active_file(&file_id)?;
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_select_clips(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
    clip_ids: Vec<String>,
) -> AppResult<MediaWorkspaceSnapshot> {
    let snapshot = state.write_media()?.select_clips(&file_id, clip_ids)?;
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_move_clip(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
    clip_id: String,
    start_ms: u32,
) -> AppResult<MediaWorkspaceSnapshot> {
    let snapshot = state
        .write_media()?
        .move_clip(&file_id, &clip_id, start_ms)?;
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_trim_clip_start(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
    clip_id: String,
    in_point_ms: u32,
) -> AppResult<MediaWorkspaceSnapshot> {
    let snapshot = state
        .write_media()?
        .trim_clip_start(&file_id, &clip_id, in_point_ms)?;
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_trim_clip_end(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
    clip_id: String,
    out_point_ms: u32,
) -> AppResult<MediaWorkspaceSnapshot> {
    let snapshot = state
        .write_media()?
        .trim_clip_end(&file_id, &clip_id, out_point_ms)?;
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_split_clip(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
    clip_id: String,
    playhead_ms: u32,
) -> AppResult<MediaWorkspaceSnapshot> {
    let snapshot = state
        .write_media()?
        .split_clip(&file_id, &clip_id, playhead_ms)?;
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_delete_clips(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
    clip_ids: Vec<String>,
) -> AppResult<MediaWorkspaceSnapshot> {
    let snapshot = state.write_media()?.delete_clips(&file_id, clip_ids)?;
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_set_clips_muted(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
    clip_ids: Vec<String>,
    muted: bool,
) -> AppResult<MediaWorkspaceSnapshot> {
    let snapshot = state
        .write_media()?
        .set_clips_muted(&file_id, clip_ids, muted)?;
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_add_marker(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
    rect: Option<MarkerRect>,
) -> AppResult<MediaWorkspaceSnapshot> {
    let snapshot = state.write_media()?.add_marker(&file_id, rect)?;
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_update_marker(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
    marker_id: String,
    rect: MarkerRect,
) -> AppResult<MediaWorkspaceSnapshot> {
    let snapshot = state
        .write_media()?
        .update_marker(&file_id, &marker_id, rect)?;
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_remove_marker(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
    marker_id: String,
) -> AppResult<MediaWorkspaceSnapshot> {
    let snapshot = state.write_media()?.remove_marker(&file_id, &marker_id)?;
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_clear_markers(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
) -> AppResult<MediaWorkspaceSnapshot> {
    let snapshot = state.write_media()?.clear_markers(&file_id)?;
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_undo(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
) -> AppResult<MediaWorkspaceSnapshot> {
    let snapshot = state.write_media()?.undo(&file_id)?;
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_redo(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
) -> AppResult<MediaWorkspaceSnapshot> {
    let snapshot = state.write_media()?.redo(&file_id)?;
    emit_snapshot(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
#[specta::specta]
pub fn media_update_viewport_prefs(
    app: AppHandle,
    state: State<'_, AppState>,
    file_id: String,
    playhead_ms: Option<u32>,
    zoom: Option<f64>,
    preview_muted: Option<bool>,
    preview_volume: Option<f64>,
) -> AppResult<()> {
    state.write_media()?.update_viewport_prefs(
        &file_id,
        playhead_ms,
        zoom,
        preview_muted,
        preview_volume,
    )?;

    if let Some(ms) = playhead_ms {
        let _ = PlayheadSyncedEvent {
            file_id,
            playhead_ms: ms,
        }
        .emit(&app);
    }

    Ok(())
}
