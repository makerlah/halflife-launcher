//! Starting games directly from their saved settings.

use crate::config::{is_batch, GameConfig};
use crate::paths;
use std::env;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

static SAVED_WAYLAND_DISPLAY: OnceLock<OsString> = OnceLock::new();

/// Saves `WAYLAND_DISPLAY` before the launcher unsets it for X11/XWayland,
/// so launched games still inherit the user's Wayland display.
pub fn preserve_wayland_display(val: OsString) {
    let _ = SAVED_WAYLAND_DISPLAY.set(val);
}

/// Splits launch options on spaces/tabs, keeping `"quoted parts"` and `'quoted parts'` together.
pub fn split_args(s: &str) -> Result<Vec<String>, String> {
    let mut args = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut started = false;

    for ch in s.chars() {
        match quote {
            Some(q) => {
                if ch == q {
                    quote = None;
                } else {
                    cur.push(ch);
                }
            }
            None => match ch {
                '"' | '\'' => {
                    quote = Some(ch);
                    started = true;
                }
                ' ' | '\t' => {
                    if started {
                        args.push(std::mem::take(&mut cur));
                        started = false;
                    }
                }
                _ => {
                    cur.push(ch);
                    started = true;
                }
            },
        }
    }

    if quote.is_some() {
        return Err("unclosed quote in launch options".to_string());
    }
    if started {
        args.push(cur);
    }
    Ok(args)
}

/// Reports whether Linux can execute the file directly (`\x7fELF` or `#!`).
fn runs_directly(path: &Path) -> bool {
    let Ok(mut f) = File::open(path) else {
        return true; // e.g. execute-only; let the kernel decide
    };
    let mut head = [0u8; 4];
    let n = f.read(&mut head).unwrap_or(0);
    let slice = &head[..n];
    slice == b"\x7fELF" || slice.starts_with(b"#!")
}

/// Locates `umu-run`: prefers a system-installed `umu-run` in `PATH`, then falls
/// back to the bundled copy inside the AppImage or next to the launcher binary.
/// When running from an AppImage, the bundled zipapp is copied into `base` so
/// launched games survive the launcher closing and unmounting the AppImage.
fn find_umu_run(base: &Path) -> Result<PathBuf, String> {
    if let Ok(system) = which::which("umu-run") {
        return Ok(system);
    }

    let mut candidates = Vec::new();
    if let Some(app_dir) = env::var_os("APPDIR") {
        if !app_dir.is_empty() {
            candidates.push(PathBuf::from(app_dir).join("usr/bin/umu-run"));
        }
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("umu-run"));
        }
    }

    for bundled in candidates {
        if !bundled.is_file() {
            continue;
        }
        if paths::app_image().is_some() {
            let cached = base.join("umu-run");
            let bundled_bytes = fs::read(&bundled).map_err(|e| e.to_string())?;
            let needs_copy = fs::read(&cached).map(|b| b != bundled_bytes).unwrap_or(true);
            if needs_copy {
                fs::create_dir_all(base).map_err(|e| e.to_string())?;
                let part = base.join("umu-run.part");
                fs::write(&part, &bundled_bytes).map_err(|e| e.to_string())?;
                let mut perms = fs::metadata(&part).map_err(|e| e.to_string())?.permissions();
                perms.set_mode(0o755);
                fs::set_permissions(&part, perms).map_err(|e| e.to_string())?;
                fs::rename(&part, &cached).map_err(|e| e.to_string())?;
            }
            return Ok(cached);
        }
        return Ok(bundled);
    }

    Err("umu-run not found, install umu-launcher".to_string())
}

/// Builds the process command for a game. `base` is the launcher's base folder.
pub fn build_command(
    mut cfg: GameConfig,
    base: &Path,
    game_id: &str,
) -> Result<Command, String> {
    cfg.check()?;
    let args = split_args(&cfg.args)?;
    let prog_path = Path::new(&cfg.program);

    let mut cmd = if cfg.windows {
        let umu = find_umu_run(base)?;
        let prefix = if cfg.prefix.is_empty() {
            base.join("prefix")
        } else {
            Path::new(&cfg.prefix).to_path_buf()
        };
        fs::create_dir_all(&prefix).map_err(|e| e.to_string())?;

        let mut c = Command::new(umu);
        if is_batch(&cfg.program) {
            // Batch files need the Windows command prompt. current_dir is their
            // folder, so the bare file name is enough.
            let file_name = prog_path
                .file_name()
                .ok_or_else(|| "invalid batch file path".to_string())?;
            c.arg("cmd").arg("/c").arg(file_name);
        } else {
            c.arg(&cfg.program);
        }
        c.args(&args);
        c.env("WINEPREFIX", prefix);
        c.env("GAMEID", game_id);
        c
    } else {
        let meta = fs::metadata(prog_path).map_err(|e| e.to_string())?;
        let executable = meta.permissions().mode() & 0o111 != 0;
        if executable && runs_directly(prog_path) {
            let mut c = Command::new(prog_path);
            c.args(&args);
            c
        } else if executable || cfg.program.ends_with(".sh") {
            // A script without a "#!" line: a terminal runs these, but the
            // kernel refuses to, so hand it to bash.
            let mut c = Command::new("bash");
            c.arg(prog_path);
            c.args(&args);
            c
        } else {
            return Err("not executable, run chmod +x on it".to_string());
        }
    };

    if let Some(parent) = prog_path.parent() {
        cmd.current_dir(parent);
    }
    if let Some(wd) = SAVED_WAYLAND_DISPLAY.get() {
        cmd.env("WAYLAND_DISPLAY", wd);
    }
    Ok(cmd)
}

