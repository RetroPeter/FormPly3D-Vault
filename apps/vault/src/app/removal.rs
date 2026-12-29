//! Taking files away: duplicates and whole models. Where they go depends on where the library
//! lies ([`Removal`]); the views only ask it for words and for the removing itself.

use super::{DupJob, VaultApp, size_text};
use crate::icons::{self, Icon};
use crate::programs;
use crate::style::{self, Btn};
use egui::{RichText, Stroke};
use std::collections::BTreeSet;
use std::path::PathBuf;
use vault_core::FileRow;

/// The file of a duplicate group that most likely is the original: no "Kopie"/"copy"/"(1)"
/// in its name, then the shortest name, then the shortest path.
fn original_of(g: &[FileRow]) -> String {
    let copyish = |n: &str| {
        let n = n.to_lowercase();
        n.contains("kopie") || n.contains("copy") || n.contains("(1)") || n.contains("(2)")
    };
    g.iter().min_by_key(|f| (copyish(f.file_name()), f.file_name().len(), f.rel.len(), f.rel.clone())).map(|f| f.rel.clone()).unwrap_or_default()
}

/// Where removed files go.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Removal {
    /// Into the system's recycle bin (Windows) / trash (macOS), to be restored from there.
    RecycleBin,
    /// For good: a network drive has no system recycle bin (asking for one would delete
    /// anyway, without saying so).
    Permanent,
}

impl Removal {
    pub(super) fn for_library(network: bool) -> Removal {
        if network { Removal::Permanent } else { Removal::RecycleBin }
    }

    pub(super) fn remove(self, paths: &[PathBuf]) -> Result<(), String> {
        match self {
            Removal::RecycleBin => trash::delete_all(paths).map_err(|e| e.to_string()),
            // every file is tried; a locked or missing one does not stop the rest
            Removal::Permanent => {
                let failed: Vec<String> = paths.iter().filter_map(|p| std::fs::remove_file(p).err().map(|e| format!("{}: {e}", p.display()))).collect();
                if failed.is_empty() { Ok(()) } else { Err(failed.join("; ")) }
            }
        }
    }

