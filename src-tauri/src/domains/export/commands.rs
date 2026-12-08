use tauri::{AppHandle, State};

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::domains::export::model::{ExportResult, FrameExportRequest, VideoExportRequest};
use crate::domains::export::service::{run_export_frame, run_export_video};

#[tauri::command]
#[specta::specta]
pub async fn export_frame(
    app: AppHandle,
    state: State<'_, AppState>,
    request: FrameExportRequest,
) -> AppResult<ExportResult> {
    run_export_frame(&app, &state, request).await
}

#[tauri::command]
#[specta::specta]
pub async fn export_video(
    app: AppHandle,
    state: State<'_, AppState>,
    request: VideoExportRequest,
) -> AppResult<ExportResult> {
    run_export_video(&app, state, request).await
}

#[tauri::command]
#[specta::specta]
pub fn export_cancel(state: State<'_, AppState>) {
    state.export_control.request_cancel();
}
