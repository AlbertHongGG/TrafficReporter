use std::fs;
use std::path::Path;

use tauri_specta::{collect_commands, collect_events, Builder};

use crate::core::events::{
    AiProgressEvent, AiStateChangedEvent, ExportProgressEvent, LprProgressEvent,
    LprStateChangedEvent, MediaStateChangedEvent, PlayerCommandEvent, PlayheadSyncedEvent,
};
use crate::domains::ai::commands as ai_commands;
use crate::domains::export::commands as export_commands;
use crate::domains::lpr::commands as lpr_commands;
use crate::domains::media::commands as media_commands;
use crate::domains::windows::commands as window_commands;

pub fn create_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            media_commands::media_get_snapshot,
            media_commands::media_import_files,
            media_commands::media_relink_file,
            media_commands::media_remove_file,
            media_commands::media_set_active_file,
            media_commands::media_select_clips,
            media_commands::media_move_clip,
            media_commands::media_trim_clip_start,
            media_commands::media_trim_clip_end,
            media_commands::media_split_clip,
            media_commands::media_delete_clips,
            media_commands::media_set_clips_muted,
            media_commands::media_add_marker,
            media_commands::media_update_marker,
            media_commands::media_remove_marker,
            media_commands::media_clear_markers,
            media_commands::media_undo,
            media_commands::media_redo,
            media_commands::media_update_viewport_prefs,
            window_commands::window_open_console,
            export_commands::export_frame,
            export_commands::export_video,
            export_commands::export_cancel,
            lpr_commands::lpr_get_snapshot,
            lpr_commands::lpr_check_engine,
            lpr_commands::lpr_scan_targets,
            lpr_commands::lpr_select_target,
            lpr_commands::lpr_analyze_frame,
            lpr_commands::lpr_analyze_interval,
            lpr_commands::lpr_select_candidate,
            lpr_commands::lpr_cancel_task,
            lpr_commands::lpr_reset_session,
            lpr_commands::lpr_seek_main_player,
            ai_commands::ai_get_snapshot,
            ai_commands::ai_check_status,
            ai_commands::ai_run_evidence,
            ai_commands::ai_select_violation,
            ai_commands::ai_cancel_task,
            ai_commands::ai_reset_session,
            ai_commands::ai_save_keyframe,
        ])
        .events(collect_events![
            MediaStateChangedEvent,
            PlayheadSyncedEvent,
            PlayerCommandEvent,
            ExportProgressEvent,
            LprStateChangedEvent,
            LprProgressEvent,
            AiStateChangedEvent,
            AiProgressEvent,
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
