//! Arbeit im Hintergrund: Bibliothek einlesen, Vorschaubilder erzeugen (mit Cache auf der
//! Platte) und die drehbare 3D-Ansicht zeichnen. Die Oberfläche bleibt dabei flüssig.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use vault_core::{Duplicates, Event, GroupMode, Library, Lock, MetaLog, Progress, RefreshReport};
use vault_render::{Prepared, Style};

/// Kantenlänge der Vorschaubilder im Cache.
pub const THUMB: u32 = 384;

/// Ergebnisse für die Oberfläche.
pub enum Done {
    Refreshed(Result<RefreshReport, String>),
    /// The duplicate groups, read from the index (after a search: the candidates read in full).
    Dups(Result<Duplicates, String>),
    /// A preview was prepared in the background (written to the cache, nothing to show).
    Prepared,
    /// The shared metadata changed (some device wrote to it): all events of all devices this
    /// one can read, and whether the metadata is locked to it.
    Meta { events: Vec<Event>, lock: Lock },
    Thumb {
        id: i64,
        image: Option<egui::ColorImage>,
    },
    /// `elevation`: the view's height angle, chosen for the model when the job asked for none.
    View {
        id: i64,
        image: egui::ColorImage,
        elevation: f32,
    },
}

/// Woraus ein Vorschaubild entsteht.
#[derive(Clone, Debug)]
pub enum Source {
    /// Ein Foto oder Bild des Modells.
    Image(PathBuf),
    /// Ein in 3MF oder G-Code eingebettetes Bild.
    Bytes(Vec<u8>),
    /// 3D-Dateien, die gerendert werden.
    Render(Vec<PathBuf>),
    /// Ein FormPly-Design mit eingebettetem Vorschaubild.
    Formply(PathBuf),
}

#[derive(Clone)]
struct ThumbJob {
    id: i64,
    cache: PathBuf,
    source: Source,
    /// Prepared ahead of time: only into the cache, nothing goes to the screen.
    background: bool,
}

struct Queue {
    jobs: Mutex<VecDeque<ThumbJob>>,
    cv: Condvar,
    /// The data folder, for `langsam.log`.
    log: PathBuf,
}

struct ViewJob {
    id: i64,
    files: Vec<PathBuf>,
    azimuth: f32,
    elevation: Option<f32>,
    size: u32,
    /// While dragging: coarse mesh, no anti-aliasing; sharp again when the mouse lets go.
    fast: bool,
}

pub struct Jobs {
    pub done: Receiver<Done>,
    tx: Sender<Done>,
    ctx: egui::Context,
    queue: Arc<Queue>,
    view: Arc<(Mutex<Option<ViewJob>>, Condvar)>,
    thumbs_dir: PathBuf,
    /// How far the running refresh is.
    pub progress: Arc<Progress>,
    /// How far reading the duplicate candidates is.
    pub dup_progress: Arc<Progress>,
    /// The shared metadata the watcher looks at; `None` = off.
    meta: Arc<Mutex<Option<MetaLog>>>,
    /// Signature last seen by the watcher; 0 makes it read again.
    meta_seen: Arc<AtomicU64>,
}

