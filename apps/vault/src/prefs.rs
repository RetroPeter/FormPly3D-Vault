//! Einstellungen und Ablageorte der App.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use vault_core::{GroupMode, Sort};

/// Ordner der App: Einstellungen, Index und Vorschau-Cache.
///
/// Windows: `%APPDATA%\FormPly3D Vault` (Einstellungen) und `%LOCALAPPDATA%\FormPly3D Vault`
/// (Index, Vorschaubilder). Mac: `~/Library/Application Support` bzw. `~/Library/Caches`. Sonst
/// `~/.config` bzw. `~/.cache`. `FORMPLY_VAULT_HOME` legt alles
/// in einen Ordner (Tests, portable Nutzung).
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// Der Bibliotheksordner.
    pub library: Option<PathBuf>,
    pub mode: GroupMode,
    /// Slicer-Programm; leer = der erste gefundene.
    pub slicer: Option<PathBuf>,
    /// FormPly3D; leer = automatisch suchen.
    pub formply: Option<PathBuf>,
    /// Kachelbreite in Punkten.
    pub tile: f32,
    pub sort: Sort,
    pub descending: bool,
    /// Die Oberfläche auf Englisch.
    pub english: bool,
    /// Bilder im Modellordner und eingebettete 3MF-Bilder als Vorschau nehmen; aus = alles
    /// selbst rendern.
    pub local_previews: bool,
    /// Breite der linken Seitenleiste in Punkten.
    pub sidebar: f32,
    /// Aufgeklappte Kategorien (Pfad mit „/“). Zu Beginn ist nur die oberste Ebene zu sehen.
    pub expanded: std::collections::BTreeSet<String>,
    /// Name dieses Geräts in den gemeinsamen Metadaten (Rechnername plus Zufall, einmal
    /// erzeugt).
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

/// Englisch, wenn das System nicht Deutsch spricht (nur beim ersten Start).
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

/// "PETER-PC-3f9a1c": the computer's name and a random part, so two PCs with the same name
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

/// Ob ein Ordner auf einem Netzlaufwerk liegt: ein `\\server\freigabe`-Pfad oder ein
/// Laufwerksbuchstabe, hinter dem eine Freigabe steckt (Windows löst den beim Auflösen des
/// Pfads zu `\\?\UNC\…` auf).
pub fn is_network(path: &std::path::Path) -> bool {
    let s = path.to_string_lossy();
    if s.starts_with(r"\\") && !s.starts_with(r"\\?\") && !s.starts_with(r"\\.\") {
        return true;
    }
    if s.starts_with(r"\\?\UNC\") {
        return true;
    }
    cfg!(windows) && std::fs::canonicalize(path).is_ok_and(|c| c.to_string_lossy().starts_with(r"\\?\UNC\"))
}

/// Kachelgrößen: klein, mittel, groß.
pub const TILE_SIZES: [f32; 3] = [150.0, 190.0, 250.0];
