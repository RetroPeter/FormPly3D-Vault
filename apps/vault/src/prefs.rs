//! The app's settings and storage places.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use vault_core::{GroupMode, Sort};

/// The app's folders: settings, index and preview cache.
///
/// Windows: `%APPDATA%\FormPly3D Vault` (settings) and `%LOCALAPPDATA%\FormPly3D Vault`
/// (index, preview pictures). Mac: `~/Library/Application Support` and `~/Library/Caches`.
/// Otherwise `~/.config` and `~/.cache`. `FORMPLY_VAULT_HOME` puts everything
/// into one folder (tests, portable use).
pub struct Dirs {
    pub config: PathBuf,
    pub data: PathBuf,
}

impl Dirs {
    pub fn get() -> Dirs {
        const NAME: &str = "FormPly3D Vault";
        if let Some(h) = std::env::var_os("FORMPLY_VAULT_HOME") {
            let h = PathBuf::from(h);
            return Dirs { config: h.clone(), data: h };
        }
        let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
        let home = env("HOME").or_else(|| env("USERPROFILE")).unwrap_or_else(std::env::temp_dir);
        if cfg!(target_os = "macos") {
            let lib = home.join("Library");
            return Dirs { config: lib.join("Application Support").join(NAME), data: lib.join("Caches").join(NAME) };
        }
        let config = env("APPDATA")
            .map(|p| p.join(NAME))
            .or_else(|| env("XDG_CONFIG_HOME").map(|p| p.join("formply3d-vault")))
            .unwrap_or_else(|| home.join(".config/formply3d-vault"));
        let data = env("LOCALAPPDATA")
            .map(|p| p.join(NAME))
            .or_else(|| env("XDG_CACHE_HOME").map(|p| p.join("formply3d-vault")))
            .unwrap_or_else(|| home.join(".cache/formply3d-vault"));
        Dirs { config, data }
    }

    pub fn thumbs(&self) -> PathBuf {
        self.data.join("vorschau")
    }
}

/// The look to show. egui's own type for this could only be kept in the settings with its
/// serde feature, which would bring one more crate into the program.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl From<Theme> for egui::ThemePreference {
    fn from(t: Theme) -> Self {
        match t {
            Theme::System => egui::ThemePreference::System,
            Theme::Light => egui::ThemePreference::Light,
            Theme::Dark => egui::ThemePreference::Dark,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// Der Bibliotheksordner.
    pub library: Option<PathBuf>,
    pub mode: GroupMode,
    /// The slicer program; empty = the first one found.
    pub slicer: Option<PathBuf>,
    /// FormPly3D; leer = automatisch suchen.
    pub formply: Option<PathBuf>,
    /// Kachelbreite in Punkten.
    pub tile: f32,
    pub sort: Sort,
    pub descending: bool,
    /// The interface in English.
    pub english: bool,
    /// The look: the system's, or always light or dark.
    pub theme: Theme,
    /// Use pictures in the model folder and embedded 3MF pictures as previews; off = render
    /// everything ourselves.
    pub local_previews: bool,
    /// Width of the left side bar in points.
    pub sidebar: f32,
    /// Unfolded categories (path with "/"). At first only the top level shows.
    pub expanded: std::collections::BTreeSet<String>,
    /// This device's name in the shared metadata (computer name plus a random part, made
    /// once).
    pub device: String,
}

impl Default for Prefs {
    fn default() -> Prefs {
        Prefs {
            library: None,
            mode: GroupMode::PerFolder,
            slicer: None,
            formply: None,
            tile: 190.0,
            sort: Sort::Name,
            descending: false,
            english: system_english(),
            theme: Theme::System,
            local_previews: true,
            sidebar: SIDEBAR_DEFAULT,
            expanded: Default::default(),
            device: String::new(),
        }
    }
}

impl Prefs {
    fn path() -> PathBuf {
        Dirs::get().config.join("einstellungen.json")
    }

    pub fn load() -> Prefs {
        let mut p: Prefs = std::fs::read(Self::path()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        p.sidebar = p.sidebar.clamp(SIDEBAR_MIN, SIDEBAR_MAX);
        if p.device.is_empty() {
            p.device = new_device_name();
            p.save();
        }
        p
    }

    pub fn save(&self) {
        let p = Self::path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if let Ok(b) = serde_json::to_vec_pretty(self) {
            let tmp = p.with_extension("json.tmp");
            if std::fs::write(&tmp, b).is_ok() {
                let _ = std::fs::rename(tmp, p);
            }
        }
    }
}

/// English when the system does not speak German (only at the first start).
fn system_english() -> bool {
    let lang = ["LANG", "LC_ALL", "LC_MESSAGES"].iter().find_map(|k| std::env::var(k).ok()).unwrap_or_default();
    if !lang.is_empty() {
        return !lang.to_ascii_lowercase().starts_with("de");
    }
    // Windows: the user's UI language from the registry
    if cfg!(windows)
        && let Ok(o) =
            crate::programs::no_window(std::process::Command::new("reg").args(["query", r"HKCU\Control Panel\International", "/v", "LocaleName"])).output()
    {
        let out = String::from_utf8_lossy(&o.stdout).to_ascii_lowercase();
        return !out.contains("de-");
    }
    false
}

pub const SIDEBAR_MIN: f32 = 200.0;
pub const SIDEBAR_MAX: f32 = 420.0;
pub const SIDEBAR_DEFAULT: f32 = 240.0;

/// "PETER-PC-3f9a1c": the computer's name and a random part, so two computers with the same name
/// (or a reinstalled one) never share a metadata file.
fn new_device_name() -> String {
    let host = std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_else(|_| "PC".into());
    let mut b = [0u8; 3];
    if getrandom::fill(&mut b).is_err() {
        let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
        b = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
    }
    format!("{host}-{:02x}{:02x}{:02x}", b[0], b[1], b[2])
}

/// Whether a folder lies on a network drive: a `\\server\share` path or a drive letter
/// with a share behind it (Windows resolves that to `\\?\UNC\…` when resolving the
/// path); on the Mac a share mounted under `/Volumes`.
pub fn is_network(path: &std::path::Path) -> bool {
    let s = path.to_string_lossy();
    if s.starts_with(r"\\") && !s.starts_with(r"\\?\") && !s.starts_with(r"\\.\") {
        return true;
    }
    if s.starts_with(r"\\?\UNC\") {
        return true;
    }
    // SMB, AFP, NFS and WebDAV shares are mounted without MNT_LOCAL
    #[cfg(target_os = "macos")]
    if nix::sys::statfs::statfs(path).is_ok_and(|fs| !fs.flags().contains(nix::mount::MntFlags::MNT_LOCAL)) {
        return true;
    }
    cfg!(windows) && std::fs::canonicalize(path).is_ok_and(|c| c.to_string_lossy().starts_with(r"\\?\UNC\"))
}

/// Tile sizes: small, medium, large.
pub const TILE_SIZES: [f32; 3] = [150.0, 190.0, 250.0];
