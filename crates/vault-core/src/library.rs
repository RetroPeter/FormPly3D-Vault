//! Die lokale Bibliothek: Index aller Modelle mit Tags, Notizen, Favoriten, Prüfsummen,
//! eingebetteten Vorschaubildern und Druckdaten, in einer SQLite-Datei.
//!
//! Die Dateien selbst bleiben, wo sie sind: Der Vault verschiebt und ändert nichts.

use crate::kinds::{Kind, ModelFormat, PrintFormat};
use crate::meta::{self, ImageFormat, PrintInfo, Thumbnail};
use crate::metalog::{MetaLog, Op};
use crate::scan::{self, GroupMode, Progress, ScannedModel};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Datenbank: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("{0}")]
    Io(#[from] io::Error),
    #[error("kein solches Modell")]
    NotFound,
    /// Der Ordner ist leer, der Index kennt aber Modelle: eher ein nicht verbundenes Laufwerk
    /// als eine geleerte Bibliothek. Der Index bleibt, wie er ist (mit Tags und Notizen).
    #[error("Der Bibliotheksordner ist leer. Ist das Laufwerk verbunden?")]
    EmptyFolder,
}

pub type Result<T> = std::result::Result<T, Error>;

const SPLIT_KEY: &str = "split_folders";
const ZIPS_KEY: &str = "zip_models";

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS models (
    id          INTEGER PRIMARY KEY,
    key         TEXT NOT NULL UNIQUE,
    name        TEXT NOT NULL,
    category    TEXT NOT NULL DEFAULT '',
    cover       TEXT,
    cover_user  INTEGER NOT NULL DEFAULT 0,
    favorite    INTEGER NOT NULL DEFAULT 0,
    note        TEXT NOT NULL DEFAULT '',
    added_at    INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS files (
    id           INTEGER PRIMARY KEY,
    model_id     INTEGER NOT NULL REFERENCES models(id) ON DELETE CASCADE,
    rel          TEXT NOT NULL UNIQUE,
    kind         TEXT NOT NULL,
    size         INTEGER NOT NULL,
    mtime        INTEGER NOT NULL,
    sha256       TEXT NOT NULL,
    info         TEXT,
    thumb        BLOB,
    thumb_format TEXT
);
CREATE INDEX IF NOT EXISTS files_model ON files(model_id);
CREATE INDEX IF NOT EXISTS files_hash ON files(sha256);
CREATE TABLE IF NOT EXISTS tags (
    model_id INTEGER NOT NULL REFERENCES models(id) ON DELETE CASCADE,
    tag      TEXT NOT NULL COLLATE NOCASE,
    PRIMARY KEY (model_id, tag)
);
CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
-- full SHA-256 of duplicate candidates, read once (see Library::verify_duplicates)
CREATE TABLE IF NOT EXISTS fullhash (rel TEXT PRIMARY KEY, size INTEGER NOT NULL, mtime INTEGER NOT NULL, sha TEXT NOT NULL);
";

/// Version 2: `sha256` holds a content fingerprint (see [`fingerprint`]) instead of the hash of
/// the whole file, so a big library on a NAS is not read in full.
const VERSION: i64 = 2;

/// Die Bibliothek eines Ordners.
mod duplicates;
mod shared;

pub use duplicates::Duplicates;

pub struct Library {
    conn: Connection,
    root: PathBuf,
    /// Shared metadata with the other devices (see [`crate::metalog`]); `None` = off.
    journal: Option<MetaLog>,
}

/// Was ein Einlesen geändert hat.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct RefreshReport {
    pub models: usize,
    pub added: usize,
    pub removed: usize,
    /// Umbenannte oder verschobene Modelle, die Tags und Notizen behalten haben.
    pub moved: usize,
    /// Neu gelesene Dateien (neu oder geändert); alle anderen kamen aus dem Index.
    pub hashed: usize,
}

/// Eine Zeile der Modellliste.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ModelRow {
    pub id: i64,
    pub key: String,
    pub name: String,
    pub category: Vec<String>,
    pub favorite: bool,
    pub tags: Vec<String>,
    /// Druckbare Dateien (Modelle, Druckdateien, ZIPs mit Modellen).
    pub parts: usize,
    /// Größe aller Dateien des Modells.
    pub bytes: u64,
    /// Vorkommende Formate, z. B. `["STL", "3MF"]`.
    pub formats: Vec<String>,
    /// Titelbild (Bild-Datei des Modells), falls vorhanden.
    pub cover: Option<String>,
    /// Das Titelbild hat jemand von Hand gewählt (sonst: das erste Bild im Ordner).
    pub cover_user: bool,
    /// Datei mit eingebettetem Vorschaubild, falls vorhanden.
    pub thumb_file: Option<i64>,
    pub added_at: i64,
    pub updated_at: i64,
}