/// Eine stabile Prüfsumme (FNV-1a), für Cache-Dateinamen.
pub fn fnv(parts: &[&str]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for p in parts {
        for b in p.bytes().chain([0xff]) {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

impl Jobs {
    pub fn new(ctx: &egui::Context, thumbs_dir: PathBuf) -> Jobs {
        let (tx, done) = channel();
        let log = thumbs_dir.parent().map_or_else(|| thumbs_dir.clone(), Path::to_path_buf);
        let queue = Arc::new(Queue { jobs: Mutex::new(VecDeque::new()), cv: Condvar::new(), log });
        // four at a time: more only take turns on a NAS's network and slow each other down
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(2, 4);
        for _ in 0..threads {
            let (q, tx, ctx) = (queue.clone(), tx.clone(), ctx.clone());
            std::thread::spawn(move || thumb_worker(q, tx, ctx));
        }
        let view = Arc::new((Mutex::new(None), Condvar::new()));
        {
            let (v, tx, ctx) = (view.clone(), tx.clone(), ctx.clone());
            std::thread::spawn(move || view_worker(v, tx, ctx));
        }
        let _ = std::fs::create_dir_all(&thumbs_dir);
        let meta: Arc<Mutex<Option<MetaLog>>> = Arc::new(Mutex::new(None));
        let meta_seen = Arc::new(AtomicU64::new(0));
        {
            let (meta, seen, tx, ctx) = (meta.clone(), meta_seen.clone(), tx.clone(), ctx.clone());
            std::thread::Builder::new().name("meta".into()).spawn(move || meta_watcher(meta, seen, tx, ctx)).ok();
        }
        Jobs {
            done,
            tx,
            ctx: ctx.clone(),
            queue,
            view,
            thumbs_dir,
            progress: Arc::new(Progress::default()),
            dup_progress: Arc::new(Progress::default()),
            meta,
            meta_seen,
        }
    }

    /// Which shared metadata to watch (`None`: none).
    pub fn watch_meta(&self, log: Option<MetaLog>) {
        *self.meta.lock().unwrap_or_else(|e| e.into_inner()) = log;
        self.meta_seen.store(0, Ordering::Relaxed);
    }

    /// Reads the shared metadata again soon, even if nothing changed (new models came in).
    pub fn reread_meta(&self) {
        self.meta_seen.store(0, Ordering::Relaxed);
    }

    /// Liest die Bibliothek im Hintergrund neu ein (eigene Verbindung zum Index).
    pub fn refresh(&self, db: PathBuf, root: PathBuf, mode: GroupMode) {
        let (tx, ctx, progress) = (self.tx.clone(), self.ctx.clone(), self.progress.clone());
        progress.reset();
        std::thread::spawn(move || {
            let r = Library::open(&db, &root).and_then(|mut lib| lib.refresh_with(mode, &progress)).map_err(|e| match e {
                vault_core::Error::EmptyFolder => t!("Der Bibliotheksordner ist leer. Ist das Laufwerk verbunden?", "The library folder is empty. Is the drive connected?").to_string(),
                e => e.to_string(),
            });
            let _ = tx.send(Done::Refreshed(r));
            ctx.request_repaint();
        });
    }

    /// Vorschaubild für Modell `id`. `signature` ändert sich, wenn sich die Dateien ändern.
    /// Neuere Aufträge kommen zuerst dran (was gerade sichtbar wird).
    pub fn thumb(&self, id: i64, signature: &str, source: Source) {
        let cache = self.cache_path(signature);
        let mut q = self.queue.jobs.lock().unwrap_or_else(|e| e.into_inner());
        q.retain(|j| j.id != id); // also one waiting to be prepared ahead of time
        q.push_front(ThumbJob { id, cache, source, background: false });
        q.truncate(400);
        self.queue.cv.notify_one();
    }

    /// Where the preview with this signature is kept.
    pub fn cache_path(&self, signature: &str) -> PathBuf {
        self.thumbs_dir.join(format!("{:016x}.png", fnv(&[signature])))
    }

    /// Prepares a preview ahead of time, behind everything that is on screen.
    pub fn thumb_background(&self, id: i64, signature: &str, source: Source) {
        let cache = self.cache_path(signature);
        let mut q = self.queue.jobs.lock().unwrap_or_else(|e| e.into_inner());
        q.push_back(ThumbJob { id, cache, source, background: true });
        self.queue.cv.notify_one();
    }

    /// The duplicate groups in the background; `search`: first read the candidates in full
    /// (only those, each once until it changes) and tell the other devices through `journal`.
    pub fn duplicates(&self, db: PathBuf, root: PathBuf, journal: Option<MetaLog>, search: bool) {
        let (tx, ctx, progress) = (self.tx.clone(), self.ctx.clone(), self.dup_progress.clone());
        progress.reset();
        std::thread::spawn(move || {
            let r = Library::open(&db, &root)
                .and_then(|mut lib| {
                    lib.set_journal(journal);
                    if search {
                        lib.verify_duplicates(&progress)?;
                    }
                    lib.duplicates()
                })
                .map_err(|e| e.to_string());
            let _ = tx.send(Done::Dups(r));
            ctx.request_repaint();
        });
    }

    /// Vergisst wartende Vorschau-Aufträge (z. B. nach einem Filterwechsel).
    pub fn clear_thumb_queue(&self) {
        self.queue.jobs.lock().unwrap_or_else(|e| e.into_inner()).retain(|j| j.background);
    }

    /// Previews waiting to be prepared ahead of time.
    pub fn background_waiting(&self) -> usize {
        self.queue.jobs.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|j| j.background).count()
    }

    /// Previews on screen still waiting.
    pub fn foreground_waiting(&self) -> usize {
        self.queue.jobs.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|j| !j.background).count()
    }

    /// Forgets the previews waiting to be prepared ahead of time.
    pub fn clear_background(&self) {
        self.queue.jobs.lock().unwrap_or_else(|e| e.into_inner()).retain(|j| !j.background);
    }

    /// Löscht den Vorschau-Cache.
    pub fn clear_cache(&self) {
        self.queue.jobs.lock().unwrap_or_else(|e| e.into_inner()).clear();
        if let Ok(rd) = std::fs::read_dir(&self.thumbs_dir) {
            for e in rd.flatten() {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }

    /// Zeichnet das Modell für die 3D-Ansicht neu; nur der letzte Auftrag zählt.
    /// `elevation` None: the one that suits the model (flat parts from high above).
    /// `fast`: rough but quick, for turning with the mouse.
    pub fn view(&self, id: i64, files: Vec<PathBuf>, azimuth: f32, elevation: Option<f32>, size: u32, fast: bool) {
        let (m, cv) = &*self.view;
        *m.lock().unwrap_or_else(|e| e.into_inner()) = Some(ViewJob { id, files, azimuth, elevation, size, fast });
        cv.notify_one();
    }
}

/// Looks at the shared metadata every few seconds, off the UI thread (a NAS can be slow or
/// gone), and hands everything over when some device wrote to it.
fn meta_watcher(meta: Arc<Mutex<Option<MetaLog>>>, seen: Arc<AtomicU64>, tx: Sender<Done>, ctx: egui::Context) {
    loop {
        let log = meta.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if let Some(log) = log {
            let sig = log.signature();
            if sig != 0 && sig != seen.load(Ordering::Relaxed) {
                let (events, lock) = (log.read_all(), log.lock());
                seen.store(sig, Ordering::Relaxed);
                if tx.send(Done::Meta { events, lock }).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
        }
        // a forced re-read (0) comes quickly, otherwise every five seconds
        for _ in 0..10 {
            std::thread::sleep(Duration::from_millis(500));
            if seen.load(Ordering::Relaxed) == 0 {
                break;
            }
        }
    }
}

fn to_color_image(img: &image::RgbaImage) -> egui::ColorImage {
    egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw())
}

fn decode_small(bytes: &[u8]) -> Option<image::RgbaImage> {
    let img = image::load_from_memory(bytes).ok()?;
    let img = if img.width() > THUMB || img.height() > THUMB { img.thumbnail(THUMB, THUMB) } else { img };
    Some(img.to_rgba8())
}

/// Das eingebettete PNG eines FormPly-Designs: das erste vollständige PNG in der Datei.
pub fn formply_png(path: &Path) -> Option<Vec<u8>> {
    let b = std::fs::read(path).ok()?;
    let sig = [0x89u8, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let start = b.windows(8).position(|w| w == sig)?;
    let end = b[start..].windows(8).position(|w| w == b"IEND\xAE\x42\x60\x82")? + start + 8;
    Some(b[start..end].to_vec())
}

/// A line in `langsam.log` in the data folder: what held the window up, how long previews take.
pub fn note(data: &Path, line: &str) {
    let path = data.join("langsam.log");
    // shortcut: the log stops growing at 1 MB, delete it to start again
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > 1 << 20) {
        return;
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        use std::io::Write;
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let _ = writeln!(f, "{at} {line}");
    }
}

/// Renders the parts of a model for its tile; notes in the log how long reading (from the NAS,
/// say) and drawing took, so it shows which of the two is slow.
fn render_tile(files: &[PathBuf], log: &Path) -> Option<image::RgbaImage> {
    let start = std::time::Instant::now();
    let parts = vault_render::load_parts(files);
    let read = start.elapsed();
    let r = vault_render::render_parts(parts, &Style { size: THUMB, ..Style::default() })?;
    let drawn = start.elapsed() - read;
    let bytes: u64 = files.iter().filter_map(|f| std::fs::metadata(f).ok()).map(|m| m.len()).sum();
    note(log, &format!("Vorschau: {:.1} MB gelesen in {} ms, gezeichnet in {} ms ({})", bytes as f64 / 1e6, read.as_millis(), drawn.as_millis(), files[0].display()));
    image::RgbaImage::from_raw(r.width, r.height, r.rgba)
}

fn make_thumb(job: &ThumbJob, log: &Path) -> Option<image::RgbaImage> {
    if let Ok(b) = std::fs::read(&job.cache)
        && let Ok(img) = image::load_from_memory(&b)
    {
        return Some(img.to_rgba8());
    }
    let img = match &job.source {
        Source::Image(p) => decode_small(&std::fs::read(p).ok()?)?,
        Source::Bytes(b) => decode_small(b)?,
        Source::Formply(p) => decode_small(&formply_png(p)?)?,
        Source::Render(files) => render_tile(files, log)?,
    };
    let _ = img.save_with_format(&job.cache, image::ImageFormat::Png);
    Some(img)
}

fn thumb_worker(q: Arc<Queue>, tx: Sender<Done>, ctx: egui::Context) {
    loop {
        let job = {
            let mut jobs = q.jobs.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if let Some(j) = jobs.pop_front() {
                    break j;
                }
                jobs = q.cv.wait(jobs).unwrap_or_else(|e| e.into_inner());
            }
        };
        let done = if job.background {
            if !job.cache.exists() {
                let _ = std::panic::catch_unwind(|| make_thumb(&job, &q.log));
            }
            Done::Prepared
        } else {
            let image = std::panic::catch_unwind(|| make_thumb(&job, &q.log)).ok().flatten().map(|i| to_color_image(&i));
            Done::Thumb { id: job.id, image }
        };
        if tx.send(done).is_err() {
            return;
        }
        ctx.request_repaint();
    }
}

/// Ab so vielen Dreiecken wird beim Drehen ein grobes Abbild gezeichnet.
const COARSE_ABOVE: usize = 150_000;

/// One loaded model: the full mesh, a coarse one for dragging, the elevation that suits it.
struct Loaded {
    id: i64,
    fine: Arc<Prepared>,
    coarse: Arc<Prepared>,
    elevation: f32,
}

fn view_worker(slot: Arc<(Mutex<Option<ViewJob>>, Condvar)>, tx: Sender<Done>, ctx: egui::Context) {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let mut loaded: Option<Loaded> = None;
    // the number of the newest view asked for
    let latest = Arc::new(AtomicU64::new(0));
    loop {
        let job = {
            let (m, cv) = &*slot;
            let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if let Some(j) = g.take() {
                    break j;
                }
                g = cv.wait(g).unwrap_or_else(|e| e.into_inner());
            }
        };
        if loaded.as_ref().is_none_or(|l| l.id != job.id) {
            loaded = None; // one model at a time stays in memory
            let parts = vault_render::load_parts(&job.files);
            let n = parts.len();
            if n == 0 {
                continue;
            }
            let mesh = vault_render::plate(parts);
            let elevation = vault_render::suggested_elevation(&mesh, n);
            let fine = Arc::new(Prepared::new(&mesh));
            drop(mesh);
            let coarse = if fine.triangles() > COARSE_ABOVE { Arc::new(fine.simplified(180)) } else { fine.clone() };
            loaded = Some(Loaded { id: job.id, fine, coarse, elevation });
        }
        let Some(l) = &loaded else { continue };
        let seq = latest.fetch_add(1, Ordering::Relaxed) + 1;
        let elevation = job.elevation.unwrap_or(l.elevation);
        let style = Style { size: job.size, azimuth: job.azimuth, elevation, supersample: if job.fast { 1 } else { 2 }, threads, ..Style::default() };
        let render = {
            let (mesh, tx, ctx, latest) = (if job.fast { l.coarse.clone() } else { l.fine.clone() }, tx.clone(), ctx.clone(), latest.clone());
            move || {
                let img = vault_render::render_prepared(&mesh, &style);
                // a newer view asked for meanwhile wins: this one would turn the model back
                if latest.load(Ordering::Relaxed) != seq {
                    return;
                }
                let image = egui::ColorImage::from_rgba_unmultiplied([img.width as usize, img.height as usize], &img.rgba);
                let _ = tx.send(Done::View { id: job.id, image, elevation });
                ctx.request_repaint();
            }
        };
        if job.fast {
            render();
        } else {
            // the sharp picture takes a while: off this thread, so turning answers at once
            std::thread::spawn(render);
        }
    }
}
