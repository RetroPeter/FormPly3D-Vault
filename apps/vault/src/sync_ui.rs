//! Sync in the Vault: the settings and the window. Account, credential store and the
//! background worker that keeps the library folder in step (channel "vault", same accounts and
//! encryption as FormPly3D) come from formply-sync, shared with FormPly3D.

use formply_sync::session::{Account, App, Job, Phase, PinOffer, Status, Worker, read_settings, write_settings};
use formply_sync::{Keys, Scope};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use vault_core::Lock;

use crate::icons::{self, Icon};
use crate::style::{self, Btn};

/// What a button of the Sync window does: sign out, pause, or the window's main action (sync
/// now, join, unlock).
#[derive(Clone, Copy)]
enum Press {
    SignOut,
    Pause,
    Go,
}

const APP: App = App { name: "FormPly3D Vault", channel: "vault", scope: Scope::All, needs_channels: true };

/// What is kept between starts (never the password or the sync passphrase).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Settings {
    #[serde(flatten)]
    pub account: Account,
}

fn config_file() -> PathBuf {
    crate::prefs::Dirs::get().config.join("sync.json")
}

impl Settings {
    pub fn load() -> Settings {
        let mut s: Settings = read_settings(&config_file()).unwrap_or_default();
        if s.account.device.is_empty() {
            s.account.device = formply_sync::session::computer_name();
        }
        s.account.load_token(APP);
        s
    }

    pub fn save(&self) {
        let _ = write_settings(&config_file(), &Settings { account: self.account.for_disk(APP) });
    }
}

/// The metadata of a library, locked with the sync passphrase (see [`vault_core::Seal`]).
#[derive(Debug)]
pub struct MetaSeal(pub Keys);

/// What the sealed metadata lines are bound to (none can be moved into an item's metadata).
const META_ID: &str = "vault-library-meta";

impl vault_core::Seal for MetaSeal {
    fn seal(&self, plain: &[u8]) -> std::io::Result<String> {
        self.0.encrypt_meta(META_ID, plain).map_err(std::io::Error::other)
    }
    fn open(&self, sealed: &str) -> Option<Vec<u8>> {
        self.0.decrypt_meta(META_ID, sealed).ok()
    }
}

pub struct SyncPanel {
    pub settings: Settings,
    password: String,
    passphrase: String,
    pub status: Arc<Mutex<Status>>,
    worker: Option<Worker>,
    /// Looks who answers at the address, before the form asks for the account.
    look: Option<Worker>,
    /// The passphrase could be kept in the credential store.
    vault_ok: bool,
    /// The library folder the worker keeps in step.
    folder: Option<PathBuf>,
    /// The library lies on a network drive: its files are already shared, only the metadata
    /// travels (through the folder itself), so no files go to the server.
    network: bool,
    /// The keys from the checked passphrase: they lock the shared metadata.
    keys: Option<Keys>,
    /// Whether the library's shared metadata is locked, and to whom (set by the window).
    pub meta_lock: Lock,
}

impl SyncPanel {
    pub fn new() -> SyncPanel {
        SyncPanel {
            settings: Settings::load(),
            password: String::new(),
            passphrase: String::new(),
            status: Arc::new(Mutex::new(Status::new(t!("Nicht verbunden", "Not connected")))),
            folder: None,
            worker: None,
            look: None,
            vault_ok: false,
            network: false,
            keys: None,
            meta_lock: Lock::Open,
        }
    }

    /// The keys that lock the shared metadata, once the passphrase was checked.
    pub fn meta_keys(&self) -> Option<&Keys> {
        self.keys.as_ref()
    }

    fn set(&self, phase: Phase, msg: &str) {
        if let Ok(mut s) = self.status.lock() {
            s.set(phase, msg);
        }
    }

    /// Follows where the library lies. On a network drive the files are not synced.
    pub fn set_network(&mut self, network: bool) {
        if self.network == network {
            return;
        }
        self.network = network;
        if network {
            self.worker = None;
            self.set(Phase::Off, t!("Netzlaufwerk: Dateien bleiben auf dem NAS", "Network drive: the files stay on the NAS"));
        } else {
            self.set(Phase::Off, t!("Nicht verbunden", "Not connected"));
        }
    }

