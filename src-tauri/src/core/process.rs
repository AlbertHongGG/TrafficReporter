use std::path::PathBuf;
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Apply platform flags so background child processes (like ffprobe) do not flash a console window.
pub fn apply_no_window(command: &mut Command) {
    #[cfg(target_os = "windows")]
    {
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = command;
    }
}

/// Resolve a bundled binary under `bin/` next to the executable or crate root, falling back to PATH.
pub fn resolve_binary(name: &str) -> PathBuf {
    let file_name = if cfg!(target_os = "windows") && !name.ends_with(".exe") {
        format!("{name}.exe")
    } else {
        name.to_string()
    };

    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let candidate = exe_dir.join("bin").join(&file_name);
            if candidate.exists() {
                return candidate;
            }
        }
    }

    let dev_candidate = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("bin")
        .join(&file_name);
    if dev_candidate.exists() {
        return dev_candidate;
    }

    PathBuf::from(file_name)
}
