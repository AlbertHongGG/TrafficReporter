use std::fs;
use std::path::Path;

use tauri_specta::{collect_commands, collect_events, Builder};

use crate::core::events::{MediaStateChangedEvent, PlayerCommandEvent};
use crate::domains::media::commands;

pub fn create_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            commands::media_get_snapshot,
            commands::media_import_files,
            commands::media_relink_file,
            commands::media_remove_file,
            commands::media_set_active_file,
            commands::media_select_clips,
            commands::media_move_clip,
            commands::media_trim_clip_start,
            commands::media_trim_clip_end,
            commands::media_split_clip,
            commands::media_delete_clips,
            commands::media_set_clips_muted,
            commands::media_add_marker,
            commands::media_update_marker,
            commands::media_remove_marker,
            commands::media_clear_markers,
            commands::media_undo,
            commands::media_redo,
            commands::media_update_viewport_prefs,
        ])
        .events(collect_events![
            MediaStateChangedEvent,
            PlayerCommandEvent,
        ])
}

/// Export TypeScript bindings only when generated content actually differs from disk,
/// preventing redundant Vite HMR reloads on every debug startup.
pub fn export_bindings_if_changed(builder: &Builder<tauri::Wry>, out_path: impl AsRef<Path>) {
    let out_path = out_path.as_ref();
    let temp_path = std::env::temp_dir().join("traffic_reporter_bindings.ts");
    builder
        .export(specta_typescript::Typescript::default(), &temp_path)
        .expect("Failed to export TypeScript bindings");

    let generated = fs::read_to_string(&temp_path).expect("Failed to read generated bindings");
    let _ = fs::remove_file(&temp_path);

    let existing = fs::read_to_string(out_path).ok();
    if existing.as_deref() != Some(generated.as_str()) {
        if let Some(parent) = out_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        fs::write(out_path, generated).expect("Failed to write TypeScript bindings");
    }
}
