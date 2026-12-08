use tauri::window::Color;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::core::error::{AppError, AppResult};
use crate::core::state::AppState;
use crate::domains::windows::model::ConsoleWindowKind;

pub async fn open_console_window(
    app: AppHandle,
    state: &AppState,
    kind: ConsoleWindowKind,
) -> AppResult<()> {
    let _guard = state.window_open_lock.lock().await;
    let label = kind.label();

    if let Some(existing) = app.get_webview_window(label) {
        let _ = existing.unminimize();
        let _ = existing.show();
        existing
            .set_focus()
            .map_err(|err| AppError::Internal(format!("Failed to focus {label} window: {err}")))?;
        return Ok(());
    }

    let (width, height) = kind.default_size();
    let (min_width, min_height) = kind.min_size();

    tokio::task::spawn_blocking(move || {
        let win = WebviewWindowBuilder::new(&app, label, WebviewUrl::App(kind.url().into()))
            .title(kind.title())
            .inner_size(width, height)
            .min_inner_size(min_width, min_height)
            .resizable(true)
            .decorations(false)
            .transparent(false)
            .shadow(true)
            .background_color(Color(0, 0, 0, 255))
            .visible(false)
            .center()
            .build()
            .map_err(|err| AppError::Internal(format!("Failed to create {label} window: {err}")))?;

        let _ = win.show();
        let _ = win.set_focus();
        Ok::<(), AppError>(())
    })
    .await
    .map_err(|err| AppError::Internal(format!("Window creation task panicked: {err}")))??;

    Ok(())
}

pub fn close_all_consoles(app: &AppHandle) {
    for kind in ConsoleWindowKind::ALL {
        if let Some(win) = app.get_webview_window(kind.label()) {
            let _ = win.close();
        }
    }
}