/// Eine Datei eines Modells.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FileRow {
    pub id: i64,
    pub model_id: i64,
    pub rel: String,
    pub kind: Kind,
    pub size: u64,
    pub mtime: i64,
    pub sha256: String,
    pub info: Option<PrintInfo>,
    pub has_thumb: bool,
}

impl FileRow {
    pub fn file_name(&self) -> &str {
        self.rel.rsplit('/').next().unwrap_or(&self.rel)
    }
}

/// Alles zu einem Modell.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ModelDetail {
    pub row: ModelRow,
    pub note: String,
    pub files: Vec<FileRow>,
}

/// Sortierung der Liste.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    #[default]
    Name,
    Added,
    Updated,
    Size,
    Category,
}

/// Filter für die Liste. Alles leer = alle Modelle.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Query {
    /// Suchwörter; jedes muss in Name, Kategorie, Tag, Dateiname oder Notiz vorkommen.
    pub text: String,
    /// Alle diese Tags (UND).
    pub tags: Vec<String>,
    /// Nur diese Kategorie und darunter.
    pub category: Vec<String>,
    /// Nur Modelle mit einem dieser Formate ("STL", "3MF", "G-Code" …).
    pub formats: Vec<String>,
    pub favorites: bool,
    pub sort: Sort,
    pub descending: bool,
}

/// Eine Kategorie mit der Zahl ihrer Modelle (inklusive Unterkategorien).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CategoryCount {
    pub path: Vec<String>,
    pub models: usize,
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// Gespeichert wird die Art als JSON (`"image"`, `{"model":"stl"}`).
fn kind_str(k: Kind) -> String {
    serde_json::to_string(&k).unwrap_or_default()
}

fn kind_parse(s: &str) -> Kind {
    serde_json::from_str(s).unwrap_or(Kind::Other)
}

