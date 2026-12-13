//! Reading the library folder and grouping it into models.
//!
//! **Per folder:** a folder that itself holds 3D or print files and has no subfolders with
//! further models is *one* model, with all the files in it (parts, photos, instructions).
//! The folders above it are categories. Subfolders like `files` or `images` count towards
//! the model above. Loose files in a folder that also has model subfolders, and loose files
//! right in the library folder, each become a model of their own.
//!
//! **Per file:** every 3D or print file is a model, folders are only categories. A picture
//! of the same name (`kopf.stl` + `kopf.png`) becomes its cover.
//!
//! A ZIP that holds 3D files counts like a model file.
//!
//! Folders the user "split into single models" are a category in "per folder" mode: every
//! file in them becomes a model of its own.

use crate::kinds::{Kind, is_ignored, is_part_folder};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::time::UNIX_EPOCH;

/// How far a scan is, for display. Counted from the background thread.
#[derive(Debug, Default)]
pub struct Progress {
    /// 0 = searching the folders, 1 = reading new and changed files, 2 = writing the index.
    pub phase: AtomicU8,
    /// Gelesene Ordner.
    pub dirs: AtomicUsize,
    /// Gefundene Dateien.
    pub files: AtomicUsize,
    /// The (new or changed) files to read, and how many of them are read already.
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

/// The result of the search: the models and the folders that could not be read (relative
/// paths). What lay in an unreadable folder must not count as deleted.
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

/// How files become models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupMode {
    /// One folder = one model (default; a figure mostly consists of several STLs).
    #[default]
    PerFolder,
    /// Every file is a model of its own, folders are ignored.
    PerFile,
}

/// A file as it lies on disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScannedFile {
    /// The path relative to the library folder, separated by `/`.
    pub rel: String,
    pub kind: Kind,
    pub size: u64,
    /// Modification time in seconds since 1970.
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
    /// Stays the same as long as the folder or file keeps its name: `d:<folder>` or `f:<file>`.
    pub key: String,
    pub name: String,
    /// Kategorien von oben nach unten, z. B. `["Figuren", "Tiere"]`.
    pub category: Vec<String>,
    /// Alle Dateien des Modells, druckbare zuerst, dann nach Pfad.
    pub files: Vec<ScannedFile>,
    /// The suggested cover (relative path of a picture), if there is one.
    pub cover: Option<String>,
}

impl ScannedModel {
    /// The printable files (models and print files).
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

/// Reads `root` and returns the models, sorted by category and name.
pub fn scan(root: &Path, mode: GroupMode) -> io::Result<Vec<ScannedModel>> {
    scan_with(root, mode, &HashSet::new())
}

/// Like [`scan`]; the folders in `split` (relative paths) are split into single models.
pub fn scan_with(root: &Path, mode: GroupMode, split: &HashSet<String>) -> io::Result<Vec<ScannedModel>> {
    Ok(scan_full(root, mode, split, &ZipCache::new(), &Progress::default())?.models)
}

/// Like [`scan_with`], with progress and the list of folders that could not be read; what
/// `known` knows about unchanged ZIPs is not read again.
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

/// Printable in the library's sense: a model, a print file or a ZIP with models in it.
fn printable(root: &Path, f: &ScannedFile, zips: &mut HashMap<String, bool>) -> bool {
    match f.kind {
        k if k.is_printable() => true,
        Kind::Archive if f.rel.to_ascii_lowercase().ends_with(".zip") => *zips.entry(f.rel.clone()).or_insert_with(|| zip_has_models(&root.join(&f.rel))),
        _ => false,
    }
}

/// Whether a ZIP holds 3D or print files (only its directory is read).
pub fn zip_has_models(path: &Path) -> bool {
    let Ok(file) = fs::File::open(path) else {
        return false;
    };
    let Ok(zip) = zip::ZipArchive::new(io::BufReader::new(file)) else {
        return false;
    };
    zip.file_names().filter_map(Result::ok).any(|n| Kind::of(&n).is_printable())
}

/// The files of a folder with its part subfolders (`files`, `images` …), recursively.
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

/// The cover: a picture with a telling name (Cover, Foto, Render …), otherwise the first picture.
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

/// The absolute path of a library file.
pub fn abs(root: &Path, rel: &str) -> PathBuf {
    rel.split('/').fold(root.to_path_buf(), |p, c| p.join(c))
}
