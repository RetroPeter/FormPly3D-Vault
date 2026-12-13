//! The interface of FormPly3D Vault: a top bar with search, sync, settings and About, on the
//! left library, categories, tags and formats, in the middle the tiles, on the right the
//! chosen model. Every text in German and English.

use send::SendDialog;
use crate::jobs::{Done, Jobs, fnv};
use crate::prefs::{Dirs, Prefs, is_network};
use crate::programs::{self, Slicer};
use crate::style;
use crate::sync_ui::{MetaSeal, SyncPanel};
use egui::{Margin, TextureHandle, TextureOptions};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use vault_core::{CategoryCount, Duplicates, Event, Kind, Library, Lock, MetaLog, ModelDetail, ModelFormat, ModelRow, Query};

mod bars;
mod detail;
mod grid;
mod previews;
mod removal;
mod send;
mod tree;
mod windows;

/// Where the source code lives (for "About").
const SOURCE_URL: &str = "https://github.com/RetroPeter/FormPly3D-Vault";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Nav {
    All,
    Favorites,
    Duplicates,
}

/// What the duplicate job in the background does.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DupJob {
    /// Reads the last search's groups from the index (no file is read).
    Load,
    /// Reads the candidates in full first: only when asked for.
    Search,
}

enum Thumb {
    Pending,
    Ready(TextureHandle),
    Missing,
}

pub struct VaultApp {
    prefs: Prefs,
    dirs: Dirs,
    lib: Option<Library>,
    jobs: Jobs,
    sync: SyncPanel,
    refreshing: bool,
    /// The library lies on a network drive (its files are not synced, only the metadata).
    network: bool,
    /// The shared metadata as last read (applied again after each refresh: new models).
    meta_events: Vec<Event>,
    rows: Vec<ModelRow>,
    total: usize,
    favorites: usize,
    query: Query,
    nav: Nav,
    categories: Vec<CategoryCount>,
    tags: Vec<(String, usize)>,
    /// The last duplicate search (`scanned_at` None: never searched).
    duplicates: Duplicates,
    dup_job: Option<DupJob>,
    /// Asks before a whole model goes (to the recycle bin, or for good on a network drive).
    model_delete: Option<(i64, bool)>,
    /// Every model of the library, for preparing previews ahead of time.
    all_rows: Vec<ModelRow>,
    /// How far preparing previews ahead of time has got in `all_rows`.
    prerender_pos: usize,
    split: BTreeSet<String>,
    selected: BTreeSet<i64>,
    anchor: Option<usize>,
    detail: Option<ModelDetail>,
    thumbs: HashMap<i64, Thumb>,
    view: Option<(i64, TextureHandle)>,
    view_angle: (f32, f32),
    /// The view's height still follows the model (not dragged yet).
    view_auto: bool,
    note: String,
    tag_input: String,
    settings_open: bool,
    sync_open: bool,
    about_open: bool,
    keys_open: bool,
    send: Option<SendDialog>,
    /// Duplicates ticked to go to the recycle bin (paths in the library).
    dup_marked: BTreeSet<String>,
    dup_confirm: bool,
    slicers: Vec<Slicer>,
    /// The slicers are being looked for (reads the program folders and the Windows program
    /// list, which takes a moment: not while the window starts).
    slicer_search: Option<std::thread::JoinHandle<Vec<Slicer>>>,
    formply: Option<PathBuf>,
    status: Option<(String, f64)>,
    lockup: Option<TextureHandle>,
    focus_search: bool,
    /// A second start of the Vault asked this window to come to the front.
    wake: Arc<AtomicBool>,
}

/// Notes a step that held the window up for more than a tenth of a second (the window
/// freezes meanwhile), so a hang can be traced to its step.
fn note_slow(dirs: &Dirs, what: &str, start: std::time::Instant) {
    let ms = start.elapsed().as_millis();
    if ms >= 100 {
        crate::jobs::note(&dirs.data, &format!("{what}: {ms} ms"));
    }
}

