//! Shared metadata: tags, notes, favourites, covers and split folders, for all devices of
//! one library.
//!
//! Every device writes its changes only to its own file
//! `<library>/.formply-vault/meta/<device>.jsonl` (one JSON line per change, append-only).
//! All devices read all files and so arrive at the same state: per model and field the
//! latest change counts, for tags per tag the latest adding or removing.
//!
//! Because every file has only one writer there are no conflicts, whether the files reach
//! the other devices through a network share (library on the NAS) or through FormPly3D
//! Sync (library on every computer).
//!
//! With a key ([`Seal`], from the sync passphrase) every line is encrypted (`enc:` in
//! front). Once the marker [`LOCK_FILE`] lies in the folder, only encrypted lines count:
//! whoever lacks the passphrase can read nothing and slip nothing in.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// The metadata folder, relative to the library.
pub const META_DIR: &str = ".formply-vault/meta";

/// The marker in the metadata folder: they are encrypted. It holds [`LOCK_TEXT`], encrypted,
/// by which a device tells whether its passphrase fits.
pub const LOCK_FILE: &str = "verschluesselt";
const LOCK_TEXT: &[u8] = b"formply-vault/meta/v1";
const SEALED: &str = "enc:";

/// Seals and opens lines, with the key from the sync passphrase.
pub trait Seal: Send + Sync + std::fmt::Debug {
    fn seal(&self, plain: &[u8]) -> io::Result<String>;
    /// `None`: not sealed with this key, or altered.
    fn open(&self, sealed: &str) -> Option<Vec<u8>>;
}

/// Whether the metadata is open and fits this device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lock {
    /// Not encrypted.
    Open,
    /// Encrypted, and this device's key fits.
    Unlocked,
    /// Encrypted, but this device has no key.
    Locked,
    /// Encrypted with another passphrase.
    WrongKey,
}

/// One change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", content = "v", rename_all = "snake_case")]
pub enum Op {
    TagAdd(String),
    TagDel(String),
    Note(String),
    Fav(bool),
    /// The cover chosen by hand (relative path) or automatic again (`None`).
    Cover(Option<String>),
    /// A folder split into single models (`true`) or one model again (`false`). Here `k` is
    /// the folder, not a model key.
    Split(bool),
    /// A duplicate group (`k` = full SHA-256) "intentionally twice" (`true`) or shown
    /// again (`false`).
    DupIgnore(bool),
    /// The full SHA-256 of a file (`k` = relative path), as a device read it in the duplicate
    /// search: the others need not read it once more.
    FullHash { size: u64, mtime: i64, sha: String },
    /// A duplicate search ran at this time (Unix seconds); `k` is empty.
    DupScanned(i64),
}

/// One line of the file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// The time in milliseconds since 1970. The snapshot at first switching on gets 1, so
    /// every real change counts later.
    pub t: i64,
    /// The device.
    pub d: String,
    /// The model key (`d:<folder>`, `f:<file>`) or, for `split`, the folder.
    pub k: String,
    #[serde(flatten)]
    pub op: Op,
}

pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// The final state after all changes of all devices.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct State {
    pub notes: HashMap<String, String>,
    pub favorites: HashMap<String, bool>,
    pub covers: HashMap<String, Option<String>>,
    /// Modell → Tag (klein geschrieben) → (Tag wie geschrieben, vorhanden).
    pub tags: HashMap<String, HashMap<String, (String, bool)>>,
    pub split: HashMap<String, bool>,
    pub dup_ignored: HashMap<String, bool>,
    /// Path → (size, modification time, SHA-256).
    pub full_hashes: HashMap<String, (u64, i64, String)>,
    /// The latest duplicate search of any device.
    pub dup_scanned: Option<i64>,
}

impl State {
    /// Replays the changes in order of time (same time: by device).
    pub fn replay(mut events: Vec<Event>) -> State {
        events.sort_by(|a, b| (a.t, &a.d).cmp(&(b.t, &b.d)));
        let mut s = State::default();
        for e in events {
            match e.op {
                Op::TagAdd(t) => {
                    s.tags.entry(e.k).or_default().insert(t.to_lowercase(), (t, true));
                }
                Op::TagDel(t) => {
                    s.tags.entry(e.k).or_default().insert(t.to_lowercase(), (t, false));
                }
                Op::Note(n) => {
                    s.notes.insert(e.k, n);
                }
                Op::Fav(f) => {
                    s.favorites.insert(e.k, f);
                }
                Op::Cover(c) => {
                    s.covers.insert(e.k, c);
                }
                Op::Split(b) => {
                    s.split.insert(e.k, b);
                }
                Op::DupIgnore(b) => {
                    s.dup_ignored.insert(e.k, b);
                }
                Op::FullHash { size, mtime, sha } => {
                    s.full_hashes.insert(e.k, (size, mtime, sha));
                }
                Op::DupScanned(at) => s.dup_scanned = s.dup_scanned.max(Some(at)),
            }
        }
        s
    }
}

/// The metadata files of a library, as one device sees them.
#[derive(Debug, Clone)]
pub struct MetaLog {
    dir: PathBuf,
    device: String,
    seal: Option<Arc<dyn Seal>>,
}

