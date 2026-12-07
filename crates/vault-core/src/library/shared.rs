//! Gemeinsame Metadaten mit den anderen Geräten (siehe [`crate::metalog`]): was dieses Gerät
//! ändert, wird angehängt; was alle geschrieben haben, wird in den Index übernommen.

use super::{Library, Result};
use crate::metalog::{Event, MetaLog, Op, State};
use rusqlite::params;
use std::collections::{HashMap, HashSet};

/// Setzt oder entfernt die Einträge in `set` nach dem Endstand `flags`; sagt, ob sich etwas
/// geändert hat.
fn merge_flags(set: &mut HashSet<String>, flags: &HashMap<String, bool>) -> bool {
    let before = set.clone();
    for (k, on) in flags {
        if *on {
            set.insert(k.clone());
        } else {
            set.remove(k);
        }
    }
    *set != before
}

impl Library {
    /// Schaltet die gemeinsamen Metadaten ein (`Some`) oder aus.
    pub fn set_journal(&mut self, log: Option<MetaLog>) {
        self.journal = log;
    }

    pub fn journal(&self) -> Option<&MetaLog> {
        self.journal.as_ref()
    }

    pub(super) fn key_of(&self, id: i64) -> Option<String> {
        self.conn.query_row("SELECT key FROM models WHERE id = ?1", [id], |r| r.get(0)).ok()
    }

    pub(super) fn model_tags(&self, id: i64) -> Result<Vec<String>> {
        let mut st = self.conn.prepare("SELECT tag FROM tags WHERE model_id = ?1")?;
        let v = st.query_map([id], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        Ok(v)
    }

    pub(super) fn log_one(&self, id: i64, op: Op) {
        if self.journal.is_some()
            && let Some(k) = self.key_of(id)
        {
            self.log(vec![(k, op)]);
        }
    }

    /// Schreibt Änderungen dieses Geräts in die gemeinsamen Metadaten. Klappt das nicht (etwa
    /// weil die NAS gerade nicht erreichbar ist), bleibt die Änderung lokal erhalten.
    pub(super) fn log(&self, ops: Vec<(String, Op)>) {
        let Some(j) = &self.journal else { return };
        let ev: Vec<Event> = ops.into_iter().map(|(k, op)| j.event(&k, op)).collect();
        let _ = j.append(&ev);
    }

    /// Beim ersten Einschalten auf diesem Gerät: Was es schon an Tags, Notizen, Favoriten,
    /// Titelbildern und Aufteilungen hat, geht an die anderen. Mit Zeitpunkt 1, damit jede
    /// spätere echte Änderung (auch von anderen Geräten) Vorrang hat.
    pub fn export_snapshot(&mut self) -> Result<()> {
        let Some(j) = &self.journal else {
            return Ok(());
        };
        if j.has_own() {
            return Ok(());
        }
        let mut ev = Vec::new();
        let ev_at = |k: &str, op: Op| Event { t: 1, d: j.device().to_string(), k: k.to_string(), op };
        {
            let mut st = self.conn.prepare("SELECT key, favorite, note, cover, cover_user FROM models")?;
            let rows = st.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?, r.get::<_, Option<String>>(3)?, r.get::<_, i64>(4)?))
            })?;
            for r in rows {
                let (k, fav, note, cover, cover_user) = r?;
                if fav != 0 {
                    ev.push(ev_at(&k, Op::Fav(true)));
                }
                if !note.is_empty() {
                    ev.push(ev_at(&k, Op::Note(note)));
                }
                if cover_user != 0 && cover.is_some() {
                    ev.push(ev_at(&k, Op::Cover(cover)));
                }
            }
            let mut st = self.conn.prepare("SELECT m.key, t.tag FROM tags t JOIN models m ON m.id = t.model_id")?;
            for r in st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
                let (k, t) = r?;
                ev.push(ev_at(&k, Op::TagAdd(t)));
            }
        }
        let mut split: Vec<String> = self.split_folders()?.into_iter().collect();
        split.sort();
        ev.extend(split.iter().map(|f| ev_at(f, Op::Split(true))));
        let mut ign: Vec<String> = self.dup_ignored()?.into_iter().collect();
        ign.sort();
        ev.extend(ign.iter().map(|s| ev_at(s, Op::DupIgnore(true))));
        j.append(&ev)?;
        Ok(())
    }

    /// Übernimmt den gemeinsamen Stand aller Geräte in den Index. Gibt zurück, ob sich etwas
    /// geändert hat und ob sich die aufgeteilten Ordner geändert haben (dann muss neu
    /// eingelesen werden).
    pub fn apply_journal(&mut self) -> Result<(bool, bool)> {
        let events = match &self.journal {
            Some(j) => j.read_all(),
            None => return Ok((false, false)),
        };
        self.apply_events(events)
    }

    /// Wie [`Library::apply_journal`], mit schon gelesenen Änderungen (etwa aus einem
    /// Hintergrund-Thread, damit eine langsame NAS die Oberfläche nicht aufhält).
    pub fn apply_events(&mut self, events: Vec<Event>) -> Result<(bool, bool)> {
        let state = State::replay(events);
        let ids: HashMap<String, i64> = {
            let mut st = self.conn.prepare("SELECT key, id FROM models")?;
            st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?
        };
        let mut n = 0usize;
        let tx = self.conn.transaction()?;
        for (k, note) in &state.notes {
            if let Some(id) = ids.get(k) {
                n += tx.execute("UPDATE models SET note = ?2 WHERE id = ?1 AND note <> ?2", params![id, note])?;
            }
        }
        for (k, fav) in &state.favorites {
            if let Some(id) = ids.get(k) {
                n += tx.execute("UPDATE models SET favorite = ?2 WHERE id = ?1 AND favorite <> ?2", params![id, *fav as i64])?;
            }
        }
        for (k, cover) in &state.covers {
            if let Some(id) = ids.get(k) {
                n += match cover {
                    Some(c) => {
                        tx.execute("UPDATE models SET cover = ?2, cover_user = 1 WHERE id = ?1 AND (cover_user = 0 OR cover IS NOT ?2)", params![id, c])?
                    }
                    None => tx.execute("UPDATE models SET cover_user = 0 WHERE id = ?1 AND cover_user = 1", [id])?,
                };
            }
        }
        for (k, tags) in &state.tags {
            let Some(id) = ids.get(k) else { continue };
            for (tag, present) in tags.values() {
                n += if *present {
                    tx.execute("INSERT OR IGNORE INTO tags (model_id, tag) VALUES (?1, ?2)", params![id, tag])?
                } else {
                    tx.execute("DELETE FROM tags WHERE model_id = ?1 AND tag = ?2", params![id, tag])?
                };
            }
        }
        tx.commit()?;
        let mut split = self.split_folders()?;
        let split_changed = merge_flags(&mut split, &state.split);
        if split_changed {
            self.save_split(&split)?;
        }
        let mut ignored = self.dup_ignored()?;
        if merge_flags(&mut ignored, &state.dup_ignored) {
            self.save_dup_ignored(&ignored)?;
            n += 1;
        }
        n += self.merge_duplicate_search(&state)?;
        Ok((n > 0 || split_changed, split_changed))
    }
}