fn index_path(dirs: &Dirs, root: &std::path::Path) -> PathBuf {
    dirs.data.join(format!("bibliothek-{:016x}.sqlite", fnv(&[&root.to_string_lossy()])))
}

/// 12345 → "12.345" (German) or "12,345".
fn thousands(v: u64) -> String {
    let s = v.to_string();
    let sep = if crate::i18n::english() { ',' } else { '.' };
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

pub(crate) fn size_text(b: u64) -> String {
    const U: [&str; 4] = ["Byte", "KB", "MB", "GB"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1024.0 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    let s = if i == 0 { format!("{b} Byte") } else { format!("{v:.1} {}", U[i]) };
    if crate::i18n::english() { s } else { s.replace('.', ",") }
}

/// The format names from the core ("Archiv") in the window's language.
fn format_label(f: &str) -> &str {
    if f == "Archiv" { t!("Archiv", "Archive") } else { f }
}

/// Can FormPly3D open this file?
fn formply_opens(k: Kind) -> bool {
    use ModelFormat::*;
    matches!(k, Kind::Model(Formply | Step | Iges | Stl | ThreeMf | Obj | Gltf))
}

/// Does it belong in the slicer?
fn slicer_takes(k: Kind) -> bool {
    use ModelFormat::*;
    matches!(k, Kind::Model(Stl | ThreeMf | Obj | Step | Amf | Ply) | Kind::Print(_))
}

impl VaultApp {
    pub fn new(cc: &eframe::CreationContext<'_>, wake: Arc<AtomicBool>) -> VaultApp {
        style::install(&cc.egui_ctx);
        let dirs = Dirs::get();
        let prefs = Prefs::load();
        crate::i18n::set_english(prefs.english);
        let jobs = Jobs::new(&cc.egui_ctx, dirs.thumbs());
        // the lockup (logo and name, light) at the top left and on the welcome card
        let lockup = image::load_from_memory(include_bytes!("../../../branding/png/lockup/formply3d-vault-lockup-light-600.png")).ok().map(|i| {
            let i = i.to_rgba8();
            cc.egui_ctx.load_texture(
                "lockup",
                egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i.as_raw()),
                TextureOptions::LINEAR,
            )
        });
        let mut app = VaultApp {
            query: Query { sort: prefs.sort, descending: prefs.descending, ..Default::default() },
            prefs,
            lib: None,
            jobs,
            sync: SyncPanel::new(),
            refreshing: false,
            network: false,
            meta_events: Vec::new(),
            rows: Vec::new(),
            total: 0,
            favorites: 0,
            nav: Nav::All,
            categories: Vec::new(),
            tags: Vec::new(),
            duplicates: Duplicates::default(),
            dup_job: None,
            model_delete: None,
            all_rows: Vec::new(),
            prerender_pos: 0,
            split: BTreeSet::new(),
            selected: BTreeSet::new(),
            anchor: None,
            detail: None,
            thumbs: HashMap::new(),
            view: None,
            view_angle: (-55.0, 28.0),
            view_auto: true,
            note: String::new(),
            tag_input: String::new(),
            settings_open: false,
            sync_open: false,
            about_open: false,
            keys_open: false,
            send: None,
            dup_marked: BTreeSet::new(),
            dup_confirm: false,
            slicers: Vec::new(),
            slicer_search: Some(std::thread::spawn(programs::find_slicers)),
            formply: None,
            status: None,
            lockup,
            focus_search: false,
            wake,
            dirs,
        };
        app.formply = app.prefs.formply.clone().filter(|p| programs::exists(p)).or_else(programs::find_formply);
        app.open_library();
        app.sync.resume(app.prefs.library.clone());
        app
    }

    fn say(&mut self, text: impl Into<String>, ctx: &egui::Context) {
        self.status = Some((text.into(), ctx.input(|i| i.time)));
    }

    // ---------- library ----------

    fn open_library(&mut self) {
        self.lib = None;
        self.rows.clear();
        self.thumbs.clear();
        self.selected.clear();
        self.detail = None;
        self.network = self.prefs.library.as_deref().is_some_and(is_network);
        self.sync.set_network(self.network);
        self.sync.set_folder(self.prefs.library.clone());
        self.meta_events.clear();
        self.jobs.watch_meta(None);
        // previews prepared ahead of time belong to the old library
        self.jobs.clear_background();
        self.all_rows.clear();
        self.prerender_pos = 0;
        self.duplicates = Duplicates::default();
        let Some(root) = self.prefs.library.clone() else {
            return;
        };
        let _ = std::fs::create_dir_all(&self.dirs.data);
        match Library::open(&index_path(&self.dirs, &root), &root) {
            Ok(lib) => {
                self.lib = Some(lib);
                self.update_journal();
                self.reload();
                self.start_refresh();
                self.duplicates_job(DupJob::Load);
            }
            Err(e) => self.status = Some((tf!("Bibliothek nicht lesbar: {e}", "Library not readable: {e}"), 0.0)),
        }
    }

    /// Shared metadata (tags, notes, favourites, covers, split folders) is on when the library
    /// lies on a network drive (every computer opens it) or this computer syncs it through a server.
    fn journal_wanted(&self) -> bool {
        self.network || self.sync.signed_in()
    }

    /// Switches the shared metadata on or off as needed, locked with the sync passphrase once
    /// it was checked; on: what this computer already has goes along once, and what still lies open
    /// on the share is locked.
    fn update_journal(&mut self) {
        let want = self.journal_wanted().then_some(self.sync.meta_keys().is_some());
        let Some(lib) = &mut self.lib else { return };
        if want == lib.journal().map(MetaLog::sealed) {
            return;
        }
        let Some(sealed) = want else {
            lib.set_journal(None);
            self.jobs.watch_meta(None);
            self.sync.meta_lock = Lock::Open;
            return;
        };
        let mut log = MetaLog::new(lib.root(), &self.prefs.device);
        if sealed && let Some(keys) = self.sync.meta_keys() {
            log = log.with_seal(Arc::new(MetaSeal(keys.clone())));
        }
        lib.set_journal(Some(log.clone()));
        let _ = lib.export_snapshot();
        if sealed {
            // in the background: on a NAS this reads and writes over the network
            let l = log.clone();
            std::thread::spawn(move || l.encrypt_all());
        }
        self.jobs.watch_meta(Some(log));
        self.jobs.reread_meta();
    }

    /// "1.234 Ordner, 45.678 Dateien" … what the running refresh is doing, for the user.
    fn progress_text(&self) -> (String, Option<f32>) {
        use std::sync::atomic::Ordering::Relaxed;
        let p = &self.jobs.progress;
        let n = |v: usize| thousands(v as u64);
        match p.phase.load(Relaxed) {
            0 => (
                tf!(
                    "Ordner werden durchsucht … {} Ordner, {} Dateien",
                    "Looking through folders … {} folders, {} files",
                    n(p.dirs.load(Relaxed)),
                    n(p.files.load(Relaxed))
                ),
                None,
            ),
            1 => {
                let (done, all) = (p.read.load(Relaxed), p.to_read.load(Relaxed).max(1));
                (tf!("Neue Dateien werden gelesen … {} von {}", "Reading new files … {} of {}", n(done), n(all)), Some(done as f32 / all as f32))
            }
            _ => (t!("Index wird geschrieben …", "Writing the index …").to_string(), Some(1.0)),
        }
    }

    fn start_refresh(&mut self) {
        let Some(root) = self.prefs.library.clone() else {
            return;
        };
        if self.refreshing {
            return;
        }
        if !root.is_dir() {
            self.status = Some((tf!("Bibliotheksordner nicht gefunden: {}", "Library folder not found: {}", root.display()), 0.0));
            return;
        }
        self.refreshing = true;
        self.jobs.refresh(index_path(&self.dirs, &root), root, self.prefs.mode);
    }

    /// Reads list, categories, tags and the chosen model anew from the index.
    fn reload(&mut self) {
        let Some(lib) = &self.lib else { return };
        let mut q = self.query.clone();
        q.favorites = self.nav == Nav::Favorites;
        // every model, in the list's order; without a filter that is the list itself
        let everything = Query { sort: q.sort, descending: q.descending, ..Query::default() };
        let all = lib.models(&everything).unwrap_or_default();
        self.rows = if q == everything { all.clone() } else { lib.models(&q).unwrap_or_default() };
        self.total = all.len();
        self.favorites = all.iter().filter(|m| m.favorite).count();
        // only the previews of models that changed (files, cover) are made again
        let before: HashMap<i64, &ModelRow> = self.all_rows.iter().map(|m| (m.id, m)).collect();
        let unchanged: HashSet<i64> = all.iter().filter(|m| before.get(&m.id) == Some(m)).map(|m| m.id).collect();
        self.thumbs.retain(|id, _| unchanged.contains(id));
        if unchanged.len() != all.len() {
            self.prerender_pos = 0;
        }
        self.all_rows = all;
        self.categories = lib.categories().unwrap_or_default();
        self.tags = lib.tags().unwrap_or_default();
        self.split = lib.split_folders().unwrap_or_default().into_iter().collect();
        // what a search or filter hides is no longer selected (and its details close)
        let visible: BTreeSet<i64> = self.rows.iter().map(|m| m.id).collect();
        self.selected.retain(|id| visible.contains(id));
        self.load_detail();
    }

    fn load_detail(&mut self) {
        let one = if self.selected.len() == 1 { self.selected.first().copied() } else { None };
        let Some(lib) = &self.lib else { return };
        let prev = self.detail.as_ref().map(|d| d.row.id);
        self.detail = one.and_then(|id| lib.model(id).ok());
        if let Some(d) = &self.detail
            && prev != Some(d.row.id)
        {
            self.note = d.note.clone();
            self.tag_input.clear();
            self.view = None;
            self.view_angle = (-55.0, if d.row.parts > 1 { 38.0 } else { 28.0 });
            self.view_auto = true;
            self.request_view(false);
        }
    }

    /// The files the turnable view is drawn from: the print files, or without any the FormPly3D
    /// designs, whose display mesh the app saves with them (beside an export of the same part
    /// they would only show it twice).
    fn renderable(&self, d: &ModelDetail) -> Vec<PathBuf> {
        let lib = self.lib.as_ref().expect("library open");
        let mut files: Vec<_> = d.files.iter().filter(|f| vault_render::can_render(&f.rel)).collect();
        if files.is_empty() {
            files = d.files.iter().filter(|f| f.kind == Kind::Model(ModelFormat::Formply)).collect();
        }
        files.into_iter().map(|f| lib.path_of(&f.rel)).collect()
    }

    /// `fast`: while the mouse turns the model (coarse, quick); otherwise sharp.
    fn request_view(&mut self, fast: bool) {
        let Some(d) = &self.detail else { return };
        let files = self.renderable(d);
        if !files.is_empty() {
            let elevation = (!self.view_auto).then_some(self.view_angle.1);
            self.jobs.view(d.row.id, files, self.view_angle.0, elevation, 400, fast);
        }
    }

    fn close_detail(&mut self) {
        self.selected.clear();
        self.load_detail();
    }

    /// The duplicate groups, in the background. A search reads files and only starts when
    /// the user asks for it; loading only reads the index.
    fn duplicates_job(&mut self, job: DupJob) {
        let Some(root) = self.prefs.library.clone() else {
            return;
        };
        if self.dup_job == Some(DupJob::Search) {
            return;
        }
        self.dup_job = Some(job);
        let journal = self.lib.as_ref().and_then(|l| l.journal().cloned());
        self.jobs.duplicates(index_path(&self.dirs, &root), root, journal, job == DupJob::Search);
    }

    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(done) = self.jobs.done.try_recv() {
            match done {
                Done::Refreshed(r) => {
                    self.refreshing = false;
                    match r {
                        Ok(rep) => {
                            let changed = rep.added + rep.removed + rep.moved + rep.hashed > 0;
                            if changed {
                                let mut parts = Vec::new();
                                if rep.added > 0 {
                                    parts.push(tf!("{} neu", "{} new", rep.added));
                                }
                                if rep.removed > 0 {
                                    parts.push(tf!("{} entfernt", "{} removed", rep.removed));
                                }
                                if rep.moved > 0 {
                                    parts.push(tf!("{} verschoben", "{} moved", rep.moved));
                                }
                                if !parts.is_empty() {
                                    self.say(tf!("Bibliothek aktualisiert: {}", "Library updated: {}", parts.join(", ")), ctx);
                                }
                            }
                            // models that came in may have tags or notes from other computers
                            if let Some(lib) = &mut self.lib
                                && lib.journal().is_some()
                            {
                                let _ = lib.export_snapshot();
                                let _ = lib.apply_events(self.meta_events.clone());
                                self.jobs.reread_meta();
                            }
                            self.reload();
                            // the last search shows what changed since (`pending`)
                            if changed && self.duplicates.scanned_at.is_some() {
                                self.duplicates_job(DupJob::Load);
                            }
                        }
                        Err(e) => self.say(tf!("Einlesen fehlgeschlagen: {e}", "Reading the library failed: {e}"), ctx),
                    }
                }
                Done::Dups(r) => {
                    self.dup_job = None;
                    match r {
                        Ok(d) => self.duplicates = d,
                        Err(e) => self.say(tf!("Duplikate prüfen fehlgeschlagen: {e}", "Checking duplicates failed: {e}"), ctx),
                    }
                }
                Done::Prepared => {}
                Done::Meta { events, lock } => {
                    self.meta_events = events;
                    self.sync.meta_lock = lock;
                    if let Some(lib) = &mut self.lib
                        && lib.journal().is_some()
                        && let Ok((changed, split)) = lib.apply_events(self.meta_events.clone())
                    {
                        if split {
                            self.start_refresh();
                        }
                        if changed {
                            self.reload();
                            // another device may have searched for duplicates
                            self.duplicates_job(DupJob::Load);
                        }
                    }
                }
                Done::Thumb { id, image } => {
                    let t = match image {
                        Some(img) => Thumb::Ready(ctx.load_texture(format!("t{id}"), img, TextureOptions::LINEAR)),
                        None => Thumb::Missing,
                    };
                    self.thumbs.insert(id, t);
                }
                Done::View { id, image, elevation } => {
                    if self.detail.as_ref().is_some_and(|d| d.row.id == id) {
                        if self.view_auto {
                            self.view_angle.1 = elevation;
                        }
                        self.view = Some((id, ctx.load_texture("view", image, TextureOptions::LINEAR)));
                    }
                }
            }
        }
        if self.slicer_search.as_ref().is_some_and(|h| h.is_finished())
            && let Some(h) = self.slicer_search.take()
        {
            self.slicers = h.join().unwrap_or_default();
        }
        // the sync brought or removed files: read the library again
        if self.sync.take_changed() {
            self.start_refresh();
        }
    }

    // ---------- actions ----------

    fn reveal_model(&self, id: i64) {
        let Some(lib) = &self.lib else { return };
        if let Ok(d) = lib.model(id)
            && let Some(f) = d.files.first()
        {
            let _ = programs::reveal(&lib.path_of(&f.rel));
        }
    }

    fn toggle_favorite(&mut self, id: i64, now: bool) {
        if let Some(lib) = &mut self.lib {
            let _ = lib.set_favorite(id, now);
        }
        self.reload();
    }

    fn split(&mut self, id: i64, ctx: &egui::Context) {
        if let Some(lib) = &mut self.lib
            && let Ok(true) = lib.split_model(id)
        {
            self.selected.clear();
            self.say(t!("Ordner wird in Einzelmodelle aufgeteilt …", "Splitting the folder into single models …"), ctx);
            self.start_refresh();
        }
    }

    fn join(&mut self, folder: &str, ctx: &egui::Context) {
        if let Some(lib) = &mut self.lib {
            let _ = lib.join_folder(folder);
            self.selected.clear();
            self.say(tf!("„{folder}“ wird wieder ein Modell …", "“{folder}” becomes one model again …"), ctx);
            self.start_refresh();
        }
    }

    fn pick_library(&mut self) {
        if let Some(dir) = rfd::FileDialog::new().set_title(t!("Bibliotheksordner wählen", "Choose the library folder")).pick_folder() {
            self.prefs.library = Some(dir);
            self.prefs.save();
            self.open_library();
        }
    }

    // ---------- UI ----------

    fn keys(&mut self, ctx: &egui::Context) {
        let (f, esc, f5, all, f1) = ctx.input(|i| {
            (
                i.modifiers.command && i.key_pressed(egui::Key::F),
                i.key_pressed(egui::Key::Escape),
                i.key_pressed(egui::Key::F5),
                i.modifiers.command && i.key_pressed(egui::Key::A),
                i.key_pressed(egui::Key::F1),
            )
        });
        let typing = ctx.memory(|m| m.focused().is_some()) || self.send.is_some() || self.dup_confirm || self.model_delete.is_some();
        if f {
            self.focus_search = true;
        }
        if f1 {
            self.keys_open = !self.keys_open;
        }
        if esc && !typing {
            if self.keys_open || self.about_open || self.settings_open {
                self.keys_open = false;
                self.about_open = false;
                self.settings_open = false;
            } else if !self.selected.is_empty() {
                self.close_detail();
            }
        }
        if f5 {
            self.start_refresh();
        }
        if all && !typing {
            self.selected = self.rows.iter().map(|r| r.id).collect();
            self.load_detail();
        }
    }
}