    fn duplicates_intro(self) -> &'static str {
        match self {
            Removal::RecycleBin => t!(
                "3D- und Druckdateien mit genau gleichem Inhalt, die größten zuerst. Hake an, was weg kann: Es kommt in den Papierkorb und lässt sich dort wiederherstellen.",
                "3D and print files with exactly the same content, biggest first. Tick what can go: it moves to the recycle bin and can be restored from there."
            ),
            Removal::Permanent => t!(
                "3D- und Druckdateien mit genau gleichem Inhalt, die größten zuerst. Hake an, was weg kann: Es wird auf dem Netzlaufwerk gelöscht. Netzlaufwerke haben keinen Papierkorb.",
                "3D and print files with exactly the same content, biggest first. Tick what can go: it is deleted on the network drive. Network drives have no recycle bin."
            ),
        }
    }

    fn duplicates_button(self, n: usize, bytes: u64) -> String {
        match self {
            Removal::RecycleBin => tf!("{n} in den Papierkorb ({})", "{n} to the recycle bin ({})", size_text(bytes)),
            Removal::Permanent => tf!("{n} löschen ({})", "Delete {n} ({})", size_text(bytes)),
        }
    }

    pub(super) fn tick_tip(self) -> &'static str {
        match self {
            Removal::RecycleBin => t!("In den Papierkorb", "To the recycle bin"),
            Removal::Permanent => t!("Löschen", "Delete"),
        }
    }

    pub(super) fn model_tip(self) -> &'static str {
        match self {
            Removal::RecycleBin => t!("Modell in den Papierkorb", "Model to the recycle bin"),
            Removal::Permanent => t!("Modell löschen", "Delete model"),
        }
    }

    fn files_text(self, n: usize, bytes: u64) -> String {
        let size = size_text(bytes);
        match (self, n == 1) {
            (Removal::RecycleBin, true) => tf!(
                "1 Datei ({size}) wird in den Papierkorb verschoben. Dort kannst du sie wiederherstellen.",
                "1 file ({size}) is moved to the recycle bin. You can restore it from there."
            ),
            (Removal::RecycleBin, false) => tf!(
                "{n} Dateien ({size}) werden in den Papierkorb verschoben. Dort kannst du sie wiederherstellen.",
                "{n} files ({size}) are moved to the recycle bin. You can restore them from there."
            ),
            (Removal::Permanent, true) => {
                tf!("1 Datei ({size}) wird auf dem Netzlaufwerk endgültig gelöscht.", "1 file ({size}) is deleted for good on the network drive.")
            }
            (Removal::Permanent, false) => {
                tf!("{n} Dateien ({size}) werden auf dem Netzlaufwerk endgültig gelöscht.", "{n} files ({size}) are deleted for good on the network drive.")
            }
        }
    }

    fn model_text(self, name: &str, n: usize, bytes: u64) -> String {
        let size = size_text(bytes);
        let files = if n == 1 { t!("1 Datei", "1 file").to_string() } else { tf!("{n} Dateien", "{n} files") };
        match self {
            Removal::RecycleBin => tf!(
                "„{name}“ mit {files} ({size}) wird in den Papierkorb verschoben. Dort kannst du es wiederherstellen.",
                "“{name}” with {files} ({size}) is moved to the recycle bin. You can restore it from there."
            ),
            Removal::Permanent => tf!(
                "„{name}“ mit {files} ({size}) wird auf dem Netzlaufwerk endgültig gelöscht.",
                "“{name}” with {files} ({size}) is deleted for good on the network drive."
            ),
        }
    }

    /// "“Dragon” moved to the recycle bin" / "… deleted".
    fn done(self, what: &str) -> String {
        match self {
            Removal::RecycleBin => tf!("{what} in den Papierkorb verschoben", "Moved {what} to the recycle bin"),
            Removal::Permanent => tf!("{what} gelöscht", "Deleted {what}"),
        }
    }

    /// The body of the "really?" question; `Some(true)` = yes, `Some(false)` = cancel.
    /// `trash_days`: while sync runs, how long the server keeps what is deleted.
    fn ask(self, ui: &mut egui::Ui, text: &str, trash_days: Option<i64>) -> Option<bool> {
        ui.set_width(480.0);
        let (title, colour, go) = match self {
            Removal::RecycleBin => (t!("In den Papierkorb verschieben?", "Move to the recycle bin?"), style::pal().text, t!("In den Papierkorb", "Move to recycle bin")),
            Removal::Permanent => (t!("Endgültig löschen?", "Delete for good?"), style::pal().accent, t!("Endgültig löschen", "Delete for good")),
        };
        let note = match self {
            Removal::Permanent => Some(
                t!(
                    "Netzlaufwerke haben keinen Papierkorb. Ist auf der NAS für diese Freigabe ein Papierkorb eingeschaltet (Synology: #recycle), liegen die Dateien dort.",
                    "Network drives have no recycle bin. If the NAS has a recycle bin switched on for this share (Synology: #recycle), the files end up there."
                )
                .to_string(),
            ),
            Removal::RecycleBin => trash_days.map(|d| match d {
                0 => t!("Der Sync entfernt sie auch auf deinen anderen Geräten und auf dem Server.", "The sync removes them on your other devices and on the server too.").to_string(),
                d => tf!(
                    "Der Sync entfernt sie auch auf deinen anderen Geräten; auf dem Server bleiben sie {d} Tage im Papierkorb.",
                    "The sync removes them on your other devices too; the server keeps them in its trash for {d} days."
                ),
            }),
        };
        // a short question: everything in the middle, like the buttons below it
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(title).size(17.0).strong().color(colour));
            ui.add_space(6.0);
            ui.label(text);
            if let Some(note) = note {
                ui.add_space(4.0);
                style::dim(ui, note);
            }
        });
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(4.0);
        style::centered_buttons(ui, &[Btn::plain(t!("Abbrechen", "Cancel"), false), Btn::main(go, true, true)])
    }
}

impl VaultApp {
    pub(super) fn removal(&self) -> Removal {
        Removal::for_library(self.network)
    }

