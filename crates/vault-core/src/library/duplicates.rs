//! Duplicates: candidates by fingerprint, shown only after the whole content was compared;
//! "intentionally twice" hides a group. The search runs only on request
//! ([`Library::verify_duplicates`]); the result stays in the index, with its time.

use super::{FileRow, Library, Result, file_row, now, sha256_file};
use crate::metalog::{Op, State};
use crate::scan::Progress;
use rusqlite::params;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering;

const DUP_IGNORED_KEY: &str = "dup_ignored";
const DUP_SCANNED_KEY: &str = "dup_scanned_at";

/// Checked duplicates.
#[derive(Debug, Default, Clone)]
pub struct Duplicates {
    /// Groups with the same content (read in full), the biggest first.
    pub groups: Vec<Vec<FileRow>>,
    /// Candidates that are not read in full yet.
    pub pending: usize,
    /// Groups hidden as "intentionally twice".
    pub ignored: usize,
    /// When the last search ran (Unix seconds); `None`: never yet.
    pub scanned_at: Option<i64>,
}

impl Library {
    /// Duplicate groups (full SHA-256) marked as "intentionally twice".
    pub fn dup_ignored(&self) -> Result<HashSet<String>> {
        Ok(self.setting(DUP_IGNORED_KEY)?.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default())
    }

    pub(super) fn save_dup_ignored(&mut self, set: &HashSet<String>) -> Result<()> {
        let mut v: Vec<&String> = set.iter().collect();
        v.sort();
        self.set_setting(DUP_IGNORED_KEY, &serde_json::to_string(&v).unwrap_or_default())
    }

    /// Marks a group of duplicates as "intentionally twice" (no longer shown) or takes the
    /// mark back.
    pub fn set_dup_ignored(&mut self, sha: &str, on: bool) -> Result<()> {
        let mut set = self.dup_ignored()?;
        let changed = if on { set.insert(sha.to_string()) } else { set.remove(sha) };
        if changed {
            self.save_dup_ignored(&set)?;
        }
        self.log(vec![(sha.to_string(), Op::DupIgnore(on))]);
        Ok(())
    }

    /// Duplicates whose whole content was checked to be the same (see
    /// [`Library::verify_duplicates`]), the biggest first. In the groups, `FileRow::sha256`
    /// is the full SHA-256 (the same for the whole group).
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

    /// Files that could be duplicates by their fingerprint but were not read in full
    /// yet.
    pub fn unverified_duplicates(&self) -> Result<Vec<FileRow>> {
        let full = self.full_hashes()?;
        Ok(self
            .duplicate_candidates()?
            .into_iter()
            .filter(|f| full.get(&f.rel).is_none_or(|(size, mtime, _)| *size != f.size as i64 || *mtime != f.mtime))
            .collect())
    }

    /// Reads the candidates from [`Library::unverified_duplicates`] in full and remembers
    /// their SHA-256. Only these files are read, not the whole library; each only once, until
    /// it changes.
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
        // the other devices of a NAS library take over the result instead of reading again
        shared.push((String::new(), Op::DupScanned(at)));
        self.log(shared);
        Ok(())
    }

    /// Takes over what other devices read in their duplicate search (checksums of files that
    /// have not changed since, and when they searched). Returns how much has
    /// changed.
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
