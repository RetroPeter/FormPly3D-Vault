//! Tile previews: where each comes from, and preparing them ahead of time.

use super::{Thumb, VaultApp};
use crate::jobs::Source;
use vault_core::{Kind, ModelFormat, ModelRow};

/// At most this many parts, and about this many bytes, are read for a tile. The turnable view
/// shows every part.
const TILE_PARTS: usize = 2;
const TILE_BYTES: u64 = 15 << 20;

impl VaultApp {
    pub(super) fn ensure_thumb(&mut self, m: &ModelRow) {
        if self.thumbs.contains_key(&m.id) {
            return;
        }
        match self.thumb_source(m) {
            Some((sig, s)) => {
                self.thumbs.insert(m.id, Thumb::Pending);
                self.jobs.thumb(m.id, &sig, s);
            }
            None => {
                self.thumbs.insert(m.id, Thumb::Missing);
            }
        }
    }

    /// Previews of models not seen yet are prepared, a few at a time and behind everything on
    /// screen. Afterwards every tile shows at once, also on a slow NAS. Not while the library is
    /// looked through: on a NAS reading the models would hold the search up badly (it asks
    /// the NAS about every folder); the search runs only at the start and on request.
    pub(super) fn prerender(&mut self) {
        if self.refreshing || self.prerender_pos >= self.all_rows.len() || self.jobs.foreground_waiting() > 0 || self.jobs.background_waiting() >= 4 {
            return;
        }
        let mut checked = 0;
        while self.prerender_pos < self.all_rows.len() && checked < 64 {
            let m = self.all_rows[self.prerender_pos].clone();
            self.prerender_pos += 1;
            checked += 1;
            if self.thumbs.contains_key(&m.id) {
                continue; // on screen already, or on its way there
            }
            if let Some((sig, src)) = self.thumb_source(&m)
                && !self.jobs.cache_path(&sig).exists()
            {
                self.jobs.thumb_background(m.id, &sig, src);
                if self.jobs.background_waiting() >= 4 {
                    break;
                }
            }
        }
    }

    /// Where a model's preview comes from, and the signature its cache file is named after.
    fn thumb_source(&self, m: &ModelRow) -> Option<(String, Source)> {
        let lib = self.lib.as_ref()?;
        let d = lib.model(m.id).ok()?;
        // pictures from the folder only when wanted; a cover chosen by hand always counts
        let local = self.prefs.local_previews;
        let cover = m.cover.clone().filter(|_| local || m.cover_user);
        let mut sig = vec![m.key.clone(), cover.clone().unwrap_or_default(), "v2".into(), if local { "lokal" } else { "render" }.into()];
        for f in &d.files {
            sig.push(format!("{}:{}:{}", f.rel, f.size, f.mtime));
        }
        let sig = sig.join("|");
        let source = if let Some(c) = &cover {
            Some(Source::Image(lib.path_of(c)))
        } else if local
            && let Some(fid) = m.thumb_file
            && let Ok(Some(t)) = lib.embedded_thumbnail(fid)
        {
            Some(Source::Bytes(t.data))
        } else {
            // for the tile a few parts are enough (all of them come over the network on a
            // NAS); the turnable view on the right shows every part
            // biggest first (it shows the model best), from the biggest that fits the budget;
            // when none fits, only the smallest
            let mut parts: Vec<_> = d.files.iter().filter(|f| vault_render::can_render(&f.rel)).collect();
            parts.sort_by_key(|f| std::cmp::Reverse(f.size));
            let first = parts.iter().position(|f| f.size <= TILE_BYTES).unwrap_or(parts.len().saturating_sub(1));
            let mut files = Vec::new();
            let mut bytes = 0u64;
            for f in parts.into_iter().skip(first) {
                if !files.is_empty() && (files.len() >= TILE_PARTS || bytes + f.size > TILE_BYTES) {
                    break;
                }
                bytes += f.size;
                files.push(lib.path_of(&f.rel));
            }
            if !files.is_empty() {
                Some(Source::Render(files))
            } else {
                d.files.iter().find(|f| f.kind == Kind::Model(ModelFormat::Formply)).map(|f| Source::Formply(lib.path_of(&f.rel)))
            }
        };
        source.map(|s| (sig, s))
    }
}
