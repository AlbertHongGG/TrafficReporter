use std::path::Path;

fn main() {
    let target = if Path::new("src-tauri").is_dir() {
        "src/bindings/tauri.ts"
    } else {
        "../src/bindings/tauri.ts"
    };
    app_lib::export_bindings_if_changed(target);
}