    /// Signed in to a sync server (the files may still be paused).
    pub fn signed_in(&self) -> bool {
        self.settings.account.token.is_some()
    }

    /// Resumes sync at start when this device is signed in and its passphrase was kept (for
    /// a NAS library: checks the account and unlocks the metadata).
    pub fn resume(&mut self, folder: Option<PathBuf>) {
        if self.settings.account.token.is_none() || !self.settings.account.remember {
            return;
        }
        let Some(folder) = folder else { return };
        self.folder = Some(folder);
        if let Some(p) = self.settings.account.kept_passphrase() {
            self.passphrase = p;
            self.start(false);
        }
    }

    pub fn phase(&self) -> Phase {
        self.status.lock().map(|s| s.phase).unwrap_or(Phase::Error)
    }

    /// Sync is set up and its worker still runs (a failed sign-in ends it).
    pub fn running(&self) -> bool {
        self.worker.as_ref().is_some_and(Worker::running)
    }

    /// Follows a new library folder: a running sync restarts there.
    pub fn set_folder(&mut self, folder: Option<PathBuf>) {
        if self.folder == folder {
            return;
        }
        let was = self.running();
        self.folder = folder;
        if was && self.folder.is_some() && !self.passphrase.is_empty() {
            self.start(true);
        } else if self.folder.is_none() {
            self.worker = None;
        }
    }

    /// Asks for a sync run now (after saving, say).
    pub fn sync_now(&self) {
        if let Some(w) = &self.worker {
            w.sync_now();
        }
    }

    /// Takes "the folder changed" once, and keeps the found address, a new token, salt and the checked keys.
    pub fn take_changed(&mut self) -> bool {
        let (changed, server, token, salt, keys) = match self.status.lock() {
            Ok(mut s) => (std::mem::take(&mut s.changed), s.server.take(), s.token.take(), s.salt.take(), s.keys.take()),
            Err(_) => (false, None, None, None, None),
        };
        if let Some(server) = server {
            self.settings.account.found_at(server);
            self.settings.save();
        }
        if let Some(t) = token {
            self.settings.account.token = Some(t);
            self.password.clear(); // signed in: the token replaces it
            self.settings.save();
        }
        if let Some(salt) = salt.filter(|s| *s != self.settings.account.salt) {
            self.settings.account.salt = salt;
            self.settings.save();
        }
        if keys.is_some() {
            self.keys = keys;
        }
        changed
    }

    /// `asked`: the user started it (a missing library folder is then made).
    fn start(&mut self, asked: bool) {
        let Some(folder) = self.folder.clone() else {
            self.set(Phase::Error, t!("Zuerst einen Bibliotheksordner wählen", "Choose a library folder first"));
            return;
        };
        self.vault_ok = self.settings.account.keep_passphrase(&self.passphrase);
        let job = Job {
            app: APP,
            account: self.settings.account.clone(),
            // kept in the form until the sign-in worked, so a trusted certificate can follow
            password: self.password.clone(),
            passphrase: self.passphrase.clone(),
            // a NAS library only checks account and passphrase: no file goes to the server
            folder: (!self.network).then_some(folder),
            create_folder: asked,
        };
        self.worker = None; // the old one stops
        self.worker = Some(Worker::start(job, self.status.clone(), crate::i18n::english));
        self.settings.save();
    }

    /// How long the server keeps deleted files of the Vault, while sync runs (days).
    pub fn trash_days(&self) -> Option<i64> {
        self.running().then(|| self.status.lock().ok()?.trash_days).flatten()
    }

    /// Files and bytes of the Vault on the server, after the last run.
    fn files_on_server(&self) -> Option<(u64, u64)> {
        let u = self.status.lock().ok()?.usage.clone()?;
        Some((u.channel_items? as u64, u.channel_bytes? as u64))
    }

    /// The next step of the form: look at the address, or sign in and sync.
    fn go(&mut self) {
        if !self.asks_address() {
            return self.start(true);
        }
        let a = &self.settings.account;
        self.look = Some(Worker::look(APP, &a.server, &a.pin, self.status.clone(), crate::i18n::english));
    }

