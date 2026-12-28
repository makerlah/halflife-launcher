//! Per-game settings, stored in `config.json`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

/// Static metadata for a game entry in the launcher.
#[derive(Debug, Clone, Copy)]
pub struct GameDef {
    pub title: &'static str,
    pub key: &'static str,
    pub default_args: &'static str,
    pub umu_id: &'static str,
    pub section: Option<&'static str>,
}

/// Rename, reorder or add games here. `key` names the game in `config.json`.
/// `default_args` are the default launch options; `umu_id` is the umu game id.
pub const GAMES: &[GameDef] = &[
    GameDef {
        title: "Half-Life",
        key: "hl1",
        default_args: "-game valve",
        umu_id: "umu-70",
        section: Some("HALF-LIFE"),
    },
    GameDef {
        title: "Opposing Force",
        key: "opfor",
        default_args: "-game gearbox",
        umu_id: "umu-50",
        section: None,
    },
    GameDef {
        title: "Blue Shift",
        key: "blueshift",
        default_args: "-game bshift",
        umu_id: "umu-130",
        section: None,
    },
    GameDef {
        title: "Black Mesa",
        key: "bms",
        default_args: "",
        umu_id: "umu-362890",
        section: Some("BLACK MESA"),
    },
    GameDef {
        title: "Half-Life 2",
        key: "hl2",
        default_args: "-game hl2",
        umu_id: "umu-220",
        section: Some("HALF-LIFE 2"),
    },
    GameDef {
        title: "Half-Life 2: Episode One",
        key: "ep1",
        default_args: "-game episodic",
        umu_id: "umu-380",
        section: None,
    },
    GameDef {
        title: "Half-Life 2: Episode Two",
        key: "ep2",
        default_args: "-game ep2",
        umu_id: "umu-420",
        section: None,
    },
    GameDef {
        title: "Half-Life: Alyx",
        key: "alyx",
        default_args: "",
        umu_id: "umu-546560",
        section: Some("HALF-LIFE: ALYX"),
    },
    GameDef {
        title: "Half-Life 3",
        key: "hl3",
        default_args: "",
        umu_id: "umu-default",
        section: Some("HALF-LIFE 3"),
    },
];

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameConfig {
    #[serde(default)]
    pub windows: bool,
    #[serde(default)]
    pub program: String,
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub args: String,
    /// On `"hl1"` or `"hl2"`: its add-ons share the program.
    #[serde(default, skip_serializing_if = "is_false")]
    pub bundled: bool,
    /// On `"bms"`: show Black Mesa in the menu.
    #[serde(default, skip_serializing_if = "is_false")]
    pub installed: bool,
    /// On `"hl3"`: show Half-Life 3 in the menu.
    #[serde(default, skip_serializing_if = "is_false")]
    pub released: bool,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            windows: true,
            program: String::new(),
            prefix: String::new(),
            args: String::new(),
            bundled: false,
            installed: false,
            released: false,
        }
    }
}

pub type ConfigMap = BTreeMap<String, GameConfig>;

