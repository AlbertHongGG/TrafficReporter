use tauri::{AppHandle, State};

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::domains::windows::model::ConsoleWindowKind;
use crate::domains::windows::service::open_console_window;

#[tauri::command]
#[specta::specta]
pub async fn window_open_console(
    app: AppHandle,
    state: State<'_, AppState>,
    kind: ConsoleWindowKind,
) -> AppResult<()> {
    open_console_window(app, &state, kind).await
}
