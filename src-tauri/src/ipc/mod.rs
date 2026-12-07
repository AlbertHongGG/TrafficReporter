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
            commands::media_set_marker,
            commands::media_update_viewport_prefs,
        ])
        .events(collect_events![
            MediaStateChangedEvent,
            PlayerCommandEvent,
        ])
}
