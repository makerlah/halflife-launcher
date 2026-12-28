//! Where the launcher keeps its files.

use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Returns the path of the `.AppImage` file being run, or `None` otherwise.
/// `APPDIR` is checked too, in case `APPIMAGE` was inherited from another app.
pub fn app_image() -> Option<PathBuf> {
    let exe = env::current_exe().ok()?;
    let image = env::var_os("APPIMAGE")?;
    let app_dir = env::var_os("APPDIR")?;
    if image.is_empty() || app_dir.is_empty() {
        return None;
    }
    if !exe.starts_with(Path::new(&app_dir)) {
        return None;
    }
    Some(PathBuf::from(image))
}

/// Where the default Wine prefix goes: the launcher's folder, or
/// `~/.local/share/halflife-launcher` for the AppImage.
pub fn base_dir() -> PathBuf {
    if app_image().is_some() {
        if let Some(share) = env::var_os("XDG_DATA_HOME") {
            let p = PathBuf::from(share);
            if p.is_absolute() {
                return p.join("halflife-launcher");
            }
        }
        if let Some(home) = dirs::home_dir() {
            return home.join(".local").join("share").join("halflife-launcher");
        }
    }
    env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Holds `config.json` and `banner.png`: the launcher's folder, or
/// `~/.config/halflife-launcher` for the AppImage.
pub fn data_dir() -> PathBuf {
    if app_image().is_some() {
        if let Some(dir) = dirs::config_dir() {
            return dir.join("halflife-launcher");
        }
    }
    base_dir()
}

/// Holds per-game log files (`~/.cache/halflife-launcher`).
pub fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(env::temp_dir)
        .join("halflife-launcher")
}

/// Copies settings left beside the AppImage into `dir`, once.
/// Files already in `dir` are never replaced.
pub fn import_old(dir: &Path) {
    let Some(image) = app_image() else {
        return;
    };
    let Some(image_dir) = image.parent() else {
        return;
    };
    for name in ["config.json", "banner.png"] {
        let src = image_dir.join(name);
        let Ok(data) = fs::read(&src) else {
            continue;
        };
        if fs::create_dir_all(dir).is_err() {
            continue;
        }
        let dst = dir.join(name);
        if let Ok(mut f) = OpenOptions::new().write(true).create_new(true).open(&dst) {
            let _ = f.write_all(&data);
        }
    }
}
