//! Duplikate: Kandidaten nach Fingerabdruck, gezeigt erst nach dem Vergleich des ganzen
//! Inhalts; „absichtlich doppelt“ blendet eine Gruppe aus. Gesucht wird nur auf Wunsch
//! ([`Library::verify_duplicates`]); das Ergebnis bleibt im Index, mit dem Zeitpunkt.

use super::{FileRow, Library, Result, file_row, now, sha256_file};
use crate::metalog::{Op, State};
use crate::scan::Progress;
use rusqlite::params;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering;

const DUP_IGNORED_KEY: &str = "dup_ignored";
const DUP_SCANNED_KEY: &str = "dup_scanned_at";

/// Geprüfte Duplikate.
#[derive(Debug, Default, Clone)]
pub struct Duplicates {
    /// Gruppen mit gleichem Inhalt (ganz gelesen), die größten zuerst.
    pub groups: Vec<Vec<FileRow>>,
    /// Kandidaten, die noch nicht ganz gelesen sind.
    pub pending: usize,
    /// Gruppen, die als „absichtlich doppelt“ ausgeblendet sind.
    pub ignored: usize,
    /// Wann zuletzt gesucht wurde (Unix-Sekunden); `None`: noch nie.
    pub scanned_at: Option<i64>,
}

impl Library {
    /// Duplikat-Gruppen (voller SHA-256), die als „absichtlich doppelt“ markiert sind.
    pub fn dup_ignored(&self) -> Result<HashSet<String>> {
        Ok(self.setting(DUP_IGNORED_KEY)?.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default())
    }

    pub(super) fn save_dup_ignored(&mut self, set: &HashSet<String>) -> Result<()> {
        let mut v: Vec<&String> = set.iter().collect();
        v.sort();
        self.set_setting(DUP_IGNORED_KEY, &serde_json::to_string(&v).unwrap_or_default())
    }

    /// Markiert eine Duplikat-Gruppe als „absichtlich doppelt“ (wird nicht mehr gezeigt) oder
    /// nimmt die Markierung zurück.
    pub fn set_dup_ignored(&mut self, sha: &str, on: bool) -> Result<()> {
        let mut set = self.dup_ignored()?;
        let changed = if on { set.insert(sha.to_string()) } else { set.remove(sha) };
        if changed {
            self.save_dup_ignored(&set)?;
        }
        self.log(vec![(sha.to_string(), Op::DupIgnore(on))]);
        Ok(())
    }

    /// Duplikate, deren ganzer Inhalt geprüft gleich ist (siehe
    /// [`Library::verify_duplicates`]), die größten zuerst. `FileRow::sha256` ist in den
    /// Gruppen der volle SHA-256 (gleich für die ganze Gruppe).
    pub fn duplicates(&self) -> Result<Duplicates> {
        let candidates = self.duplicate_candidates()?;
        let full = self.full_hashes()?;
        let ignored = self.dup_ignored()?;
        let scanned_at = self.setting(DUP_SCANNED_KEY)?.and_then(|s| s.parse().ok());
        let mut out = Duplicates { scanned_at, ..Default::default() };
        let mut by_sha: HashMap<String, Vec<FileRow>> = HashMap::new();
        for mut f in candidates {
            match full.get(&f.rel) {
                Some((size, mtime, sha)) if *size == f.size as i64 && *mtime == f.mtime => {
                    f.sha256 = sha.clone();
                    by_sha.entry(sha.clone()).or_default().push(f);
                }
                _ => out.pending += 1,
            }
        }
        for (sha, mut g) in by_sha {
            if g.len() < 2 {
                continue;
            }
            if ignored.contains(&sha) {
                out.ignored += 1;
                continue;
            }
            g.sort_by(|a, b| a.rel.cmp(&b.rel));
            out.groups.push(g);
        }
        out.groups.sort_by_key(|g| (std::cmp::Reverse(g[0].size * (g.len() as u64 - 1)), g[0].rel.clone()));
        Ok(out)
    }

