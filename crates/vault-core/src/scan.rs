//! Den Bibliotheksordner einlesen und zu Modellen gruppieren.
//!
//! **Pro Ordner:** Ein Ordner, der selbst 3D- oder Druckdateien enthält und keine Unterordner
//! mit weiteren Modellen hat, ist *ein* Modell, mit allen Dateien darin (Teile, Fotos,
//! Anleitungen). Die Ordner darüber sind Kategorien. Unterordner wie `files` oder `images`
//! zählen zum Modell darüber. Lose Dateien in einem Ordner, der auch Modell-Unterordner hat,
//! und lose Dateien direkt im Bibliotheksordner werden jeweils ein eigenes Modell.
//!
//! **Pro Datei:** Jede 3D- oder Druckdatei ist ein Modell, Ordner sind nur Kategorien. Ein Bild
//! mit demselben Namen (`kopf.stl` + `kopf.png`) wird ihr Titelbild.
//!
//! Ein ZIP, das 3D-Dateien enthält, gilt wie eine Modelldatei.
//!
//! Ordner, die der Nutzer „in Einzelmodelle aufgeteilt“ hat, sind im Modus „Pro Ordner“ eine
//! Kategorie: Jede Datei darin wird ein eigenes Modell.

use crate::kinds::{Kind, is_ignored, is_part_folder};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::time::UNIX_EPOCH;

/// Wie weit ein Einlesen ist, für die Anzeige. Wird aus dem Hintergrund-Thread gezählt.
#[derive(Debug, Default)]
pub struct Progress {
    /// 0 = Ordner durchsuchen, 1 = neue und geänderte Dateien lesen, 2 = Index schreiben.
    pub phase: AtomicU8,
    /// Gelesene Ordner.
    pub dirs: AtomicUsize,
    /// Gefundene Dateien.
    pub files: AtomicUsize,
    /// Zu lesende (neue oder geänderte) Dateien und davon schon gelesene.
    pub to_read: AtomicUsize,
    pub read: AtomicUsize,
}

impl Progress {
    pub fn reset(&self) {
        for a in [&self.dirs, &self.files, &self.to_read, &self.read] {
            a.store(0, Ordering::Relaxed);
        }
        self.phase.store(0, Ordering::Relaxed);
    }
}

/// Ergebnis des Durchsuchens: die Modelle und die Ordner, die nicht lesbar waren (relative
/// Pfade). Was in einem unlesbaren Ordner lag, darf nicht als gelöscht gelten.
#[derive(Debug, Default)]
pub struct ScanResult {
    pub models: Vec<ScannedModel>,
    pub unreadable: Vec<String>,
    /// What the ZIPs held, for the next scan.
    pub zips: ZipCache,
}

/// Whether a ZIP holds models, by relative path, with its size and time then: unchanged, a ZIP
/// is not opened again (on a NAS each one is a trip over the network).
pub type ZipCache = HashMap<String, (u64, i64, bool)>;

/// Wie Dateien zu Modellen werden.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupMode {
    /// Ein Ordner = ein Modell (Standard; eine Figur besteht meist aus mehreren STLs).
    #[default]
    PerFolder,
    /// Jede Datei ist ein eigenes Modell, Ordner werden ignoriert.
    PerFile,
}

/// Eine Datei, wie sie auf der Platte liegt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScannedFile {
    /// Pfad relativ zum Bibliotheksordner, mit `/` getrennt.
    pub rel: String,
    pub kind: Kind,
    pub size: u64,
    /// Änderungszeit in Sekunden seit 1970.
    pub mtime: i64,
}

impl ScannedFile {
    pub fn file_name(&self) -> &str {
        self.rel.rsplit('/').next().unwrap_or(&self.rel)
    }
}

/// Ein gefundenes Modell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScannedModel {
    /// Bleibt gleich, solange Ordner bzw. Datei gleich heißen: `d:<ordner>` oder `f:<datei>`.
    pub key: String,
    pub name: String,
    /// Kategorien von oben nach unten, z. B. `["Figuren", "Tiere"]`.
    pub category: Vec<String>,
    /// Alle Dateien des Modells, druckbare zuerst, dann nach Pfad.
    pub files: Vec<ScannedFile>,
    /// Vorgeschlagenes Titelbild (relativer Pfad eines Bildes), falls eines dabei ist.
    pub cover: Option<String>,
}

impl ScannedModel {
    /// Die druckbaren Dateien (Modelle und Druckdateien).
    pub fn parts(&self) -> impl Iterator<Item = &ScannedFile> {
        self.files.iter().filter(|f| f.kind.is_printable() || f.kind == Kind::Archive)
    }
}

struct Dir {
    name: String,
    comps: Vec<String>,
    files: Vec<ScannedFile>,
    children: Vec<usize>,
}