/// SHA-256 einer Datei (hex), gestreamt.
pub fn sha256_file(path: &Path) -> io::Result<String> {
    let mut f = fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Bis zu dieser Größe wird eine Datei ganz gelesen.
const WHOLE_UP_TO: u64 = 256 << 10;
const SAMPLE: u64 = 64 << 10;

/// Inhaltlicher Fingerabdruck einer Datei (SHA-256, hex): Kleine Dateien ganz, große über
/// Größe, Anfang, Ende und vier Stichproben aus der Mitte. So muss eine große Bibliothek auf
/// einer NAS beim ersten Einlesen nicht komplett über das Netz gelesen werden. Für Duplikate
/// genügt das zum Finden; bevor etwas gelöscht wird, vergleicht [`sha256_file`] den ganzen
/// Inhalt.
pub fn fingerprint(path: &Path) -> io::Result<String> {
    use std::io::{Seek, SeekFrom};
    let mut f = fs::File::open(path)?;
    let len = f.metadata()?.len();
    if len <= WHOLE_UP_TO {
        drop(f);
        return sha256_file(path);
    }
    let mut h = Sha256::new();
    h.update(b"fp2");
    h.update(len.to_le_bytes());
    let mut buf = vec![0u8; SAMPLE as usize];
    let mut take = |f: &mut fs::File, at: u64, n: u64, h: &mut Sha256| -> io::Result<()> {
        f.seek(SeekFrom::Start(at))?;
        let b = &mut buf[..n as usize];
        f.read_exact(b)?;
        h.update(&*b);
        Ok(())
    };
    take(&mut f, 0, SAMPLE, &mut h)?;
    for i in 1..=4u64 {
        take(&mut f, len / 5 * i, SAMPLE / 4, &mut h)?;
    }
    take(&mut f, len - SAMPLE, SAMPLE, &mut h)?;
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

struct Known {
    id: i64,
    model_id: i64,
    size: u64,
    mtime: i64,
    sha256: String,
}

struct Prepared {
    file: scan::ScannedFile,
    sha256: String,
    info: Option<String>,
    thumb: Option<Thumbnail>,
    reused: bool,
}

impl Library {
    /// Öffnet (oder erzeugt) den Index `db` für den Bibliotheksordner `root`.
    pub fn open(db: &Path, root: &Path) -> Result<Library> {
        if let Some(dir) = db.parent() {
            fs::create_dir_all(dir)?;
        }
        let conn = Connection::open(db)?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")?;
        conn.execute_batch(SCHEMA)?;
        let v: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if v < VERSION {
            // older index: read every file again on the next refresh (tags and notes stay)
            conn.execute_batch(&format!("UPDATE files SET mtime = -1; PRAGMA user_version = {VERSION};"))?;
        }
        Ok(Library { conn, root: root.to_path_buf(), journal: None })
    }

    /// Ein Index nur im Speicher (Tests, Vorschau).
    pub fn in_memory(root: &Path) -> Result<Library> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        conn.execute_batch(SCHEMA)?;
        Ok(Library { conn, root: root.to_path_buf(), journal: None })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Absoluter Pfad einer Datei der Bibliothek.
    pub fn path_of(&self, rel: &str) -> PathBuf {
        scan::abs(&self.root, rel)
    }

    /// Liest den Ordner neu ein und bringt den Index auf Stand. Nur neue oder geänderte
    /// Dateien werden gelesen. Tags, Notizen und Favoriten wandern mit, wenn ein Modell
    /// umbenannt oder verschoben wird oder der Modus wechselt.
    pub fn refresh(&mut self, mode: GroupMode) -> Result<RefreshReport> {
        self.refresh_with(mode, &Progress::default())
    }

    /// Wie [`Library::refresh`], mit Fortschritt für die Anzeige.
    pub fn refresh_with(&mut self, mode: GroupMode, progress: &Progress) -> Result<RefreshReport> {
        let split = self.split_folders()?;
        let known: scan::ZipCache = self.setting(ZIPS_KEY)?.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let scanned = scan::scan_full(&self.root, mode, &split, &known, progress)?;
        if scanned.models.is_empty() && scanned.unreadable.is_empty() && self.conn.query_row("SELECT EXISTS(SELECT 1 FROM models)", [], |r| r.get::<_, bool>(0))? {
            return Err(Error::EmptyFolder);
        }
        let rep = self.apply(scanned.models, &scanned.unreadable, progress)?;
        if scanned.zips != known {
            self.set_setting(ZIPS_KEY, &serde_json::to_string(&scanned.zips).unwrap_or_default())?;
        }
        Ok(rep)
    }

    /// Die Ordner, die „in Einzelmodelle aufgeteilt“ sind (relative Pfade).
    pub fn split_folders(&self) -> Result<HashSet<String>> {
        Ok(self.setting(SPLIT_KEY)?.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default())
    }

    pub(super) fn save_split(&mut self, split: &HashSet<String>) -> Result<()> {
        let mut v: Vec<&String> = split.iter().collect();
        v.sort();
        self.set_setting(SPLIT_KEY, &serde_json::to_string(&v).unwrap_or_default())
    }

    /// „In Einzelmodelle aufteilen“: Das Ordner-Modell `id` wird beim nächsten Einlesen zu
    /// einer Kategorie, jede Datei darin zu einem eigenen Modell (mit den Tags des Ordners).
    /// Gibt den Ordner zurück; `false`, wenn das Modell kein Ordner-Modell ist.
    pub fn split_model(&mut self, id: i64) -> Result<bool> {
        let key: String = self.conn.query_row("SELECT key FROM models WHERE id = ?1", [id], |r| r.get(0)).optional()?.ok_or(Error::NotFound)?;
        let Some(folder) = key.strip_prefix("d:") else {
            return Ok(false);
        };
        let mut split = self.split_folders()?;
        split.insert(folder.to_string());
        self.save_split(&split)?;
        self.log(vec![(folder.to_string(), Op::Split(true))]);
        Ok(true)
    }

    /// Macht das Aufteilen rückgängig: Der Ordner wird wieder ein Modell.
    pub fn join_folder(&mut self, folder: &str) -> Result<()> {
        let mut split = self.split_folders()?;
        if split.remove(folder) {
            self.save_split(&split)?;
        }
        self.log(vec![(folder.to_string(), Op::Split(false))]);
        Ok(())
    }

    fn known_files(&self) -> Result<HashMap<String, Known>> {
        let mut st = self.conn.prepare("SELECT id, model_id, rel, size, mtime, sha256 FROM files")?;
        let rows = st.query_map([], |r| {
            Ok((r.get::<_, String>(2)?, Known { id: r.get(0)?, model_id: r.get(1)?, size: r.get::<_, i64>(3)? as u64, mtime: r.get(4)?, sha256: r.get(5)? }))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    fn apply(&mut self, scanned: Vec<ScannedModel>, unreadable: &[String], progress: &Progress) -> Result<RefreshReport> {
        let mut rep = RefreshReport { models: scanned.len(), ..Default::default() };
        let known = self.known_files()?;
        // files in folders that could not be read this time are not gone
        let in_unreadable = |rel: &str| unreadable.iter().any(|d| rel.strip_prefix(d.as_str()).is_some_and(|r| r.starts_with('/')));
        progress.phase.store(1, Ordering::Relaxed);
        let to_read = scanned.iter().flat_map(|m| &m.files).filter(|f| known.get(&f.rel).is_none_or(|k| k.size != f.size || k.mtime != f.mtime)).count();
        progress.to_read.store(to_read, Ordering::Relaxed);

        // read new and changed files before the transaction (slow part, no lock held)
        let mut prepared: Vec<Vec<Prepared>> = Vec::with_capacity(scanned.len());
        for m in &scanned {
            let mut v = Vec::with_capacity(m.files.len());
            for f in &m.files {
                match known.get(&f.rel) {
                    Some(k) if k.size == f.size && k.mtime == f.mtime => {
                        v.push(Prepared { file: f.clone(), sha256: k.sha256.clone(), info: None, thumb: None, reused: true })
                    }
                    _ => {
                        let path = self.path_of(&f.rel);
                        progress.read.fetch_add(1, Ordering::Relaxed);
                        let Ok(sha256) = fingerprint(&path) else {
                            continue;
                        }; // vanished meanwhile
                        let (thumb, info) = read_meta(&path, f.kind);
                        rep.hashed += 1;
                        v.push(Prepared {
                            file: f.clone(),
                            sha256,
                            info: info.filter(|i| !i.is_empty()).and_then(|i| serde_json::to_string(&i).ok()),
                            thumb,
                            reused: false,
                        });
                    }
                }
            }
            prepared.push(v);
        }

        progress.phase.store(2, Ordering::Relaxed);
        let tx = self.conn.transaction()?;
        let existing: HashMap<String, i64> = {
            let mut st = tx.prepare("SELECT key, id FROM models")?;
            st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?
        };
        // which old model each file (by path and by content) belonged to
        let old_by_rel: HashMap<&str, i64> = known.iter().map(|(rel, k)| (rel.as_str(), k.model_id)).collect();
        let mut old_by_hash: HashMap<&str, HashSet<i64>> = HashMap::new();
        for k in known.values() {
            old_by_hash.entry(k.sha256.as_str()).or_default().insert(k.model_id);
        }
        let mut old_files: HashMap<i64, HashSet<&str>> = HashMap::new();
        for k in known.values() {
            old_files.entry(k.model_id).or_default().insert(k.sha256.as_str());
        }
        let existing_ids: HashSet<i64> = existing.values().copied().collect();
        let scanned_keys: HashSet<&str> = scanned.iter().map(|m| m.key.as_str()).collect();
        let mut claimed: HashSet<i64> = existing.iter().filter(|(k, _)| scanned_keys.contains(k.as_str())).map(|(_, &id)| id).collect();
        let mut inherit: Vec<(i64, Vec<i64>)> = Vec::new(); // new model id <- old model ids

        let t = now();
        let mut live_models = HashSet::new();
        let mut live_rels = HashSet::new();
        for (m, files) in scanned.iter().zip(&prepared) {
            let category = m.category.join("/");
            let id = if let Some(&id) = existing.get(&m.key) {
                tx.execute(
                    "UPDATE models SET name = ?2, category = ?3, cover = CASE WHEN cover_user = 1 THEN cover ELSE ?4 END WHERE id = ?1",
                    params![id, m.name, category, m.cover],
                )?;
                id
            } else {
                // a model under a new key: moved, renamed, or regrouped (mode change)
                let mut sources: Vec<i64> = Vec::new();
                for p in files {
                    let from_rel = old_by_rel.get(p.file.rel.as_str()).copied();
                    let from_hash = old_by_hash.get(p.sha256.as_str());
                    for o in from_rel.into_iter().chain(from_hash.into_iter().flatten().copied()) {
                        if !existing_ids.contains(&o) || sources.contains(&o) {
                            continue;
                        }
                        sources.push(o);
                    }
                }
                let hashes: HashSet<&str> = files.iter().map(|p| p.sha256.as_str()).collect();
                let same = sources.iter().copied().find(|o| !claimed.contains(o) && old_files.get(o).is_some_and(|h| *h == hashes));
                if let Some(o) = same {
                    claimed.insert(o);
                    rep.moved += 1;
                    tx.execute(
                        "UPDATE models SET key = ?2, name = ?3, category = ?4, cover = CASE WHEN cover_user = 1 THEN cover ELSE ?5 END WHERE id = ?1",
                        params![o, m.key, m.name, category, m.cover],
                    )?;
                    o
                } else {
                    rep.added += 1;
                    tx.execute(
                        "INSERT INTO models (key, name, category, cover, added_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
                        params![m.key, m.name, category, m.cover, t],
                    )?;
                    let id = tx.last_insert_rowid();
                    if !sources.is_empty() {
                        inherit.push((id, sources));
                    }
                    id
                }
            };
            live_models.insert(id);
            let mut changed = false;
            for p in files {
                live_rels.insert(p.file.rel.clone());
                let kind = kind_str(p.file.kind);
                if p.reused {
                    let k = &known[&p.file.rel];
                    if k.model_id != id {
                        tx.execute("UPDATE files SET model_id = ?2 WHERE id = ?1", params![k.id, id])?;
                    }
                    continue;
                }
                changed = true;
                let (thumb, fmt) = match &p.thumb {
                    Some(t) => (Some(t.data.as_slice()), Some(kind_str_fmt(t.format))),
                    None => (None, None),
                };
                tx.execute(
                    "INSERT INTO files (model_id, rel, kind, size, mtime, sha256, info, thumb, thumb_format)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                     ON CONFLICT(rel) DO UPDATE SET model_id = ?1, kind = ?3, size = ?4, mtime = ?5, sha256 = ?6,
                         info = ?7, thumb = ?8, thumb_format = ?9",
                    params![id, p.file.rel, kind, p.file.size as i64, p.file.mtime, p.sha256, p.info, thumb, fmt],
                )?;
            }
            if changed {
                tx.execute("UPDATE models SET updated_at = ?2 WHERE id = ?1", params![id, t])?;
            }
        }
        // files that are gone
        {
            let gone: Vec<i64> = known.iter().filter(|(rel, _)| !live_rels.contains(*rel) && !in_unreadable(rel)).map(|(_, k)| k.id).collect();
            for id in gone {
                tx.execute("DELETE FROM files WHERE id = ?1", [id])?;
            }
        }
        // new models inherit tags, favorite and (from a single source) the note of the models
        // their files came from, before those are removed
        for (id, sources) in &inherit {
            for o in sources {
                tx.execute("INSERT OR IGNORE INTO tags (model_id, tag) SELECT ?1, tag FROM tags WHERE model_id = ?2", params![id, o])?;
                tx.execute("UPDATE models SET favorite = 1 WHERE id = ?1 AND (SELECT favorite FROM models WHERE id = ?2) = 1", params![id, o])?;
            }
            if let [o] = sources.as_slice() {
                tx.execute("UPDATE models SET note = (SELECT note FROM models WHERE id = ?2) WHERE id = ?1 AND note = ''", params![id, o])?;
            }
        }
        // models that are gone
        let kept: HashSet<i64> = known.iter().filter(|(rel, _)| in_unreadable(rel)).map(|(_, k)| k.model_id).collect();
        let gone: Vec<i64> = existing.values().copied().filter(|id| !live_models.contains(id) && !kept.contains(id)).collect();
        rep.removed = gone.len();
        for id in gone {
            tx.execute("DELETE FROM models WHERE id = ?1", [id])?;
        }
        tx.commit()?;
        Ok(rep)
    }

    // ---------- reading ----------

    fn rows(&self, where_id: Option<i64>) -> Result<Vec<ModelRow>> {
        let sql = "SELECT m.id, m.key, m.name, m.category, m.favorite, m.cover, m.added_at, m.updated_at,
                (SELECT group_concat(tag, char(31)) FROM (SELECT tag FROM tags WHERE model_id = m.id ORDER BY tag COLLATE NOCASE)),
                (SELECT group_concat(kind, char(31)) FROM files WHERE model_id = m.id),
                (SELECT COALESCE(SUM(size), 0) FROM files WHERE model_id = m.id),
                (SELECT id FROM files WHERE model_id = m.id AND thumb IS NOT NULL ORDER BY rel LIMIT 1),
                m.cover_user
             FROM models m WHERE (?1 IS NULL OR m.id = ?1)";
        let mut st = self.conn.prepare_cached(sql)?;
        let rows = st.query_map([where_id], |r| {
            let cat: String = r.get(3)?;
            let tags: Option<String> = r.get(8)?;
            let kinds: Option<String> = r.get(9)?;
            let kinds: Vec<Kind> = kinds.unwrap_or_default().split('\u{1f}').filter(|s| !s.is_empty()).map(kind_parse).collect();
            let mut formats: Vec<String> = Vec::new();
            for k in &kinds {
                if (k.is_printable() || *k == Kind::Archive) && !formats.iter().any(|f| f == k.label()) {
                    formats.push(k.label().to_string());
                }
            }
            formats.sort();
            Ok(ModelRow {
                id: r.get(0)?,
                key: r.get(1)?,
                name: r.get(2)?,
                category: if cat.is_empty() { vec![] } else { cat.split('/').map(str::to_string).collect() },
                favorite: r.get::<_, i64>(4)? != 0,
                cover: r.get(5)?,
                added_at: r.get(6)?,
                updated_at: r.get(7)?,
                tags: tags.unwrap_or_default().split('\u{1f}').filter(|s| !s.is_empty()).map(str::to_string).collect(),
                parts: kinds.iter().filter(|k| k.is_printable() || **k == Kind::Archive).count(),
                bytes: r.get::<_, i64>(10)? as u64,
                formats,
                thumb_file: r.get(11)?,
                cover_user: r.get::<_, i64>(12)? != 0,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Die Modelle, gefiltert und sortiert.
    pub fn models(&self, q: &Query) -> Result<Vec<ModelRow>> {
        let mut rows = self.rows(None)?;
        let words: Vec<String> = q.text.split_whitespace().map(str::to_lowercase).collect();
        let search: HashMap<i64, String> = if words.is_empty() {
            HashMap::new()
        } else {
            // file names and notes join the searchable text
            let mut st = self.conn.prepare("SELECT m.id, m.note, (SELECT group_concat(rel, ' ') FROM files WHERE model_id = m.id) FROM models m")?;
            st.query_map([], |r| Ok((r.get::<_, i64>(0)?, format!("{} {}", r.get::<_, String>(1)?, r.get::<_, Option<String>>(2)?.unwrap_or_default()))))?
                .collect::<rusqlite::Result<_>>()?
        };
        rows.retain(|m| {
            if q.favorites && !m.favorite {
                return false;
            }
            if !q.category.is_empty() && !m.category.starts_with(&q.category) {
                return false;
            }
            if !q.tags.iter().all(|t| m.tags.iter().any(|mt| mt.eq_ignore_ascii_case(t))) {
                return false;
            }
            if !q.formats.is_empty() && !q.formats.iter().any(|f| m.formats.iter().any(|mf| mf.eq_ignore_ascii_case(f))) {
                return false;
            }
            if !words.is_empty() {
                let hay = format!("{} {} {} {}", m.name, m.category.join(" "), m.tags.join(" "), search.get(&m.id).map_or("", String::as_str)).to_lowercase();
                return words.iter().all(|w| hay.contains(w.as_str()));
            }
            true
        });
        let name_key = |m: &ModelRow| m.name.to_lowercase();
        match q.sort {
            Sort::Name => rows.sort_by_key(name_key),
            Sort::Added => rows.sort_by(|a, b| b.added_at.cmp(&a.added_at).then_with(|| name_key(a).cmp(&name_key(b)))),
            Sort::Updated => rows.sort_by(|a, b| b.updated_at.cmp(&a.updated_at).then_with(|| name_key(a).cmp(&name_key(b)))),
            Sort::Size => rows.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| name_key(a).cmp(&name_key(b)))),
            Sort::Category => rows.sort_by(|a, b| (&a.category, name_key(a)).cmp(&(&b.category, name_key(b)))),
        }
        if q.descending {
            rows.reverse();
        }
        Ok(rows)
    }

    /// Ein Modell mit Dateien und Notiz.
    pub fn model(&self, id: i64) -> Result<ModelDetail> {
        let row = self.rows(Some(id))?.pop().ok_or(Error::NotFound)?;
        let note: String = self.conn.query_row("SELECT note FROM models WHERE id = ?1", [id], |r| r.get(0))?;
        let files = self.files_where("model_id = ?1", id)?;
        Ok(ModelDetail { row, note, files })
    }

    fn files_where(&self, cond: &str, arg: i64) -> Result<Vec<FileRow>> {
        let sql = format!("SELECT id, model_id, rel, kind, size, mtime, sha256, info, thumb IS NOT NULL FROM files WHERE {cond} ORDER BY rel");
        let mut st = self.conn.prepare(&sql)?;
        let rows = st.query_map([arg], file_row)?;
        let mut v: Vec<FileRow> = rows.collect::<rusqlite::Result<_>>()?;
        v.sort_by(|a, b| (!a.kind.is_printable(), &a.rel).cmp(&(!b.kind.is_printable(), &b.rel)));
        Ok(v)
    }

    /// Eine Datei nach ihrer ID.
    pub fn file(&self, id: i64) -> Result<FileRow> {
        self.files_where("id = ?1", id)?.pop().ok_or(Error::NotFound)
    }

    /// Das eingebettete Vorschaubild einer Datei (aus 3MF oder G-Code).
    pub fn embedded_thumbnail(&self, file_id: i64) -> Result<Option<Thumbnail>> {
        let r = self
            .conn
            .query_row("SELECT thumb, thumb_format FROM files WHERE id = ?1 AND thumb IS NOT NULL", [file_id], |r| {
                Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, Option<String>>(1)?))
            })
            .optional()?;
        Ok(r.map(|(data, f)| Thumbnail { format: f.and_then(|f| serde_json::from_str(&format!("\"{f}\"")).ok()).unwrap_or(ImageFormat::Png), data }))
    }

    /// Alle Tags mit der Zahl ihrer Modelle, alphabetisch.
    pub fn tags(&self) -> Result<Vec<(String, usize)>> {
        let mut st = self.conn.prepare("SELECT tag, COUNT(*) FROM tags GROUP BY tag COLLATE NOCASE ORDER BY tag COLLATE NOCASE")?;
        let v = st.query_map([], |r| Ok((r.get(0)?, r.get::<_, i64>(1)? as usize)))?.collect::<rusqlite::Result<_>>()?;
        Ok(v)
    }

    /// Alle Kategorien als flache Liste (Eltern vor Kindern) mit Modellzahlen.
    pub fn categories(&self) -> Result<Vec<CategoryCount>> {
        let mut st = self.conn.prepare("SELECT category, COUNT(*) FROM models GROUP BY category")?;
        let mut counts: BTreeMap<Vec<String>, usize> = BTreeMap::new();
        for r in st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as usize)))? {
            let (cat, n) = r?;
            if cat.is_empty() {
                continue;
            }
            let comps: Vec<String> = cat.split('/').map(str::to_string).collect();
            for i in 1..=comps.len() {
                *counts.entry(comps[..i].to_vec()).or_default() += n;
            }
        }
        Ok(counts.into_iter().map(|(path, models)| CategoryCount { path, models }).collect())
    }

    /// Eine Einstellung lesen (vom Programm frei belegbar).
    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self.conn.query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0)).optional()?)
    }

    pub fn set_setting(&mut self, key: &str, value: &str) -> Result<()> {
        self.conn.execute("INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = ?2", params![key, value])?;
        Ok(())
    }

    // ---------- writing ----------

    /// Setzt die Tags eines Modells (leere und doppelte werden entfernt).
    pub fn set_tags(&mut self, id: i64, tags: &[String]) -> Result<()> {
        let old = self.model_tags(id)?;
        let new: Vec<&str> = tags.iter().map(|t| t.trim()).filter(|t| !t.is_empty()).collect();
        let key = self.key_of(id);
        let tx = self.conn.transaction()?;
        exists(&tx, id)?;
        tx.execute("DELETE FROM tags WHERE model_id = ?1", [id])?;
        for t in tags {
            let t = t.trim();
            if !t.is_empty() {
                tx.execute("INSERT OR IGNORE INTO tags (model_id, tag) VALUES (?1, ?2)", params![id, t])?;
            }
        }
        tx.commit()?;
        if let Some(k) = key {
            let mut ev = Vec::new();
            for o in &old {
                if !new.iter().any(|n| n.eq_ignore_ascii_case(o)) {
                    ev.push((k.clone(), Op::TagDel(o.clone())));
                }
            }
            for n in &new {
                if !old.iter().any(|o| o.eq_ignore_ascii_case(n)) {
                    ev.push((k.clone(), Op::TagAdd(n.to_string())));
                }
            }
            self.log(ev);
        }
        Ok(())
    }

    /// Fügt mehreren Modellen einen Tag hinzu.
    pub fn add_tag(&mut self, ids: &[i64], tag: &str) -> Result<()> {
        let tag = tag.trim();
        if tag.is_empty() {
            return Ok(());
        }
        let tx = self.conn.transaction()?;
        for id in ids {
            tx.execute("INSERT OR IGNORE INTO tags (model_id, tag) SELECT id, ?2 FROM models WHERE id = ?1", params![id, tag])?;
        }
        tx.commit()?;
        let ev = ids.iter().filter_map(|&id| self.key_of(id)).map(|k| (k, Op::TagAdd(tag.to_string()))).collect();
        self.log(ev);
        Ok(())
    }

    /// Entfernt einen Tag von mehreren Modellen.
    pub fn remove_tag(&mut self, ids: &[i64], tag: &str) -> Result<()> {
        let tx = self.conn.transaction()?;
        for id in ids {
            tx.execute("DELETE FROM tags WHERE model_id = ?1 AND tag = ?2", params![id, tag])?;
        }
        tx.commit()?;
        let ev = ids.iter().filter_map(|&id| self.key_of(id)).map(|k| (k, Op::TagDel(tag.to_string()))).collect();
        self.log(ev);
        Ok(())
    }

    /// Benennt einen Tag überall um (oder führt ihn mit einem bestehenden zusammen).
    pub fn rename_tag(&mut self, from: &str, to: &str) -> Result<()> {
        let to = to.trim();
        let keys: Vec<String> = {
            let mut st = self.conn.prepare("SELECT m.key FROM models m JOIN tags t ON t.model_id = m.id WHERE t.tag = ?1")?;
            st.query_map([from], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?
        };
        let tx = self.conn.transaction()?;
        if !to.is_empty() {
            tx.execute("INSERT OR IGNORE INTO tags (model_id, tag) SELECT model_id, ?2 FROM tags WHERE tag = ?1", params![from, to])?;
        }
        tx.execute("DELETE FROM tags WHERE tag = ?1 AND tag <> ?2", params![from, to])?;
        tx.commit()?;
        if from != to {
            let mut ev = Vec::new();
            for k in keys {
                if !from.eq_ignore_ascii_case(to) {
                    ev.push((k.clone(), Op::TagDel(from.to_string())));
                }
                if !to.is_empty() {
                    ev.push((k, Op::TagAdd(to.to_string())));
                }
            }
            self.log(ev);
        }
        Ok(())
    }

    pub fn set_note(&mut self, id: i64, note: &str) -> Result<()> {
        changed(self.conn.execute("UPDATE models SET note = ?2 WHERE id = ?1", params![id, note])?)?;
        self.log_one(id, Op::Note(note.to_string()));
        Ok(())
    }

    pub fn set_favorite(&mut self, id: i64, favorite: bool) -> Result<()> {
        changed(self.conn.execute("UPDATE models SET favorite = ?2 WHERE id = ?1", params![id, favorite as i64])?)?;
        self.log_one(id, Op::Fav(favorite));
        Ok(())
    }

    /// Legt das Titelbild fest (ein Bild des Modells) oder setzt es mit `None` auf automatisch.
    pub fn set_cover(&mut self, id: i64, rel: Option<&str>) -> Result<()> {
        match rel {
            Some(r) => changed(self.conn.execute("UPDATE models SET cover = ?2, cover_user = 1 WHERE id = ?1", params![id, r])?)?,
            None => changed(self.conn.execute("UPDATE models SET cover_user = 0 WHERE id = ?1", [id])?)?,
        }
        self.log_one(id, Op::Cover(rel.map(str::to_string)));
        Ok(())
    }
}