impl eframe::App for VaultApp {
    /// The soft grey behind the floating cards (eframe's own is almost black).
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        style::VIEW_TOP.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.wake.swap(false, Ordering::Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        let start = std::time::Instant::now();
        self.poll(&ctx);
        note_slow(&self.dirs, "Ergebnisse übernehmen", start);
        let step = std::time::Instant::now();
        self.update_journal();
        self.prerender();
        note_slow(&self.dirs, "Vorschauen einplanen", step);
        self.keys(&ctx);
        if self.refreshing {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(2));

        self.top_bar(ui);
        if self.lib.is_some() {
            self.side_bar(ui);
            self.status_bar(ui);
            // among the duplicates only the model asked for with its Modell button
            if self.nav != Nav::Duplicates || self.detail.is_some() {
                self.detail_panel(ui);
            }
        }
        egui::CentralPanel::default().frame(egui::Frame::new().fill(style::VIEW_TOP).inner_margin(Margin::same(16))).show(ui, |ui| {
            if self.lib.is_none() {
                self.welcome(ui);
            } else if self.nav == Nav::Duplicates {
                self.duplicates_view(ui);
            } else {
                self.grid(ui);
            }
        });
        self.settings(&ctx);
        self.about(&ctx);
        self.shortcuts(&ctx);
        self.send_dialog(&ctx);
        self.model_delete_dialog(&ctx);
        self.sync.show(&ctx, &mut self.sync_open);
        note_slow(&self.dirs, "Bild", start);
    }
}