/// Liest `root` ein und liefert die Modelle, sortiert nach Kategorie und Name.
pub fn scan(root: &Path, mode: GroupMode) -> io::Result<Vec<ScannedModel>> {
    scan_with(root, mode, &HashSet::new())
}

/// Wie [`scan`]; die Ordner in `split` (relative Pfade) werden in Einzelmodelle aufgeteilt.
pub fn scan_with(root: &Path, mode: GroupMode, split: &HashSet<String>) -> io::Result<Vec<ScannedModel>> {
    Ok(scan_full(root, mode, split, &ZipCache::new(), &Progress::default())?.models)
}

/// Wie [`scan_with`], mit Fortschritt und der Liste der Ordner, die nicht lesbar waren; was
/// `known` über unveränderte ZIPs weiß, wird nicht neu gelesen.
pub fn scan_full(root: &Path, mode: GroupMode, split: &HashSet<String>, known: &ZipCache, progress: &Progress) -> io::Result<ScanResult> {
    let mut dirs = vec![Dir { name: String::new(), comps: vec![], files: vec![], children: vec![] }];
    let mut unreadable = Vec::new();
    read_dir_tree(root, 0, &mut dirs, &mut unreadable, progress)?;
    let stamps: HashMap<&str, (u64, i64)> = dirs.iter().flat_map(|d| &d.files).filter(|f| f.kind == Kind::Archive).map(|f| (f.rel.as_str(), (f.size, f.mtime))).collect();
    let mut zip_cache: HashMap<String, bool> =
        known.iter().filter(|(rel, (size, mtime, _))| stamps.get(rel.as_str()) == Some(&(*size, *mtime))).map(|(rel, &(_, _, has))| (rel.clone(), has)).collect();
    let mut out = Vec::new();
    match mode {
        GroupMode::PerFolder => visit_folder(root, &dirs, 0, split, &mut zip_cache, &mut out),
        GroupMode::PerFile => {
            for d in &dirs {
                per_file(root, d, &mut zip_cache, &mut out);
            }
        }
    }
    for m in &mut out {
        m.files.sort_by(|a, b| (!a.kind.is_printable(), &a.rel).cmp(&(!b.kind.is_printable(), &b.rel)));
    }
    out.sort_by(|a, b| (&a.category, a.name.to_lowercase()).cmp(&(&b.category, b.name.to_lowercase())));
    let zips = zip_cache.into_iter().filter_map(|(rel, has)| stamps.get(rel.as_str()).map(|&(size, mtime)| (rel, (size, mtime, has)))).collect();
    Ok(ScanResult { models: out, unreadable, zips })
}

fn read_dir_tree(dir: &Path, idx: usize, dirs: &mut Vec<Dir>, unreadable: &mut Vec<String>, progress: &Progress) -> io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.filter_map(Result::ok).collect();
    progress.dirs.fetch_add(1, Ordering::Relaxed);
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        if is_ignored(&name) {
            continue;
        }
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_dir() {
            let mut comps = dirs[idx].comps.clone();
            comps.push(name.clone());
            let child = dirs.len();
            dirs.push(Dir { name, comps, files: vec![], children: vec![] });
            dirs[idx].children.push(child);
            // a folder we may not read (permissions, network) is skipped, not fatal; what the
            // index knows from it stays
            if read_dir_tree(&e.path(), child, dirs, unreadable, progress).is_err() {
                unreadable.push(dirs[child].comps.join("/"));
            }
        } else if ft.is_file() {
            let Ok(md) = e.metadata() else { continue };
            let mtime = md.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64);
            let mut rel = dirs[idx].comps.join("/");
            if !rel.is_empty() {
                rel.push('/');
            }
            rel.push_str(&name);
            dirs[idx].files.push(ScannedFile { kind: Kind::of(&name), rel, size: md.len(), mtime });
            progress.files.fetch_add(1, Ordering::Relaxed);
        }
    }
    Ok(())
}

/// Druckbar im Sinne der Bibliothek: Modell, Druckdatei oder ZIP mit Modellen darin.
fn printable(root: &Path, f: &ScannedFile, zips: &mut HashMap<String, bool>) -> bool {
    match f.kind {
        k if k.is_printable() => true,
        Kind::Archive if f.rel.to_ascii_lowercase().ends_with(".zip") => *zips.entry(f.rel.clone()).or_insert_with(|| zip_has_models(&root.join(&f.rel))),
        _ => false,
    }
}

/// Ob ein ZIP 3D- oder Druckdateien enthält (nur das Verzeichnis wird gelesen).
pub fn zip_has_models(path: &Path) -> bool {
    let Ok(file) = fs::File::open(path) else {
        return false;
    };
    let Ok(zip) = zip::ZipArchive::new(io::BufReader::new(file)) else {
        return false;
    };
    zip.file_names().filter_map(Result::ok).any(|n| Kind::of(&n).is_printable())
}

