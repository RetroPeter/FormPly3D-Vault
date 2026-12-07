//! FormPly3D Vault: die Bibliothek für 3D-Druck-Dateien.
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

#[macro_use]
mod i18n;
mod app;
mod icons;
mod jobs;
mod prefs;
mod programs;
mod style;
mod sync_ui;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

fn icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(include_bytes!("../assets/icon-256.png")).ok()?.to_rgba8();
    Some(egui::IconData { width: img.width(), height: img.height(), rgba: img.into_raw() })
}

/// Schreibt Abstürze in `absturz.log` im Datenordner, damit sie sich nachvollziehen lassen.
fn crash_log() {
    let path = prefs::Dirs::get().data.join("absturz.log");
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = std::fs::create_dir_all(path.parent().unwrap_or(std::path::Path::new(".")));
        let bt = std::backtrace::Backtrace::force_capture();
        let line = format!("FormPly3D Vault {}: {info}\n{bt}\n\n", env!("CARGO_PKG_VERSION"));
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            use std::io::Write;
            let _ = f.write_all(line.as_bytes());
        }
        default(info);
    }));
}

/// Port, an dem eine laufende Vault-Instanz auf einen zweiten Start lauscht.
const INSTANCE_PORT: u16 = 47391;

/// Läuft der Vault schon? Dann wird das vorhandene Fenster geweckt und `None` geliefert.
/// Sonst lauscht diese Instanz und setzt das Flag, wenn ein zweiter Start kommt.
fn single_instance() -> Option<Arc<AtomicBool>> {
    use std::net::{TcpListener, TcpStream};
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], INSTANCE_PORT));
    if TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(300)).is_ok() {
        return None;
    }
    let wake = Arc::new(AtomicBool::new(false));
    if let Ok(listener) = TcpListener::bind(addr) {
        let flag = wake.clone();
        std::thread::spawn(move || {
            for c in listener.incoming().flatten() {
                drop(c);
                flag.store(true, Ordering::Relaxed);
                if let Some(ctx) = CTX.get() {
                    ctx.request_repaint();
                }
            }
        });
    }
    Some(wake)
}

static CTX: std::sync::OnceLock<egui::Context> = std::sync::OnceLock::new();

fn main() -> eframe::Result<()> {
    let Some(wake) = single_instance() else { return Ok(()) };
    crash_log();
    let mut viewport = egui::ViewportBuilder::default().with_title("FormPly3D Vault").with_inner_size([1400.0, 880.0]).with_min_inner_size([960.0, 600.0]).with_app_id("formply3d-vault").with_maximized(true);
    if let Some(i) = icon() {
        viewport = viewport.with_icon(i);
    }
    let options = eframe::NativeOptions { viewport, renderer: eframe::Renderer::Glow, ..Default::default() };
    let r = eframe::run_native("FormPly3D Vault", options, Box::new(move |cc| {
        let _ = CTX.set(cc.egui_ctx.clone());
        Ok(Box::new(app::VaultApp::new(cc, wake)))
    }));
    if let Err(e) = &r {
        // usually: no OpenGL 3 driver (remote desktop, virtual machine without graphics)
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("FormPly3D Vault")
            .set_description(format!("FormPly3D Vault konnte nicht starten:\n\n{e}\n\nBitte den Grafiktreiber aktualisieren (OpenGL 3.3 wird benötigt)."))
            .show();
    }
    r
}
