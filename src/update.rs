//! Checking GitHub Releases and self-updating the AppImage.

use crate::paths;
use serde::Deserialize;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/makerlah/halflife-launcher/releases/latest";

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub version: String,
    pub html_url: String,
    pub appimage_url: Option<String>,
}

#[derive(Debug, Clone)]
pub enum CheckResult {
    UpToDate,
    Available(ReleaseInfo),
    Error(String),
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

/// Parses a version tag like `"v1.2.3"` or `"1.2.3"` into `(major, minor, patch)`.
/// Returns `None` for non-numeric tags such as `"dev"`.
pub fn parse_version(v: &str) -> Option<(u64, u64, u64)> {
    let clean = v.trim().trim_start_matches(['v', 'V']);
    let core = clean.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

/// Reports whether `latest` is strictly newer than `current`.
/// Returns `false` if `current` is `"dev"` or unparseable, unless `allow_from_dev` is true.
pub fn is_newer(current: &str, latest: &str, allow_from_dev: bool) -> bool {
    let Some(lat) = parse_version(latest) else {
        return false;
    };
    match parse_version(current) {
        Some(cur) => lat > cur,
        None => allow_from_dev,
    }
}

fn fetch_json(url: &str, current_version: &str) -> Result<String, String> {
    let ua = format!("halflife-launcher/{current_version}");
    if let Ok(out) = Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            "10",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            &format!("User-Agent: {ua}"),
            url,
        ])
        .output()
    {
        if out.status.success() {
            return String::from_utf8(out.stdout).map_err(|e| e.to_string());
        }
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if !err.is_empty() {
            return Err(err);
        }
    }

    if let Ok(out) = Command::new("wget")
        .args([
            "-qO-",
            "--timeout=10",
            "--header=Accept: application/vnd.github+json",
            &format!("--user-agent={ua}"),
            url,
        ])
        .output()
    {
        if out.status.success() {
            return String::from_utf8(out.stdout).map_err(|e| e.to_string());
        }
    }

    Err("could not reach GitHub (need curl or wget)".to_string())
}

fn download_file(url: &str, dest: &Path, current_version: &str) -> Result<(), String> {
    let ua = format!("halflife-launcher/{current_version}");
    let dest_str = dest.to_string_lossy().to_string();

    if let Ok(out) = Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            "300",
            "-H",
            &format!("User-Agent: {ua}"),
            "-o",
            &dest_str,
            url,
        ])
        .output()
    {
        if out.status.success() {
            return Ok(());
        }
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if !err.is_empty() {
            return Err(err);
        }
    }

    if let Ok(out) = Command::new("wget")
        .args([
            "-q",
            "--timeout=300",
            &format!("--user-agent={ua}"),
            "-O",
            &dest_str,
            url,
        ])
        .output()
    {
        if out.status.success() {
            return Ok(());
        }
    }

    Err("download failed (need curl or wget)".to_string())
}

/// Checks GitHub Releases for a newer version.
/// When `manual` is true, even a `"dev"` build will report the latest release as available.
pub fn check_for_update(current_version: &str, manual: bool) -> CheckResult {
    let body = match fetch_json(LATEST_RELEASE_API, current_version) {
        Ok(b) => b,
        Err(e) => return CheckResult::Error(e),
    };
    let rel: GithubRelease = match serde_json::from_str(&body) {
        Ok(r) => r,
        Err(e) => return CheckResult::Error(format!("bad release data: {e}")),
    };
    if !is_newer(current_version, &rel.tag_name, manual) {
        return CheckResult::UpToDate;
    }

    let appimage_url = rel
        .assets
        .iter()
        .find(|a| a.name == "halflife-launcher-x86_64.AppImage")
        .or_else(|| rel.assets.iter().find(|a| a.name.ends_with(".AppImage")))
        .map(|a| a.browser_download_url.clone());

    CheckResult::Available(ReleaseInfo {
        version: rel.tag_name,
        html_url: rel.html_url,
        appimage_url,
    })
}

/// Downloads the release AppImage and atomically replaces the currently running AppImage.
pub fn install_appimage_update(
    release: &ReleaseInfo,
    current_version: &str,
) -> Result<(), String> {
    let Some(appimage_path) = paths::app_image() else {
        return Err("self-update only works when running the AppImage".to_string());
    };
    let Some(url) = release.appimage_url.as_deref() else {
        return Err("no AppImage asset found in release".to_string());
    };

    let part_path = appimage_path.with_extension("AppImage.part");
    if let Err(err) = download_file(url, &part_path, current_version) {
        let _ = fs::remove_file(&part_path);
        return Err(err);
    }

    let meta = fs::metadata(&part_path).map_err(|e| e.to_string())?;
    if meta.len() == 0 {
        let _ = fs::remove_file(&part_path);
        return Err("downloaded file was empty".to_string());
    }

    let mut perms = meta.permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&part_path, perms).map_err(|e| e.to_string())?;

    fs::rename(&part_path, &appimage_path).map_err(|e| {
        let _ = fs::remove_file(&part_path);
        format!("could not replace AppImage: {e}")
    })?;

    Ok(())
}

/// Launches the updated AppImage as a new process.
pub fn relaunch_appimage() -> Result<(), String> {
    let Some(appimage_path) = paths::app_image() else {
        return Err("not running from an AppImage".to_string());
    };
    Command::new(&appimage_path)
        .spawn()
        .map_err(|e| format!("could not relaunch: {e}"))?;
    Ok(())
}

/// Opens a URL in the user's default browser.
pub fn open_url(url: &str) {
    let _ = Command::new("xdg-open").arg(url).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_version() {
        assert_eq!(parse_version("v1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_version("1.0"), Some((1, 0, 0)));
        assert_eq!(parse_version("v2.0.1-beta"), Some((2, 0, 1)));
        assert_eq!(parse_version("dev"), None);
    }

    #[test]
    fn test_is_newer() {
        assert!(is_newer("v1.0.0", "v1.1.0", false));
        assert!(is_newer("v1.1.0", "v2.0.0", false));
        assert!(!is_newer("v1.1.0", "v1.1.0", false));
        assert!(!is_newer("v1.2.0", "v1.1.0", false));
        assert!(!is_newer("dev", "v1.1.0", false));
        assert!(is_newer("dev", "v1.1.0", true));
    }
}