fn exists(tx: &rusqlite::Transaction<'_>, id: i64) -> Result<()> {
    let n: i64 = tx.query_row("SELECT COUNT(*) FROM models WHERE id = ?1", [id], |r| r.get(0))?;
    if n == 0 { Err(Error::NotFound) } else { Ok(()) }
}

fn changed(n: usize) -> Result<()> {
    if n == 0 { Err(Error::NotFound) } else { Ok(()) }
}

fn kind_str_fmt(f: ImageFormat) -> String {
    serde_json::to_string(&f).unwrap_or_default().trim_matches('"').to_string()
}

fn file_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<FileRow> {
    let info: Option<String> = r.get(7)?;
    Ok(FileRow {
        id: r.get(0)?,
        model_id: r.get(1)?,
        rel: r.get(2)?,
        kind: kind_parse(&r.get::<_, String>(3)?),
        size: r.get::<_, i64>(4)? as u64,
        mtime: r.get(5)?,
        sha256: r.get(6)?,
        info: info.and_then(|s| serde_json::from_str(&s).ok()),
        has_thumb: r.get(8)?,
    })
}

/// Vorschaubild und Druckdaten, soweit die Datei sie mitbringt. Fehler zählen als „nichts“.
fn read_meta(path: &Path, kind: Kind) -> (Option<Thumbnail>, Option<PrintInfo>) {
    let r = match kind {
        Kind::Model(ModelFormat::ThreeMf) => meta::read_3mf(path),
        Kind::Print(PrintFormat::Gcode) => meta::read_gcode(path),
        _ => return (None, None),
    };
    match r {
        Ok((t, i)) => (t, Some(i)),
        Err(_) => (None, None),
    }
}