    pub(super) fn duplicates_view(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.label(RichText::new(t!("Duplikate", "Duplicates")).size(17.0).strong());
        let removal = self.removal();
        style::dim(ui, removal.duplicates_intro());
        ui.add_space(8.0);
        self.dup_search_line(ui);
        ui.add_space(8.0);
        if self.duplicates.scanned_at.is_none() || self.dup_job == Some(DupJob::Search) {
            return;
        }
        let groups = &self.duplicates.groups;
        // what is ticked and still a duplicate (a refresh may have changed the groups)
        let known: BTreeSet<String> = groups.iter().flatten().map(|f| f.rel.clone()).collect();
        self.dup_marked.retain(|r| known.contains(r));
        let marked_bytes: u64 = groups.iter().flatten().filter(|f| self.dup_marked.contains(&f.rel)).map(|f| f.size).sum();
        // a group with every copy ticked would be gone for good
        let all_gone = groups.iter().any(|g| g.iter().all(|f| self.dup_marked.contains(&f.rel)));

        if groups.is_empty() {
            style::dim(ui, t!("Keine Duplikate gefunden.", "No duplicates found."));
            self.dup_ignored_line(ui);
            return;
        }
        ui.horizontal(|ui| {
            if style::pill(ui, t!("Je eine behalten, Rest anhaken", "Keep one each, tick the rest"), true)
                .on_hover_text(t!(
                    "Pro Gruppe bleibt die Datei, die am ehesten das Original ist (ohne „Kopie“ im Namen, kürzester Name), alle anderen werden angehakt.",
                    "In each group the file most likely the original stays (no “copy” in the name, shortest name); all others are ticked."
                ))
                .clicked()
            {
                self.dup_marked = self
                    .duplicates
                    .groups
                    .iter()
                    .flat_map(|g| {
                        let keep = original_of(g);
                        g.iter().filter(move |f| f.rel != keep).map(|f| f.rel.clone())
                    })
                    .collect();
            }
            if style::pill(ui, t!("Keine", "None"), !self.dup_marked.is_empty()).clicked() {
                self.dup_marked.clear();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let n = self.dup_marked.len();
                if style::main_button(ui, &removal.duplicates_button(n, marked_bytes), n > 0 && !all_gone) {
                    self.dup_confirm = true;
                }
                if all_gone {
                    ui.label(RichText::new(t!("Von jeder Gruppe muss eine Datei bleiben.", "One file of each group has to stay.")).color(style::pal().accent));
                }
            });
        });
        ui.add_space(8.0);
        let mut ignore: Option<String> = None;
        // Some(model) shows that model beside the list, Some(None) closes it again
        let mut show_model: Option<Option<i64>> = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let Some(lib) = &self.lib else { return };
            for g in &self.duplicates.groups {
                let gone = g.iter().all(|f| self.dup_marked.contains(&f.rel));
                style::card().stroke(Stroke::new(1.0, if gone { style::pal().accent } else { style::pal().line })).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(format!("{} × {}", g.len(), g[0].file_name())).strong());
                            style::dim(
                                ui,
                                tf!(
                                    "{} je Datei, {} doppelt belegt",
                                    "{} per file, {} taken twice",
                                    size_text(g[0].size),
                                    size_text(g[0].size * (g.len() as u64 - 1))
                                ),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .button(t!("Absichtlich doppelt", "Intentionally twice"))
                                .on_hover_text(t!(
                                    "Diese Dateien bleiben bewusst mehrfach. Die Gruppe wird nicht mehr gezeigt, auch auf deinen anderen Rechnern.",
                                    "These files are kept several times on purpose. The group is no longer shown, on your other computers either."
                                ))
                                .clicked()
                            {
                                ignore = Some(g[0].sha256.clone());
                            }
                        });
                    });
                    for f in g {
                        ui.horizontal(|ui| {
                            let mut on = self.dup_marked.contains(&f.rel);
                            if style::check(ui, &mut on, "").on_hover_text(removal.tick_tip()).changed() {
                                if on {
                                    self.dup_marked.insert(f.rel.clone());
                                } else {
                                    self.dup_marked.remove(&f.rel);
                                }
                            }
                            if icons::button(ui, Icon::Reveal, programs::reveal_label(), false) {
                                let _ = programs::reveal(&lib.path_of(&f.rel));
                            }
                            let text = RichText::new(&f.rel);
                            ui.label(if on { text.strikethrough().color(style::pal().text_dim) } else { text });
                            // the model this copy belongs to, beside the list: whether it is still
                            // needed there is what decides (the copies themselves are alike)
                            let shown = self.detail.as_ref().is_some_and(|d| d.row.id == f.model_id);
                            if ui.add(egui::Button::new(t!("Modell", "Model")).selected(shown)).on_hover_text(t!("Das Modell zeigen, zu dem diese Kopie gehört", "Show the model this copy belongs to")).clicked() {
                                show_model = Some((!shown).then_some(f.model_id));
                            }
                        });
                    }
                });
                ui.add_space(8.0);
            }
            self.dup_ignored_line(ui);
        });
        if let Some(model) = show_model {
            self.selected = model.into_iter().collect();
            self.load_detail();
        }
        if let Some(sha) = ignore
            && let Some(lib) = &mut self.lib
        {
            let _ = lib.set_dup_ignored(&sha, true);
            self.duplicates_job(DupJob::Load);
        }
        self.dup_confirm_dialog(&ctx, marked_bytes);
    }

    /// The red pill that searches (only when asked: it reads files, over the network on a NAS),
    /// while searching how far it is, afterwards when it last searched.
    fn dup_search_line(&mut self, ui: &mut egui::Ui) {
        if self.dup_job == Some(DupJob::Search) {
            use std::sync::atomic::Ordering::Relaxed;
            let p = &self.jobs.dup_progress;
            let (done, all) = (p.read.load(Relaxed), p.to_read.load(Relaxed).max(1));
            ui.vertical_centered(|ui| {
                ui.add(egui::Spinner::new().size(16.0).color(style::pal().accent));
                style::dim(
                    ui,
                    tf!(
                        "Mögliche Duplikate werden ganz gelesen und verglichen … {} von {}",
                        "Reading possible duplicates in full to compare them … {} of {}",
                        done,
                        all
                    ),
                );
            });
            return;
        }
        let scanned = self.duplicates.scanned_at;
        let label = if scanned.is_some() { t!("Erneut scannen", "Scan again") } else { t!("Scan starten", "Start scan") };
        if style::centered_buttons(ui, &[Btn::main(label, true, ())]).is_some() {
            self.duplicates_job(DupJob::Search);
        }
        let note = match scanned {
            None => t!(
                "Gesucht wird nur auf Knopfdruck: Dabei werden mögliche Duplikate ganz gelesen, auf einem NAS über das Netzwerk.",
                "Searched only when you ask: possible duplicates are read in full, over the network on a NAS."
            )
            .to_string(),
            Some(at) if self.duplicates.pending > 0 => {
                tf!("Zuletzt gesucht {}. Die Bibliothek hat sich seitdem geändert.", "Last searched {}. The library has changed since.", ago(at))
            }
            Some(at) => tf!("Zuletzt gesucht {}.", "Last searched {}.", ago(at)),
        };
        ui.vertical_centered(|ui| style::dim(ui, note));
    }

    /// "3 groups hidden as intentionally twice · Show again".
    fn dup_ignored_line(&mut self, ui: &mut egui::Ui) {
        let n = self.duplicates.ignored;
        if n == 0 {
            return;
        }
        ui.horizontal(|ui| {
            let text = if n == 1 {
                t!("1 Gruppe als „absichtlich doppelt“ ausgeblendet", "1 group hidden as “intentionally twice”").to_string()
            } else {
                tf!("{n} Gruppen als „absichtlich doppelt“ ausgeblendet", "{n} groups hidden as “intentionally twice”")
            };
            style::dim(ui, text);
            if ui.link(t!("Wieder zeigen", "Show again")).clicked()
                && let Some(lib) = &mut self.lib
            {
                for sha in lib.dup_ignored().unwrap_or_default() {
                    let _ = lib.set_dup_ignored(&sha, false);
                }
                self.duplicates_job(DupJob::Load);
            }
        });
    }

    /// Asks once more, then removes the ticked duplicates.
    fn dup_confirm_dialog(&mut self, ctx: &egui::Context, bytes: u64) {
        if !self.dup_confirm {
            return;
        }
        let n = self.dup_marked.len();
        let (removal, trash_days) = (self.removal(), self.sync.trash_days());
        let mut answer = None;
        egui::Modal::new(egui::Id::unique("dup-confirm")).show(ctx, |ui| {
            answer = removal.ask(ui, &removal.files_text(n, bytes), trash_days);
        });
        if answer == Some(false) || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.dup_confirm = false;
        }
        if answer == Some(true) {
            self.dup_confirm = false;
            self.trash_marked(ctx);
        }
    }

    fn trash_marked(&mut self, ctx: &egui::Context) {
        let Some(lib) = &self.lib else { return };
        let groups = &self.duplicates.groups;
        // never the last copy of a group, whatever was ticked
        let keep: BTreeSet<String> = groups.iter().filter(|g| g.iter().all(|f| self.dup_marked.contains(&f.rel))).map(|g| original_of(g)).collect();
        // the groups were read in full; a file changed since then is not touched
        let mut paths: Vec<PathBuf> = Vec::new();
        let (mut differ, mut missing) = (0, 0);
        for g in groups {
            // a copy must still be on disk after this (an unticked one, or the kept original);
            // if none is there any more (moved or deleted since the scan), keep this group's
            // copies rather than lose the only content
            if !g.iter().any(|f| (!self.dup_marked.contains(&f.rel) || keep.contains(&f.rel)) && lib.path_of(&f.rel).is_file()) {
                missing += 1;
                continue;
            }
            for f in g.iter().filter(|f| self.dup_marked.contains(&f.rel) && !keep.contains(&f.rel)) {
                let p = lib.path_of(&f.rel);
                let same =
                    std::fs::metadata(&p).ok().and_then(|m| Some((m.len(), m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64)));
                if same.is_some_and(|(len, mtime)| len == f.size && mtime == f.mtime) {
                    paths.push(p);
                } else {
                    differ += 1;
                }
            }
        }
        let n = paths.len();
        let removal = self.removal();
        let mut extra = Vec::new();
        if differ > 0 {
            extra.push(tf!("{differ} inzwischen geändert", "{differ} changed meanwhile"));
        }
        if missing > 0 {
            extra.push(tf!("{missing} Gruppen ohne sichere Kopie übersprungen", "{missing} groups without a safe copy skipped"));
        }
        let suffix = if extra.is_empty() { String::new() } else { format!(" ({})", extra.join(", ")) };
        match removal.remove(&paths) {
            Ok(()) => {
                self.dup_marked.clear();
                self.say(format!("{}{suffix}", removal.done(&tf!("{n} Duplikate", "{n} duplicates"))), ctx);
            }
            Err(e) => self.say(tf!("Löschen fehlgeschlagen: {e}", "Deleting failed: {e}"), ctx),
        }
        self.start_refresh();
    }

    /// Asks before a whole model goes, then removes its files.
    pub(super) fn model_delete_dialog(&mut self, ctx: &egui::Context) {
        let Some((id, has_subfolders)) = self.model_delete else {
            return;
        };
        let Some(d) = self.detail.clone().filter(|d| d.row.id == id) else {
            self.model_delete = None;
            return;
        };
        let bytes: u64 = d.files.iter().map(|f| f.size).sum();
        let n = d.files.len();
        let (removal, trash_days) = (self.removal(), self.sync.trash_days());
        let mut answer = None;
        egui::Modal::new(egui::Id::unique("model-delete")).show(ctx, |ui| {
            let mut text = removal.model_text(&d.row.name, n, bytes);
            if has_subfolders {
                text.push_str(t!(" Unterordner mit eigenen Modellen bleiben.", " Sub-folders with models of their own stay."));
            }
            answer = removal.ask(ui, &text, trash_days);
        });
        if answer == Some(false) || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.model_delete = None;
        }
        if answer == Some(true) {
            self.model_delete = None;
            let Some(lib) = &self.lib else { return };
            let paths: Vec<PathBuf> = d.files.iter().map(|f| lib.path_of(&f.rel)).filter(|p| p.is_file()).collect();
            let folder = d.row.key.strip_prefix("d:").map(|f| lib.path_of(f));
            match removal.remove(&paths) {
                Ok(()) => {
                    // the model's folder goes too once it is empty
                    if let Some(dir) = folder {
                        let _ = std::fs::remove_dir(dir);
                    }
                    self.close_detail();
                    self.say(removal.done(&format!("„{}“", d.row.name)), ctx);
                }
                Err(e) => self.say(tf!("Löschen fehlgeschlagen: {e}", "Deleting failed: {e}"), ctx),
            }
            self.start_refresh();
        }
    }
}

/// How long ago a Unix time was: "vor 5 Minuten", "gerade eben". Written out, as a sentence
/// may end with it (an abbreviation's full stop would double the sentence's).
fn ago(at: i64) -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    match (now - at).max(0) {
        s if s < 60 => t!("gerade eben", "just now").to_string(),
        s if s < 120 => t!("vor 1 Minute", "1 min ago").to_string(),
        s if s < 3600 => tf!("vor {} Minuten", "{} min ago", s / 60),
        s if s < 7200 => t!("vor 1 Stunde", "1 h ago").to_string(),
        s if s < 86_400 => tf!("vor {} Stunden", "{} h ago", s / 3600),
        s if s < 2 * 86_400 => t!("gestern", "yesterday").to_string(),
        s => tf!("vor {} Tagen", "{} days ago", s / 86_400),
    }
}