pub fn load_config(path: &Path) -> Result<ConfigMap, String> {
    match fs::read_to_string(path) {
        Ok(data) => serde_json::from_str(&data).map_err(|e| e.to_string()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(ConfigMap::new()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn save_config(path: &Path, cfg: &ConfigMap) -> Result<(), String> {
    let data = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(path, data).map_err(|e| e.to_string())
}

pub fn expand_home(p: &str) -> String {
    let trimmed = p.trim();
    if trimmed == "~" || trimmed.starts_with("~/") {
        if let Some(home) = dirs::home_dir() {
            return format!("{}{}", home.to_string_lossy(), &trimmed[1..]);
        }
    }
    trimmed.to_string()
}

pub fn is_batch(path: &str) -> bool {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("bat") || e.eq_ignore_ascii_case("cmd"))
        .unwrap_or(false)
}

pub fn is_windows_file(path: &str) -> bool {
    is_batch(path)
        || Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("exe"))
            .unwrap_or(false)
}

/// Names the game whose program this one shares in a bundled install,
/// or `None` if it never shares one.
pub fn bundle_of(key: &str) -> Option<&'static str> {
    match key {
        "opfor" | "blueshift" => Some("hl1"),
        "ep1" | "ep2" => Some("hl2"),
        _ => None,
    }
}

impl GameConfig {
    /// Tidies paths and rejects settings that cannot work.
    pub fn check(&mut self) -> Result<(), String> {
        self.program = expand_home(&self.program);
        self.prefix = expand_home(&self.prefix);
        self.args = self.args.trim().to_string();

        let prog_path = Path::new(&self.program);
        if !prog_path.is_absolute() {
            return Err("choose the game's program (full path)".to_string());
        }
        let meta = fs::metadata(prog_path).map_err(|_| format!("not a file: {}", self.program))?;
        if meta.is_dir() {
            return Err(format!("not a file: {}", self.program));
        }

        let win_file = is_windows_file(&self.program);
        if self.windows && !win_file {
            return Err("a Windows game needs an .exe or .bat file".to_string());
        }
        if !self.windows && win_file {
            return Err("that is a Windows file, so choose Windows".to_string());
        }
        if !self.prefix.is_empty() && !Path::new(&self.prefix).is_absolute() {
            return Err("the Wine prefix must be a full path".to_string());
        }
        Ok(())
    }
}

/// Returns the settings to launch a game with. In a bundled install it uses
/// the main game's program and prefix, with its own launch options.
/// Returns `None` if the resolved game has no program configured yet.
pub fn resolve(cfg: &ConfigMap, key: &str, default_args: &str) -> Option<GameConfig> {
    let own = cfg.get(key);
    let resolved = if let Some(main_key) = bundle_of(key) {
        if let Some(main) = cfg.get(main_key) {
            if main.bundled {
                let mut r = main.clone();
                r.args = own
                    .map(|o| o.args.clone())
                    .unwrap_or_else(|| default_args.to_string());
                Some(r)
            } else {
                own.cloned()
            }
        } else {
            own.cloned()
        }
    } else {
        own.cloned()
    }?;

    if resolved.program.trim().is_empty() {
        return None;
    }
    Some(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bundle_of() {
        assert_eq!(bundle_of("opfor"), Some("hl1"));
        assert_eq!(bundle_of("blueshift"), Some("hl1"));
        assert_eq!(bundle_of("ep1"), Some("hl2"));
        assert_eq!(bundle_of("ep2"), Some("hl2"));
        assert_eq!(bundle_of("hl1"), None);
        assert_eq!(bundle_of("bms"), None);
        assert_eq!(bundle_of("hl2"), None);
        assert_eq!(bundle_of("alyx"), None);
        assert_eq!(bundle_of("hl3"), None);
    }

    #[test]
    fn test_is_windows_file() {
        assert!(is_windows_file("/games/hl.exe"));
        assert!(is_windows_file("/games/HL.EXE"));
        assert!(is_windows_file("/games/start.bat"));
        assert!(is_windows_file("/games/start.CMD"));
        assert!(!is_windows_file("/games/hl_linux"));
        assert!(!is_windows_file("/games/hl.sh"));
    }

    #[test]
    fn test_resolve_bundled() {
        let mut cfg = ConfigMap::new();
        cfg.insert(
            "hl1".to_string(),
            GameConfig {
                windows: false,
                program: "/games/hl/hl.sh".to_string(),
                prefix: String::new(),
                args: "-game valve".to_string(),
                bundled: true,
                installed: false,
                released: false,
            },
        );
        let opfor = resolve(&cfg, "opfor", "-game gearbox").unwrap();
        assert_eq!(opfor.program, "/games/hl/hl.sh");
        assert_eq!(opfor.args, "-game gearbox");
    }

    #[test]
    fn test_go_config_compatibility() {
        let raw = r#"{
            "hl1": {"windows": false, "program": "/games/hl", "prefix": "", "args": "-game valve", "bundled": true},
            "hl3": {"windows": true, "program": "", "prefix": "", "args": "", "released": true}
        }"#;
        let cfg: ConfigMap = serde_json::from_str(raw).unwrap();
        assert!(cfg["hl1"].bundled);
        assert!(!cfg["hl1"].installed);
        assert!(cfg["hl3"].released);
    }

    #[test]
    fn test_config_roundtrip_with_black_mesa() {
        let dir = std::env::temp_dir().join("halflife_launcher_test_cfg");
        let path = dir.join("config.json");
        let mut cfg = ConfigMap::new();
        cfg.insert(
            "bms".to_string(),
            GameConfig {
                windows: false,
                program: "/games/bms/bms.sh".to_string(),
                prefix: String::new(),
                args: String::new(),
                bundled: false,
                installed: true,
                released: false,
            },
        );
        save_config(&path, &cfg).unwrap();
        let loaded = load_config(&path).unwrap();
        assert_eq!(loaded, cfg);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_check_validation() {
        let dir = std::env::temp_dir().join("halflife_launcher_test_check");
        fs::create_dir_all(&dir).unwrap();
        let exe_path = dir.join("hl.exe");
        fs::write(&exe_path, b"dummy").unwrap();

        let mut wrong_os = GameConfig {
            windows: false,
            program: exe_path.to_string_lossy().to_string(),
            ..GameConfig::default()
        };
        assert!(wrong_os.check().is_err());

        let mut right_os = GameConfig {
            windows: true,
            program: exe_path.to_string_lossy().to_string(),
            ..GameConfig::default()
        };
        assert!(right_os.check().is_ok());

        let mut rel = GameConfig {
            windows: true,
            program: "relative/hl.exe".to_string(),
            ..GameConfig::default()
        };
        assert!(rel.check().is_err());

        let _ = fs::remove_dir_all(&dir);
    }
}