/// Dateien eines Ordners samt seiner Teile-Unterordner (`files`, `images` …), rekursiv.
fn merged_files<'a>(dirs: &'a [Dir], idx: usize, out: &mut Vec<&'a ScannedFile>) {
    out.extend(dirs[idx].files.iter());
    for &c in &dirs[idx].children {
        if is_part_folder(&dirs[c].name) {
            all_files(dirs, c, out);
        }
    }
}

fn all_files<'a>(dirs: &'a [Dir], idx: usize, out: &mut Vec<&'a ScannedFile>) {
    out.extend(dirs[idx].files.iter());
    for &c in &dirs[idx].children {
        all_files(dirs, c, out);
    }
}

fn subtree_has_printable(root: &Path, dirs: &[Dir], idx: usize, zips: &mut HashMap<String, bool>) -> bool {
    dirs[idx].files.iter().any(|f| printable(root, f, zips)) || dirs[idx].children.iter().any(|&c| subtree_has_printable(root, dirs, c, zips))
}

fn visit_folder(root: &Path, dirs: &[Dir], idx: usize, split: &HashSet<String>, zips: &mut HashMap<String, bool>, out: &mut Vec<ScannedModel>) {
    let d = &dirs[idx];
    let mut merged = Vec::new();
    merged_files(dirs, idx, &mut merged);
    let real_children: Vec<usize> = d.children.iter().copied().filter(|&c| !is_part_folder(&dirs[c].name)).collect();
    let child_models = real_children.iter().any(|&c| subtree_has_printable(root, dirs, c, zips));
    let has_parts = merged.iter().any(|f| printable(root, f, zips));

    let is_split = split.contains(&d.comps.join("/"));
    if idx != 0 && has_parts && !child_models && !is_split {
        let files: Vec<ScannedFile> = merged.into_iter().cloned().collect();
        let cover = pick_cover(&files);
        out.push(ScannedModel { key: format!("d:{}", d.comps.join("/")), name: d.name.clone(), category: d.comps[..d.comps.len() - 1].to_vec(), files, cover });
        return;
    }
    // a category: loose printable files each become a model of their own
    for f in merged {
        if printable(root, f, zips) {
            out.push(single(f, d.comps.clone(), None));
        }
    }
    for &c in &real_children {
        visit_folder(root, dirs, c, split, zips, out);
    }
    // printable files only inside part folders of a category folder are covered by `merged`
}

fn per_file(root: &Path, d: &Dir, zips: &mut HashMap<String, bool>, out: &mut Vec<ScannedModel>) {
    let category: Vec<String> = d.comps.iter().filter(|c| !is_part_folder(c)).cloned().collect();
    for f in &d.files {
        if !printable(root, f, zips) {
            continue;
        }
        let stem = stem(f.file_name()).to_lowercase();
        let image = d.files.iter().find(|i| i.kind == Kind::Image && stem_of(i).to_lowercase() == stem);
        out.push(single(f, category.clone(), image));
    }
}

fn single(f: &ScannedFile, category: Vec<String>, image: Option<&ScannedFile>) -> ScannedModel {
    let mut files = vec![f.clone()];
    if let Some(i) = image {
        files.push(i.clone());
    }
    ScannedModel { key: format!("f:{}", f.rel), name: display_name(stem(f.file_name())), category, cover: image.map(|i| i.rel.clone()), files }
}

fn stem(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(s, _)| s)
}

fn stem_of(f: &ScannedFile) -> &str {
    stem(f.file_name())
}

/// Dateiname als Anzeigename: `Drache_Kopf` → `Drache Kopf`.
pub fn display_name(stem: &str) -> String {
    let s = stem.replace('_', " ");
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.is_empty() { stem.to_string() } else { s }
}

/// Titelbild: ein Bild mit sprechendem Namen (Cover, Foto, Render …), sonst das erste Bild.
fn pick_cover(files: &[ScannedFile]) -> Option<String> {
    const HINTS: &[&str] = &["cover", "titel", "title", "foto", "photo", "render", "preview", "vorschau", "thumb", "main"];
    let images: Vec<&ScannedFile> = files.iter().filter(|f| f.kind == Kind::Image).collect();
    images
        .iter()
        .find(|f| {
            let n = f.file_name().to_lowercase();
            HINTS.iter().any(|h| n.contains(h))
        })
        .or(images.first())
        .map(|f| f.rel.clone())
}

/// Absoluter Pfad einer Bibliotheksdatei.
pub fn abs(root: &Path, rel: &str) -> PathBuf {
    rel.split('/').fold(root.to_path_buf(), |p, c| p.join(c))
}
