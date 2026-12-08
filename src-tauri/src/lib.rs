pub mod core;
pub mod domains;
pub mod ipc;

use crate::core::state::AppState;

pub fn create_builder() -> tauri_specta::Builder<tauri::Wry> {
    ipc::create_builder()
}

pub fn export_bindings_if_changed(out_path: impl AsRef<std::path::Path>) {
    let builder = create_builder();
    ipc::export_bindings_if_changed(&builder, out_path);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = create_builder();

    #[cfg(debug_assertions)]
    ipc::export_bindings_if_changed(&builder, "../src/bindings/tauri.ts");

    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::new())
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running TrafficReporter");
}