    fn looking(&self) -> bool {
        self.look.as_ref().is_some_and(Worker::running)
    }

    fn asks_address(&self) -> bool {
        let signed_in = self.settings.account.token.is_some();
        self.status.lock().is_ok_and(|s| s.asks_address(signed_in))
    }

    /// The rows for the server and its fingerprint: locked while a sign-in belongs to them.
    fn address_rows(&mut self, ui: &mut egui::Ui) {
        let account = &mut self.settings.account;
        let open = account.token.is_none() || self.status.lock().is_ok_and(|s| s.foreign);
        ui.label("Server");
        let server = ui.add_enabled(open, egui::TextEdit::singleline(&mut account.server).hint_text("nas.local:9090").desired_width(260.0));
        ui.end_row();
        ui.label(t!("Fingerabdruck", "Fingerprint"));
        let pin = ui.add_enabled(open, egui::TextEdit::singleline(&mut account.pin).hint_text(t!("sha256:… (bei eigenem Zertifikat)", "sha256:… (for a self-signed certificate)")).desired_width(260.0));
        ui.end_row();
        if (server.changed() || pin.changed())
            && let Ok(mut s) = self.status.lock()
        {
            s.address_changed();
        }
    }

    /// The form's first step: only the address, until a FormPly3D Sync server answers there.
    fn address_form(&mut self, ui: &mut egui::Ui) {
        ui.add_enabled_ui(!self.looking(), |ui| {
            egui::Grid::new("sync-form").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| self.address_rows(ui));
            ui.add_space(6.0);
            let next = Btn::main(t!("Weiter", "Next"), !self.settings.account.server.trim().is_empty(), Press::Go);
            let sign_out = Btn::plain(t!("Abmelden", "Sign out"), Press::SignOut);
            let buttons: &[Btn<Press>] = if self.settings.account.token.is_some() { &[sign_out, next] } else { &[next] };
            match style::centered_buttons(ui, buttons) {
                Some(Press::Go) => self.go(),
                Some(_) => self.sign_out(),
                None => {}
            }
        });
    }

    fn sign_out(&mut self) {
        self.worker = None;
        self.settings.account.sign_out(APP);
        self.passphrase.clear();
        self.keys = None;
        self.settings.save();
        if let Ok(mut s) = self.status.lock() {
            s.address_changed();
        }
        self.set(Phase::Off, t!("Abgemeldet", "Signed out"));
    }

    /// The panel (a window over the view).
    /// The Sync window while `open`; its close button clears `open`.
    pub fn show(&mut self, ctx: &egui::Context, open: &mut bool) {
        if !*open {
            return;
        }
        egui::Window::new(t!("Sync", "Sync")).open(open).collapsible(false).resizable(false).default_width(420.0).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.set_width(420.0);
            if self.worker.as_ref().is_some_and(|w| !w.running()) {
                self.worker = None; // ended (sign-in failed): show the form again
            }
            if self.network {
                self.network_info(ui);
                return;
            }
            let (phase, message) = self.status.lock().map(|s| (s.phase, s.message.clone())).unwrap_or((Phase::Error, String::new()));
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(12.0, 18.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 5.0, phase_color(phase));
                ui.add(egui::Label::new(egui::RichText::new(&message).strong()).wrap());
            });
            ui.add_space(4.0);
            let offer = self.status.lock().ok().and_then(|s| s.offer.clone());
            if let Some(offer) = offer.filter(|_| !self.running()) {
                self.pin_offer(ui, &offer);
                ui.separator();
            }
            if self.running() {
                style::dim(ui, format!("{} @ {}", self.settings.account.user, self.settings.account.server));
                if let Some(f) = &self.folder {
                    style::dim(ui, tf!("Bibliothek: {}", "Library: {}", f.display()));
                }
                if let Some((n, b)) = self.files_on_server() {
                    style::dim(ui, tf!("Auf dem Server: {n} Dateien, {}", "On the server: {n} files, {}", crate::app::size_text(b)));
                }
                if self.settings.account.remember && !self.vault_ok {
                    ui.label(egui::RichText::new(t!("Hinweis: Die Passphrase konnte nicht im Schlüsselbund gespeichert werden. Nach einem Neustart fragt die App erneut.", "Note: the passphrase could not be stored in the keychain. After a restart the app asks again.")).size(11.5).color(style::pal().text_dim));
                }
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);
                match style::centered_buttons(ui, &[Btn::plain(t!("Abmelden", "Sign out"), Press::SignOut), Btn::plain(t!("Pausieren", "Pause"), Press::Pause), Btn::main(t!("Jetzt abgleichen", "Sync now"), true, Press::Go)]) {
                    Some(Press::SignOut) => self.sign_out(),
                    Some(Press::Pause) => {
                        self.worker = None;
                        self.set(Phase::Off, t!("Pausiert", "Paused"));
                    }
                    Some(Press::Go) => self.sync_now(),
                    None => {}
                }
                if let Some((gone, tracked)) = self.status.lock().ok().and_then(|s| s.mass_delete) {
                    ui.separator();
                    self.mass_delete(ui, gone, tracked);
                }
                ui.separator();
                egui::ScrollArea::vertical().max_height(200.0).stick_to_bottom(true).show(ui, |ui| {
                    if let Ok(s) = self.status.lock() {
                        for l in &s.log {
                            ui.label(egui::RichText::new(l).size(12.0));
                        }
                    }
                });
                return;
            }
            if self.asks_address() {
                return self.address_form(ui);
            }
            let signed_in = self.settings.account.token.is_some();
            self.account_form(ui, signed_in, true);
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(t!(
                    "Abgeglichen wird die ganze Bibliothek: 3D-Dateien, Fotos, Anleitungen und Archive. Sie liegt auf dem Server getrennt von den FormPly-3D-Designs, mit demselben Konto und derselben Sync-Passphrase. Gelöschte Dateien bleiben eine Weile im Papierkorb des Servers.\n\nAlles wird auf diesem Gerät verschlüsselt. Ohne die Sync-Passphrase kann es niemand lesen, auch nicht der Server. Bewahre sie gut auf.",
                    "The whole library is synced: 3D files, photos, instructions and archives. On the server it is kept apart from the FormPly3D designs, with the same account and sync passphrase. Deleted files stay in the server's trash for a while.\n\nEverything is encrypted on this device. Without the sync passphrase nobody can read it, not even the server. Keep it safe."
                ))
                    .size(11.5)
                    .color(style::pal().text_dim),
            );
            ui.add_space(6.0);
            {
                let ready = self.folder.is_some() && !self.settings.account.server.trim().is_empty() && !self.settings.account.user.trim().is_empty() && !self.passphrase.is_empty() && (signed_in || !self.password.is_empty());
                let label = if signed_in { t!("Entsperren und abgleichen", "Unlock and sync") } else { t!("Verbinden", "Join") };
                let buttons: &[Btn<Press>] = if signed_in { &[Btn::plain(t!("Abmelden", "Sign out"), Press::SignOut), Btn::main(label, ready, Press::Go)] } else { &[Btn::main(label, ready, Press::Go)] };
                match style::centered_buttons(ui, buttons) {
                    Some(Press::Go) => self.start(true),
                    Some(_) => self.sign_out(),
                    None => {}
                }
            }
        });
    }

    /// The library lies on a network drive: what is shared, and how. Signing in is optional:
    /// it checks account and passphrase, shows this computer on the server and locks the metadata.
    fn network_info(&mut self, ui: &mut egui::Ui) {
        let (phase, message) = self.status.lock().map(|s| (s.phase, s.message.clone())).unwrap_or((Phase::Error, String::new()));
        ui.horizontal_top(|ui| {
            let (r, _) = ui.allocate_exact_size(egui::vec2(12.0, 18.0), egui::Sense::hover());
            ui.painter().circle_filled(r.center(), 5.0, if phase == Phase::Off { style::pal().accent } else { phase_color(phase) });
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(t!("Bibliothek auf einem Netzlaufwerk", "Library on a network drive")).strong());
                if phase != Phase::Off {
                    ui.add(egui::Label::new(egui::RichText::new(&message).size(12.5)).wrap());
                }
            });
        });
        if let Some(f) = &self.folder {
            style::dim(ui, f.display().to_string());
        }
        ui.add_space(6.0);
        note(
            ui,
            t!(
                "Die Dateien liegen schon zentral im Netzwerk, und jeder Rechner öffnet denselben Ordner. Deshalb lädt der Vault sie nicht auf den Sync-Server.\n\nTags, Notizen, Favoriten, Titelbilder und aufgeteilte Ordner teilen sich alle Rechner über den versteckten Ordner „.formply-vault“ in der Bibliothek.",
                "The files already lie in one place on the network, and every computer opens the same folder. So the Vault does not upload them to the sync server.\n\nTags, notes, favourites, covers and split folders are shared by every computer through the hidden “.formply-vault” folder in the library."
            ),
            style::pal().text,
        );
        ui.add_space(6.0);
        match self.meta_lock {
            Lock::Locked => note(
                ui,
                t!(
                    "Die Metadaten dieser Bibliothek sind verschlüsselt. Melde dich mit deiner Sync-Passphrase an, um Tags und Notizen zu sehen und zu ändern.",
                    "The metadata of this library is encrypted. Sign in with your sync passphrase to see and change tags and notes."
                ),
                style::pal().accent,
            ),
            Lock::WrongKey => note(
                ui,
                t!(
                    "Die Metadaten dieser Bibliothek sind mit einer anderen Sync-Passphrase verschlüsselt. Melde dich mit dem Konto an, das die anderen Rechner nutzen.",
                    "The metadata of this library is encrypted with another sync passphrase. Sign in with the account the other computers use."
                ),
                style::pal().accent,
            ),
            Lock::Open | Lock::Unlocked => {}
        }
        let signed_in = self.signed_in();
        if signed_in && self.keys.is_some() {
            style::dim(ui, format!("{} @ {}", self.settings.account.user, self.settings.account.server));
            if self.meta_lock == Lock::Unlocked {
                style::dim(ui, t!("Metadaten verschlüsselt mit der Sync-Passphrase", "Metadata encrypted with the sync passphrase"));
            }
            if let Some((n, b)) = self.files_on_server().filter(|(n, _)| *n > 0) {
                note(
                    ui,
                    tf!(
                        "Auf dem Server liegen noch {n} Vault-Dateien ({}) aus einem früheren Abgleich. Sie werden hier nicht gebraucht und lassen sich in der Weboberfläche des Servers leeren.",
                        "{n} Vault files ({}) from an earlier sync are still on the server. They are not needed here and can be emptied in the server's web interface.",
                        crate::app::size_text(b)
                    ),
                    style::pal().text_dim,
                );
            }
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);
            if style::centered_buttons(ui, &[Btn::plain(t!("Abmelden", "Sign out"), ())]).is_some() {
                self.sign_out();
                self.set_network(false);
                self.set_network(true);
            }
            return;
        }
        ui.separator();
        ui.label(egui::RichText::new(t!("Am Sync-Server anmelden (freiwillig)", "Sign in to the sync server (optional)")).strong());
        note(
            ui,
            t!(
                "Prüft Konto und Sync-Passphrase, zeigt diesen Rechner in der Weboberfläche des Servers und verschlüsselt Tags, Notizen und die übrigen Angaben des Vault mit der Passphrase. Verschlüsselt werden nur diese Metadaten: Die Dateien auf dem NAS bleiben unverändert und für jeden lesbar, der Zugriff auf die Freigabe hat. Wer zugreifen darf, legst du auf dem NAS fest.\n\nOhne die Sync-Passphrase lassen sich die verschlüsselten Tags und Notizen nicht wiederherstellen. Alle Rechner brauchen dieselbe.",
                "Checks account and sync passphrase, shows this computer in the server's web interface and encrypts tags, notes and the Vault's other details with the passphrase. Only this metadata is encrypted: the files on the NAS stay as they are and readable by anyone with access to the share. Who may access it is set on the NAS.\n\nWithout the sync passphrase the encrypted tags and notes cannot be recovered. Every computer needs the same one."
            ),
            style::pal().text_dim,
        );
        ui.add_space(4.0);
        let offer = self.status.lock().ok().and_then(|s| s.offer.clone());
        if let Some(offer) = offer.filter(|_| !self.running()) {
            self.pin_offer(ui, &offer);
            ui.separator();
        }
        if self.asks_address() {
            return self.address_form(ui);
        }
        self.account_form(ui, signed_in, false);
        ui.add_space(6.0);
        let busy = self.running();
        let ready = !busy && !self.settings.account.server.trim().is_empty() && !self.settings.account.user.trim().is_empty() && !self.passphrase.is_empty() && (signed_in || !self.password.is_empty());
        let label = if signed_in { t!("Entsperren", "Unlock") } else { t!("Anmelden und prüfen", "Sign in and check") };
        let buttons: &[Btn<Press>] = if signed_in { &[Btn::plain(t!("Abmelden", "Sign out"), Press::SignOut), Btn::main(label, ready, Press::Go)] } else { &[Btn::main(label, ready, Press::Go)] };
        match style::centered_buttons(ui, buttons) {
            Some(Press::Go) => self.start(true),
            Some(_) => {
                self.sign_out();
                self.set_network(false);
                self.set_network(true);
            }
            None => {}
        }
        if busy {
            ui.vertical_centered(|ui| ui.add(egui::Spinner::new().size(14.0).color(style::pal().accent)));
        }
    }

    /// Server, account, device and passphrase; `library`: with the library folder.
    fn account_form(&mut self, ui: &mut egui::Ui, signed_in: bool, library: bool) {
        egui::Grid::new("sync-form").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
            self.address_rows(ui);
            ui.label(t!("Benutzer", "User"));
            ui.add_enabled(!signed_in, egui::TextEdit::singleline(&mut self.settings.account.user).desired_width(260.0));
            ui.end_row();
            if !signed_in {
                ui.label(t!("Passwort", "Password"));
                ui.add(egui::TextEdit::singleline(&mut self.password).password(true).desired_width(260.0));
                ui.end_row();
                ui.label(t!("Gerätename", "Device name"));
                ui.add(egui::TextEdit::singleline(&mut self.settings.account.device).desired_width(260.0));
                ui.end_row();
            }
            ui.label(t!("Sync-Passphrase", "Sync passphrase"));
            ui.add(egui::TextEdit::singleline(&mut self.passphrase).password(true).hint_text(t!("auf allen Geräten gleich", "the same on every device")).desired_width(260.0));
            ui.end_row();
            if library {
                ui.label(t!("Bibliothek", "Library"));
                style::dim(ui, self.folder.as_ref().map_or_else(|| t!("noch kein Ordner gewählt", "no folder chosen yet").to_string(), |f| f.display().to_string()));
                ui.end_row();
            }
        });
        ui.checkbox(&mut self.settings.account.remember, t!("Sync-Passphrase auf diesem Gerät sicher merken", "Remember the sync passphrase safely on this device"));
    }

    /// Shows the fingerprint of an untrusted certificate and lets the user trust it.
    fn pin_offer(&mut self, ui: &mut egui::Ui, offer: &PinOffer) {
        egui::Frame::NONE.fill(style::pal().accent_soft).corner_radius(8.0).inner_margin(10.0).show(ui, |ui| {
            let title = if offer.changed { t!("Der Server zeigt ein anderes Zertifikat", "The server shows a different certificate") } else { t!("Diesem Server noch nicht vertraut", "This server is not trusted yet") };
            ui.label(egui::RichText::new(title).strong());
            ui.add_space(4.0);
            let text = if offer.changed {
                t!(
                    "Das kommt vor, wenn das Zertifikat auf dem Server neu erstellt wurde. Es kann aber auch heißen, dass sich jemand dazwischen geschaltet hat. Vergleiche den Fingerabdruck mit der Statusseite des Servers (Übersicht, Karte „In der App verbinden“):",
                    "This happens when the certificate on the server was created anew. It can also mean that someone sits in between. Compare the fingerprint with the server's status page (Overview, card “Connect the app”):"
                )
            } else {
                t!(
                    "Der Server nutzt ein eigenes Zertifikat. Vergleiche diesen Fingerabdruck mit der Statusseite des Servers (Übersicht, Karte „In der App verbinden“):",
                    "The server uses its own certificate. Compare this fingerprint with the server's status page (Overview, card “Connect the app”):"
                )
            };
            ui.label(egui::RichText::new(text).size(12.5));
            ui.add_space(4.0);
            ui.add(egui::Label::new(egui::RichText::new(offer.grouped()).monospace().size(12.0)).wrap());
            ui.add_space(6.0);
            match style::centered_buttons(ui, &[Btn::plain(t!("Abbrechen", "Cancel"), false), Btn::main(t!("Stimmt überein: vertrauen und verbinden", "It matches: trust and connect"), true, true)]) {
                Some(false) => self.clear_offer(),
                Some(true) => {
                    self.settings.account.pin = offer.pin.clone();
                    self.clear_offer();
                    self.go();
                }
                None => {}
            }
        });
    }

    /// Most of the synced files are gone from the library: delete them everywhere, or not.
    fn mass_delete(&mut self, ui: &mut egui::Ui, gone: usize, tracked: usize) {
        egui::Frame::NONE.fill(style::pal().accent_soft).corner_radius(8.0).inner_margin(10.0).show(ui, |ui| {
            ui.label(egui::RichText::new(tf!("{gone} von {tracked} Dateien fehlen in der Bibliothek", "{gone} of {tracked} files are missing from the library")).strong());
            ui.add_space(4.0);
            note(
                ui,
                t!(
                    "Wurden sie mit Absicht gelöscht? Dann verschwinden sie auch auf dem Server und auf allen anderen Geräten. Sonst holt der Vault sie vom Server zurück.",
                    "Were they deleted on purpose? Then they also go from the server and every other device. Otherwise the Vault brings them back from the server."
                ),
                style::pal().text,
            );
            ui.add_space(6.0);
            let Some(w) = &self.worker else { return };
            match style::centered_buttons(ui, &[Btn::plain(t!("Trotzdem löschen", "Delete anyway"), false), Btn::main(t!("Vom Server zurückholen", "Bring back from the server"), true, true)]) {
                // brought back, or deleted all the same
                Some(false) => w.delete_many(),
                Some(true) => w.restore_gone(),
                None => {}
            }
        });
    }

    fn clear_offer(&mut self) {
        if let Ok(mut s) = self.status.lock() {
            s.offer = None;
        }
    }

    /// The cloud button for the top bar, with a dot for the state.
    /// The toolbar's cloud: its colour tells the sync's state; true when clicked.
    pub fn button(&mut self, ui: &mut egui::Ui, open: bool) -> bool {
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::click());
        if open {
            ui.painter().rect_filled(rect, 10.0, style::pal().accent_soft);
        } else if resp.hovered() {
            ui.painter().rect_filled(rect, 10.0, style::pal().panel_soft);
        }
        icons::draw(ui.painter(), rect.shrink(6.0), Icon::Cloud, if open { icons::State::Active } else { icons::State::Normal });
        let phase = self.phase();
        if phase != Phase::Off {
            ui.painter().circle_filled(rect.right_bottom() - egui::vec2(9.0, 9.0), 4.0, phase_color(phase));
        }
        let msg = self.status.lock().map(|s| s.message.clone()).unwrap_or_default();
        resp.on_hover_text(tf!("Sync: {msg}", "Sync: {msg}")).clicked()
    }
}

fn phase_color(p: Phase) -> egui::Color32 {
    match p {
        Phase::Off => style::pal().line,
        Phase::Connecting | Phase::Syncing => egui::Color32::from_rgb(0xE0, 0x9A, 0x1F),
        Phase::Ok => style::pal().ok,
        Phase::Error => style::pal().accent,
    }
}

/// A wrapped paragraph in a small size.
fn note(ui: &mut egui::Ui, text: impl Into<String>, color: egui::Color32) {
    ui.add(egui::Label::new(egui::RichText::new(text.into()).size(12.0).color(color)).wrap());
}
