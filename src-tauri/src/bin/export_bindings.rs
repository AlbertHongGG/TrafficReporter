fn main() {
    let out_path = if std::path::Path::new("src-tauri").exists() {
        "src/bindings/tauri.ts"
    } else {
        "../src/bindings/tauri.ts"
    };

    app_lib::export_bindings_if_changed(out_path);
}