    fn full_hashes(&self) -> Result<HashMap<String, (i64, i64, String)>> {
        let mut st = self.conn.prepare("SELECT rel, size, mtime, sha FROM fullhash")?;
        let v = st.query_map([], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?, r.get(3)?))))?.collect::<rusqlite::Result<_>>()?;
        Ok(v)
    }

    /// Dateien, die nach dem Fingerabdruck doppelt sein könnten, aber noch nicht ganz gelesen
    /// wurden.
    pub fn unverified_duplicates(&self) -> Result<Vec<FileRow>> {
        let full = self.full_hashes()?;
        Ok(self
            .duplicate_candidates()?
            .into_iter()
            .filter(|f| full.get(&f.rel).is_none_or(|(size, mtime, _)| *size != f.size as i64 || *mtime != f.mtime))
            .collect())
    }

    /// Liest die Kandidaten aus [`Library::unverified_duplicates`] ganz und merkt sich ihren
    /// SHA-256. Nur diese Dateien werden gelesen, nicht die ganze Bibliothek; jede nur einmal,
    /// bis sie sich ändert.
    pub fn verify_duplicates(&mut self, progress: &Progress) -> Result<()> {
        let todo = self.unverified_duplicates()?;
        progress.reset();
        progress.phase.store(1, Ordering::Relaxed);
        progress.to_read.store(todo.len(), Ordering::Relaxed);
        let mut shared = Vec::new();
        for f in todo {
            let path = self.path_of(&f.rel);
            if let Ok(sha) = sha256_file(&path) {
                self.conn
                    .execute("INSERT OR REPLACE INTO fullhash (rel, size, mtime, sha) VALUES (?1, ?2, ?3, ?4)", params![f.rel, f.size as i64, f.mtime, sha])?;
                shared.push((f.rel, Op::FullHash { size: f.size, mtime: f.mtime, sha }));
            }
            progress.read.fetch_add(1, Ordering::Relaxed);
        }
        self.conn.execute("DELETE FROM fullhash WHERE rel NOT IN (SELECT rel FROM files)", [])?;
        let at = now();
        self.set_setting(DUP_SCANNED_KEY, &at.to_string())?;
        // die anderen Geräte einer NAS-Bibliothek übernehmen das Ergebnis, statt neu zu lesen
        shared.push((String::new(), Op::DupScanned(at)));
        self.log(shared);
        Ok(())
    }

    /// Übernimmt, was andere Geräte bei ihrer Duplikat-Suche gelesen haben (Prüfsummen von
    /// Dateien, die sich seither nicht geändert haben, und wann sie gesucht haben). Gibt
    /// zurück, wie viel sich geändert hat.
    pub(super) fn merge_duplicate_search(&mut self, state: &State) -> Result<usize> {
        let mut n = 0;
        for (rel, (size, mtime, sha)) in &state.full_hashes {
            n += self.conn.execute(
                "INSERT OR REPLACE INTO fullhash (rel, size, mtime, sha)
                 SELECT ?1, ?2, ?3, ?4 WHERE EXISTS (SELECT 1 FROM files WHERE rel = ?1 AND size = ?2 AND mtime = ?3)
                 AND NOT EXISTS (SELECT 1 FROM fullhash WHERE rel = ?1 AND size = ?2 AND mtime = ?3 AND sha = ?4)",
                params![rel, *size as i64, mtime, sha],
            )?;
        }
        let ours: Option<i64> = self.setting(DUP_SCANNED_KEY)?.and_then(|s| s.parse().ok());
        if let Some(at) = state.dup_scanned.filter(|at| Some(*at) > ours) {
            self.set_setting(DUP_SCANNED_KEY, &at.to_string())?;
            n += 1;
        }
        Ok(n)
    }

    fn duplicate_candidates(&self) -> Result<Vec<FileRow>> {
        const PRINTABLE: &str = "(kind LIKE '{\"model\"%' OR kind LIKE '{\"print\"%')";
        let sql = format!(
            "SELECT id, model_id, rel, kind, size, mtime, sha256, info, thumb IS NOT NULL FROM files
             WHERE size > 0 AND {PRINTABLE} AND sha256 IN
                 (SELECT sha256 FROM files WHERE size > 0 AND {PRINTABLE} GROUP BY sha256 HAVING COUNT(*) > 1)
             ORDER BY sha256, rel"
        );
        let mut st = self.conn.prepare(&sql)?;
        let rows: Vec<FileRow> = st.query_map([], file_row)?.collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }
}