impl MetaLog {
    /// `device`: a name unique across all devices (computer name plus a random part).
    pub fn new(root: &Path, device: &str) -> MetaLog {
        let device: String = device.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
        MetaLog { dir: root.join(META_DIR), device: if device.is_empty() { "geraet".into() } else { device }, seal: None }
    }

    /// With a key: what this device writes is encrypted.
    pub fn with_seal(mut self, seal: Arc<dyn Seal>) -> MetaLog {
        self.seal = Some(seal);
        self
    }

    pub fn sealed(&self) -> bool {
        self.seal.is_some()
    }

    /// Whether the metadata is encrypted and this device's key fits.
    pub fn lock(&self) -> Lock {
        let Ok(mark) = fs::read_to_string(self.dir.join(LOCK_FILE)) else {
            return Lock::Open;
        };
        match &self.seal {
            None => Lock::Locked,
            Some(s) if s.open(mark.trim()).as_deref() == Some(LOCK_TEXT) => Lock::Unlocked,
            Some(_) => Lock::WrongKey,
        }
    }

    /// Encrypts everything that stands open so far: all changes of all devices go encrypted
    /// into this device's own file, the open files disappear, and the marker tells all
    /// devices that only encrypted lines count from now on. Without a key, or when already
    /// encrypted, nothing happens.
    ///
    /// shortcut: what another device appends exactly during the switch is lost; coordinate
    /// through a lock file if that is ever needed.
    pub fn encrypt_all(&self) -> io::Result<()> {
        let Some(seal) = &self.seal else { return Ok(()) };
        if self.lock() != Lock::Open {
            return Ok(());
        }
        let events = self.read_all();
        let files: Vec<PathBuf> = fs::read_dir(&self.dir).map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "jsonl")).collect()).unwrap_or_default();
        fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join(format!(".{}.neu", self.device));
        fs::write(&tmp, self.lines(&events)?)?;
        for f in files {
            fs::remove_file(f)?;
        }
        fs::rename(&tmp, self.own())?;
        fs::write(self.dir.join(LOCK_FILE), seal.seal(LOCK_TEXT)?)
    }

    /// The file's lines for `events`, encrypted when there is a key.
    fn lines(&self, events: &[Event]) -> io::Result<String> {
        let mut buf = String::new();
        for e in events {
            let json = serde_json::to_string(e).map_err(io::Error::other)?;
            match &self.seal {
                Some(s) => {
                    buf.push_str(SEALED);
                    buf.push_str(&s.seal(json.as_bytes())?);
                }
                None => buf.push_str(&json),
            }
            buf.push('\n');
        }
        Ok(buf)
    }

    /// One line of the file: encrypted only with a fitting key, open only as long as the
    /// metadata is not encrypted.
    fn parse(&self, line: &str, locked: bool) -> Option<Event> {
        match line.strip_prefix(SEALED) {
            Some(sealed) => serde_json::from_slice(&self.seal.as_ref()?.open(sealed)?).ok(),
            None if locked => None,
            None => serde_json::from_str(line).ok(),
        }
    }

    pub fn device(&self) -> &str {
        &self.device
    }

    fn own(&self) -> PathBuf {
        self.dir.join(format!("{}.jsonl", self.device))
    }

    /// Whether this device has written anything yet.
    pub fn has_own(&self) -> bool {
        fs::metadata(self.own()).is_ok_and(|m| m.len() > 0)
    }

    /// Appends changes to this device's own file. If the metadata is encrypted and the key
    /// does not fit, the change stays on this device (the others would not read it
    /// anyway).
    pub fn append(&self, events: &[Event]) -> io::Result<()> {
        if events.is_empty() {
            return Ok(());
        }
        if matches!(self.lock(), Lock::Locked | Lock::WrongKey) {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "Metadaten verschlüsselt"));
        }
        fs::create_dir_all(&self.dir)?;
        let buf = self.lines(events)?;
        let mut f = fs::OpenOptions::new().create(true).append(true).open(self.own())?;
        f.write_all(buf.as_bytes())?;
        f.flush()
    }

    /// A change now, from this device.
    pub fn event(&self, key: &str, op: Op) -> Event {
        Event { t: now_ms(), d: self.device.clone(), k: key.to_string(), op }
    }

    /// Changes as soon as any device has written something (names, sizes, times).
    pub fn signature(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let Ok(rd) = fs::read_dir(&self.dir) else {
            return 0;
        };
        let mut v: Vec<(String, u64, u128)> = rd
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                let m = e.metadata().ok()?;
                let t = m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
                (name.ends_with(".jsonl") || name == LOCK_FILE).then_some((name, m.len(), t))
            })
            .collect();
        v.sort();
        for (n, l, t) in v {
            for b in n.bytes().chain(l.to_le_bytes()).chain(t.to_le_bytes()) {
                h ^= b as u64;
                h = h.wrapping_mul(0x0100_0000_01b3);
            }
        }
        h
    }

    /// All changes of all devices. Unreadable lines (say, a half-written last line while
    /// another device is writing) are skipped, and so is everything this device cannot
    /// decrypt.
    pub fn read_all(&self) -> Vec<Event> {
        let mut out = Vec::new();
        let locked = self.dir.join(LOCK_FILE).exists();
        let Ok(rd) = fs::read_dir(&self.dir) else {
            return out;
        };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".jsonl") || name.starts_with('.') {
                continue;
            }
            let Ok(text) = fs::read_to_string(e.path()) else {
                continue;
            };
            out.extend(text.lines().filter_map(|l| self.parse(l, locked)));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_wins_per_field_and_tag() {
        let t = tempfile::tempdir().unwrap();
        let a = MetaLog::new(t.path(), "PC-A 1");
        let b = MetaLog::new(t.path(), "PC-B");
        assert_eq!(a.device(), "PC-A_1");
        let ev = |log: &MetaLog, t, k: &str, op| Event { t, d: log.device().into(), k: k.into(), op };
        a.append(&[ev(&a, 10, "d:Drache", Op::Note("alt".into())), ev(&a, 10, "d:Drache", Op::TagAdd("Bemalen".into()))]).unwrap();
        b.append(&[ev(&b, 20, "d:Drache", Op::Note("neu".into())), ev(&b, 30, "d:Drache", Op::TagDel("bemalen".into()))]).unwrap();
        a.append(&[ev(&a, 40, "d:Drache", Op::Fav(true)), ev(&a, 50, "Figuren", Op::Split(true))]).unwrap();
        let s = State::replay(a.read_all());
        assert_eq!(s.notes["d:Drache"], "neu");
        assert!(!s.tags["d:Drache"]["bemalen"].1);
        assert!(s.favorites["d:Drache"]);
        assert!(s.split["Figuren"]);
        assert!(a.has_own() && b.has_own());
        let sig = a.signature();
        b.append(&[ev(&b, 60, "d:Drache", Op::Fav(false))]).unwrap();
        assert_ne!(sig, a.signature());
    }

    /// A stand-in for the real cipher: the key and the text in hex.
    #[derive(Debug)]
    struct Key(u8);

    impl Seal for Key {
        fn seal(&self, plain: &[u8]) -> io::Result<String> {
            Ok(format!("{}:{}", self.0, plain.iter().map(|b| format!("{b:02x}")).collect::<String>()))
        }
        fn open(&self, sealed: &str) -> Option<Vec<u8>> {
            let hex = sealed.strip_prefix(&format!("{}:", self.0))?;
            (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok()).collect()
        }
    }

    #[test]
    fn encrypted_metadata_needs_the_key() {
        let t = tempfile::tempdir().unwrap();
        let a = MetaLog::new(t.path(), "A");
        let b = MetaLog::new(t.path(), "B");
        a.append(&[a.event("d:Drache", Op::Note("geheim".into()))]).unwrap();
        b.append(&[b.event("d:Drache", Op::Fav(true))]).unwrap();
        let c = MetaLog::new(t.path(), "C").with_seal(Arc::new(Key(7)));
        assert_eq!(c.lock(), Lock::Open);
        c.encrypt_all().unwrap();
        assert_eq!(c.lock(), Lock::Unlocked);
        let s = State::replay(c.read_all());
        assert_eq!(s.notes["d:Drache"], "geheim");
        assert!(s.favorites["d:Drache"]);
        // nothing readable is left on the share
        let names: Vec<String> = fs::read_dir(t.path().join(META_DIR)).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert!(!names.contains(&"A.jsonl".to_string()) && !names.contains(&"B.jsonl".to_string()), "{names:?}");
        assert!(!fs::read_to_string(t.path().join(META_DIR).join("C.jsonl")).unwrap().contains("geheim"));
        // without the key: nothing to read, nothing to write
        assert_eq!(a.lock(), Lock::Locked);
        assert!(a.read_all().is_empty());
        assert!(a.append(&[a.event("d:Drache", Op::Note("unterschoben".into()))]).is_err());
        // a plain line slipped in by hand does not count
        let mut f = fs::OpenOptions::new().append(true).open(t.path().join(META_DIR).join("C.jsonl")).unwrap();
        f.write_all(br#"{"t":99999999999999,"d":"C","k":"d:Drache","op":"note","v":"fremd"}"#).unwrap();
        f.write_all(b"\n").unwrap();
        assert_eq!(State::replay(c.read_all()).notes["d:Drache"], "geheim");
        // another passphrase
        let other = MetaLog::new(t.path(), "D").with_seal(Arc::new(Key(9)));
        assert_eq!(other.lock(), Lock::WrongKey);
        assert!(other.read_all().is_empty());
    }

    #[test]
    fn half_written_line_is_skipped() {
        let t = tempfile::tempdir().unwrap();
        let a = MetaLog::new(t.path(), "A");
        a.append(&[a.event("f:x.stl", Op::Fav(true))]).unwrap();
        let mut f = fs::OpenOptions::new().append(true).open(t.path().join(META_DIR).join("A.jsonl")).unwrap();
        f.write_all(br#"{"t":5,"d":"A","k""#).unwrap();
        assert_eq!(a.read_all().len(), 1);
    }
}