/// Runs `cmd` in its own session (`setsid`), so the game survives the launcher
/// closing. Output goes to `log_path`.
pub fn start_game(mut cmd: Command, log_path: &Path) -> Result<Child, String> {
    if let Some(parent) = log_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let log = File::create(log_path).map_err(|e| e.to_string())?;
    let log_err = log.try_clone().map_err(|e| e.to_string())?;

    cmd.stdout(Stdio::from(log));
    cmd.stderr(Stdio::from(log_err));

    // SAFETY: `setsid()` is async-signal-safe and detaches the child into its own session.
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }

    cmd.spawn().map_err(|e| e.to_string())
}

/// Returns the last non-empty line of the log file, or an empty string.
pub fn last_line(path: &Path) -> String {
    let Ok(data) = fs::read_to_string(path) else {
        return String::new();
    };
    data.trim()
        .lines()
        .last()
        .map(str::trim)
        .unwrap_or("")
        .to_string()
}

/// Reads the Linux session ID (`sid`) of `pid` from `/proc/<pid>/stat`.
fn session_of_pid(pid: u32) -> Option<u32> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let after_comm = stat.rsplit_once(')')?.1;
    // Fields after ')': state(0) ppid(1) pgrp(2) session(3)
    after_comm.split_whitespace().nth(3)?.parse().ok()
}

/// Lists all PIDs currently in the given Linux session (`sid`).
fn pids_in_session(sid: u32) -> Vec<u32> {
    let mut pids = Vec::new();
    let Ok(entries) = fs::read_dir("/proc") else {
        return pids;
    };
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        if session_of_pid(pid) == Some(sid) {
            pids.push(pid);
        }
    }
    pids
}

/// Checks whether any X11/XWayland window belongs to the given session (`sid`).
fn session_has_window(sid: u32) -> bool {
    let Ok(out) = Command::new("wmctrl").arg("-lp").output() else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    for line in stdout.lines() {
        // wmctrl -lp format: <win_id> <desktop> <pid> <host> <title...>
        if let Some(pid) = line.split_whitespace().nth(2).and_then(|s| s.parse().ok()) {
            if pid > 0 && session_of_pid(pid) == Some(sid) {
                return true;
            }
        }
    }
    false
}

/// Waits until a window appears for the launched game's session (on X11/XWayland),
/// or falls back to a short timeout once the process is up and running.
/// Returns `true` if the game is still running and its "Launching..." status should clear.
pub fn wait_until_window_or_started(sid: u32, timeout: Duration) -> bool {
    let start = Instant::now();
    // Give the process a brief moment to spawn its window.
    thread::sleep(Duration::from_millis(400));
    while start.elapsed() < timeout {
        if pids_in_session(sid).is_empty() {
            return false; // exited before window appeared
        }
        if session_has_window(sid) {
            return true;
        }
        thread::sleep(Duration::from_millis(250));
    }
    !pids_in_session(sid).is_empty()
}

/// Terminates a launched game and all child processes in its session/process group.
pub fn kill_session(sid: u32) {
    let pgid = -(sid as libc::pid_t);
    // Send SIGTERM to the process group and any stragglers in the same session.
    unsafe {
        libc::kill(pgid, libc::SIGTERM);
    }
    for pid in pids_in_session(sid) {
        unsafe {
            libc::kill(pid as libc::pid_t, libc::SIGTERM);
        }
    }

    // Escalate to SIGKILL shortly after if anything refuses to exit.
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(1200));
        unsafe {
            libc::kill(pgid, libc::SIGKILL);
        }
        for pid in pids_in_session(sid) {
            unsafe {
                libc::kill(pid as libc::pid_t, libc::SIGKILL);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_args() {
        assert_eq!(
            split_args("-game valve -console").unwrap(),
            vec!["-game", "valve", "-console"]
        );
        assert_eq!(
            split_args(r#"-game "my mod" 'single arg'"#).unwrap(),
            vec!["-game", "my mod", "single arg"]
        );
        assert!(split_args("-game \"unclosed").is_err());
        assert!(split_args("   ").unwrap().is_empty());
    }
}
