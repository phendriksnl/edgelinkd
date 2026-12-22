use std::path::PathBuf;
use std::sync::OnceLock;

static UI_STATIC_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Overrides where the editor assets are looked up. Applications that embed EdgeLink (and unpack the
/// editor somewhere themselves) call this once at startup, before the web server starts.
/// Returns `false` if the directory was already set.
pub fn set_ui_static_dir(dir: impl Into<PathBuf>) -> bool {
    UI_STATIC_DIR.set(dir.into()).is_ok()
}

/// Directory with the editor assets: the value from [`set_ui_static_dir`], else the
/// `EDGELINK_UI_STATIC_DIR` environment variable, else `target/ui_static`, else `ui_static`
/// next to the executable.
pub fn ui_static_dir() -> PathBuf {
    if let Some(dir) = UI_STATIC_DIR.get() {
        return dir.clone();
    }
    if let Some(dir) = std::env::var_os("EDGELINK_UI_STATIC_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(dir);
    }
    let mut static_dir = std::path::PathBuf::from("target").join("ui_static");
    if !static_dir.exists()
        && let Ok(exe_path) = std::env::current_exe()
        && let Some(exe_dir) = exe_path.parent()
    {
        let release_dir = exe_dir.join("ui_static");
        if release_dir.exists() {
            static_dir = release_dir;
        }
    }
    static_dir
}
