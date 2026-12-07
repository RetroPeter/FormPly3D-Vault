//! Andere Programme: Slicer finden und starten, FormPly3D öffnen, Dateien im Explorer (Mac:
//! Finder) zeigen. Die Slicer-Suche stammt aus FormPly3D; auf dem Mac sind die Programme
//! App-Pakete (`OrcaSlicer.app`) in „Programme“.

use std::path::{Path, PathBuf};
use std::process::Command;

struct Known {
    name: &'static str,
    folders: &'static [&'static str],
    exes: &'static [&'static str],
}

const KNOWN: &[Known] = &[
    Known {
        name: "Anycubic Slicer Next",
        folders: &["AnycubicSlicerNext", "Anycubic Slicer Next", "AnycubicSlicer"],
        exes: &["AnycubicSlicerNext.exe", "AnycubicSlicer.exe"],
    },
    Known { name: "UltiMaker Cura", folders: &["UltiMaker Cura", "Ultimaker Cura", "Cura"], exes: &["UltiMaker-Cura.exe", "Ultimaker-Cura.exe", "Cura.exe"] },
    Known { name: "PrusaSlicer", folders: &["Prusa3D", "PrusaSlicer"], exes: &["prusa-slicer.exe"] },
    Known { name: "OrcaSlicer", folders: &["OrcaSlicer"], exes: &["orca-slicer.exe", "OrcaSlicer.exe"] },
    Known { name: "Bambu Studio", folders: &["Bambu Studio", "BambuStudio"], exes: &["bambu-studio.exe"] },
    Known { name: "Creality Print", folders: &["Creality Print", "CrealityPrint"], exes: &["CrealityPrint.exe", "Creality Print.exe"] },
    Known { name: "ELEGOO SatelLite", folders: &["ELEGOO SatelLite", "ElegooSlicer"], exes: &["ElegooSlicer.exe", "elegoo-slicer.exe"] },
];

/// Ein gefundener Slicer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slicer {
    pub name: String,
    pub exe: PathBuf,
}

fn exe_in(dir: &Path, exes: &[&str]) -> Option<PathBuf> {
    let direct = exes.iter().map(|e| dir.join(e)).find(|p| p.is_file());
    direct.or_else(|| {
        std::fs::read_dir(dir).ok()?.flatten().filter(|e| e.path().is_dir()).find_map(|e| exes.iter().map(|x| e.path().join(x)).find(|p| p.is_file()))
    })
}

fn roots() -> Vec<PathBuf> {
    let mut r: Vec<PathBuf> = ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"].iter().filter_map(std::env::var_os).map(PathBuf::from).collect();
    if let Some(l) = std::env::var_os("LOCALAPPDATA") {
        r.push(PathBuf::from(l).join("Programs"));
    }
    if cfg!(target_os = "macos") {
        r.push(PathBuf::from("/Applications"));
        if let Some(h) = std::env::var_os("HOME") {
            r.push(PathBuf::from(h).join("Applications"));
        }
    }
    r.sort();
    r.dedup();
    r
}

/// A command without a console window flashing up (Windows).
#[cfg(windows)]
pub fn no_window(c: &mut Command) -> &mut Command {
    use std::os::windows::process::CommandExt;
    c.creation_flags(0x0800_0000)
}

#[cfg(not(windows))]
pub fn no_window(c: &mut Command) -> &mut Command {
    c
}

/// Installationsordner aus der Windows-Programmliste (für Installationen außerhalb von
/// „Programme“).
fn registered_folders() -> Vec<PathBuf> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let keys = [
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
    ];
    let mut out = Vec::new();
    for key in keys {
        let Ok(o) = no_window(Command::new("reg").args(["query", key, "/s", "/v", "InstallLocation"])).output() else {
            continue;
        };
        for line in String::from_utf8_lossy(&o.stdout).lines() {
            if let Some((_, v)) = line.split_once("REG_SZ") {
                let v = v.trim().trim_matches('"');
                if !v.is_empty() {
                    out.push(PathBuf::from(v));
                }
            }
        }
    }
    out
}

/// Alle bekannten Slicer auf diesem Rechner.
pub fn find_slicers() -> Vec<Slicer> {
    let mut found: Vec<Slicer> = Vec::new();
    let mut add = |name: &str, exe: PathBuf| {
        if !found.iter().any(|s| s.exe == exe) {
            found.push(Slicer { name: name.to_string(), exe });
        }
    };
    for root in roots() {
        let Ok(entries) = std::fs::read_dir(&root) else {
            continue;
        };
        for d in entries.flatten().map(|e| e.path()) {
            let n = d.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            // the name first: only a slicer's own folder is looked into
            let Some(k) = KNOWN.iter().find(|k| k.folders.iter().any(|f| n.starts_with(&f.to_lowercase()))) else {
                continue;
            };
            // on the Mac the app bundle itself is what gets started
            let exe = if is_app(&d) { d.is_dir().then(|| d.clone()) } else { exe_in(&d, k.exes) };
            if let Some(exe) = exe {
                add(k.name, exe);
            }
        }
    }
    for d in registered_folders() {
        for k in KNOWN {
            if let Some(exe) = exe_in(&d, k.exes) {
                add(k.name, exe);
            }
        }
    }
    found
}

/// Name für ein selbst gewähltes Programm.
pub fn name_of(exe: &Path) -> String {
    let stem = exe.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    KNOWN.iter().find(|k| k.exes.iter().any(|e| e.eq_ignore_ascii_case(&format!("{stem}.exe")))).map_or(stem, |k| k.name.to_string())
}

/// Ob `p` ein App-Paket des Mac ist (`OrcaSlicer.app`).
fn is_app(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("app"))
}

