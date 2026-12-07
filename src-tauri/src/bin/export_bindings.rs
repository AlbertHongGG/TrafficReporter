fn main() {
    let out_path = if std::path::Path::new("src-tauri").exists() {
        "src/bindings/tauri.ts"
    } else {
        "../src/bindings/tauri.ts"
    };

    app_lib::create_builder()
        .export(specta_typescript::Typescript::default(), out_path)
        .expect("Failed to export TypeScript bindings");
}