/// Der Befehl, der `exe` mit `files` startet: ein App-Paket über `open`, mit den Dateien als
/// Dokumente, oder (`own_start`) als neue Instanz mit den Dateien in der Befehlszeile.
fn start(exe: &Path, files: &[PathBuf], own_start: bool) -> std::io::Result<()> {
    if !is_app(exe) {
        return Command::new(exe).args(files).spawn().map(|_| ());
    }
    let mut c = Command::new("open");
    if own_start {
        c.arg("-n").arg("-a").arg(exe).arg("--args");
    } else {
        c.arg("-a").arg(exe);
    }
    c.args(files).spawn().map(|_| ())
}

/// Öffnet alle `files` auf einmal im Slicer (die Teile eines Modells landen zusammen auf der
/// Platte).
pub fn open_in(exe: &Path, files: &[PathBuf]) -> std::io::Result<()> {
    start(exe, files, false)
}

/// Öffnet `file` in FormPly3D, das je Start eine Datei aus seiner Befehlszeile öffnet.
pub fn open_in_formply(exe: &Path, file: &Path) -> std::io::Result<()> {
    start(exe, &[file.to_path_buf()], true)
}

/// Ob das Programm `exe` (noch) da ist: eine Datei, auf dem Mac ein App-Paket.
pub fn exists(exe: &Path) -> bool {
    exe.is_file() || (is_app(exe) && exe.is_dir())
}

/// Die Endungen, die die Programmauswahl zeigt.
pub const PROGRAM_EXTENSIONS: &[&str] = if cfg!(target_os = "macos") { &["app"] } else { &["exe"] };

/// Tastennamen, wie die Tastatur sie zeigt: auf dem Mac ⌘ und ⇧ für Strg/Ctrl und Umschalt/Shift.
pub fn keys(text: &str) -> std::borrow::Cow<'_, str> {
    if cfg!(target_os = "macos") {
        return text.replace("Strg+", "⌘").replace("Ctrl+", "⌘").replace("Umschalt+", "⇧").replace("Shift+", "⇧").into();
    }
    text.into()
}

/// „Im Explorer zeigen“, auf dem Mac „Im Finder zeigen“.
pub fn reveal_label() -> &'static str {
    if cfg!(target_os = "macos") { t!("Im Finder zeigen", "Show in Finder") } else { t!("Im Explorer zeigen", "Show in Explorer") }
}

/// FormPly3D auf diesem Rechner (Installation für den Benutzer oder für alle).
pub fn find_formply() -> Option<PathBuf> {
    let mut cands = Vec::new();
    if let Some(l) = std::env::var_os("LOCALAPPDATA") {
        cands.push(PathBuf::from(&l).join("Programs").join("FormPly 3D").join("formply3d.exe"));
        cands.push(PathBuf::from(l).join("Programs").join("FormPly 3D").join("FormPly3D.exe"));
    }
    for r in roots() {
        for dir in ["FormPly 3D", "FormPly3D"] {
            cands.push(r.join(dir).join("formply3d.exe"));
            cands.push(r.join(dir).join("FormPly3D.exe"));
        }
        cands.push(r.join("FormPly3D.app"));
    }
    cands.into_iter().find(|p| exists(p))
}

/// Mit dem Programm öffnen, das das System für die Datei vorsieht. Unter Windows über den
/// Explorer, nicht „cmd /C start“: cmd liest & ^ % in einem Dateinamen als Befehle.
#[cfg(windows)]
pub fn open_default(file: &Path) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    let p = file.to_string_lossy().replace('/', "\\");
    Command::new("explorer").raw_arg(format!("\"{p}\"")).spawn().map(|_| ())
}

#[cfg(target_os = "macos")]
pub fn open_default(file: &Path) -> std::io::Result<()> {
    Command::new("open").arg(file).spawn().map(|_| ())
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn open_default(file: &Path) -> std::io::Result<()> {
    Command::new("xdg-open").arg(file).spawn().map(|_| ())
}

/// Zeigt die Datei im Explorer bzw. Finder (markiert), sonst öffnet ihren Ordner.
pub fn reveal(path: &Path) -> std::io::Result<()> {
    if cfg!(windows) {
        explorer_select(path)
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg("-R").arg(path).spawn().map(|_| ())
    } else {
        let dir = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
        open_default(dir)
    }
}

/// Explorer with the file selected. Explorer reads its own command line and does not
/// understand the quoting Rust would put around `/select,C:\Pfad mit Leerzeichen\x.stl`
/// (it opened "Dokumente" instead), so the line is passed as written: the path in quotes
/// after the comma.
#[cfg(windows)]
fn explorer_select(path: &Path) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    let p = path.to_string_lossy().replace('/', "\\");
    Command::new("explorer").raw_arg(format!("/select,\"{p}\"")).spawn().map(|_| ())
}

#[cfg(not(windows))]
fn explorer_select(path: &Path) -> std::io::Result<()> {
    open_default(path.parent().unwrap_or(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_slicer_in_a_versioned_folder() {
        let root = std::env::temp_dir().join(format!("vault-slicer-{}", std::process::id()));
        let any = root.join("AnycubicSlicerNext");
        std::fs::create_dir_all(any.join("1.3.7")).unwrap();
        std::fs::write(any.join("1.3.7").join("AnycubicSlicerNext.exe"), b"").unwrap();
        assert_eq!(exe_in(&any, KNOWN[0].exes), Some(any.join("1.3.7").join("AnycubicSlicerNext.exe")));
        assert_eq!(name_of(&any.join("AnycubicSlicerNext.exe")), "Anycubic Slicer Next");
        std::fs::remove_dir_all(&root).ok();
    }
}
