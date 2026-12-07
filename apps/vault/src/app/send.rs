//! Handing models to other programs: the slicer and FormPly3D, with the window that picks the
//! files when there are several.

use super::{VaultApp, formply_opens, size_text, slicer_takes};
use crate::programs;
use crate::style::{self, ACCENT, LINE};
use egui::{Margin, RichText, Stroke};
use std::path::PathBuf;
use vault_core::{Kind, ModelFormat};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Slicer,
    Formply,
}

/// So viele Dateien gehen ohne Nachfrage angehakt an den Slicer.
const SEND_ALL_UP_TO: usize = 20;

struct SendFile {
    path: PathBuf,
    rel: String,
    size: u64,
    kind: Kind,
    on: bool,
}

pub(super) struct SendDialog {
    target: Target,
    model: String,
    files: Vec<SendFile>,
    /// Folder all files share (not repeated in the list).
    prefix: String,
    filter: String,
}

/// Order as people count: „teil 9“ before „teil 17“, case ignored.
fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, _) => return std::cmp::Ordering::Less,
            (_, None) => return std::cmp::Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let num = |it: &mut std::iter::Peekable<std::str::Chars<'_>>| {
                    let mut s = String::new();
                    while let Some(c) = it.peek().copied().filter(char::is_ascii_digit) {
                        s.push(c);
                        it.next();
                    }
                    s
                };
                let (na, nb) = (num(&mut a), num(&mut b));
                let (ta, tb) = (na.trim_start_matches('0'), nb.trim_start_matches('0'));
                let o = ta.len().cmp(&tb.len()).then_with(|| ta.cmp(tb));
                if o != std::cmp::Ordering::Equal {
                    return o;
                }
            }
            (Some(x), Some(y)) => {
                let o = x.to_lowercase().cmp(y.to_lowercase());
                if o != std::cmp::Ordering::Equal {
                    return o;
                }
                a.next();
                b.next();
            }
        }
    }
}

/// The folder (with "/") that all paths start with.
fn common_dir<'a>(mut paths: impl Iterator<Item = &'a str>) -> String {
    let Some(first) = paths.next() else {
        return String::new();
    };
    let mut prefix = match first.rfind('/') {
        Some(i) => first[..=i].to_string(),
        None => return String::new(),
    };
    for p in paths {
        while !p.starts_with(&prefix) {
            prefix.pop();
            match prefix.rfind('/') {
                Some(i) => prefix.truncate(i + 1),
                None => return String::new(),
            }
        }
    }
    prefix
}

impl VaultApp {
    pub(super) fn slicer_exe(&self) -> Option<(String, PathBuf)> {
        match &self.prefs.slicer {
            Some(p) if p.is_file() => Some((programs::name_of(p), p.clone())),
            _ => self.slicers.first().map(|s| (s.name.clone(), s.exe.clone())),
        }
    }

    /// The files of a model that `target` can take; a dialog to pick from them when there
    /// is more than one (a folder with hundreds of parts would bring the slicer down).
    fn send_to(&mut self, id: i64, target: Target, ctx: &egui::Context) {
        let Some(lib) = &self.lib else { return };
        let Ok(d) = lib.model(id) else { return };
        let takes = |k: Kind| match target {
            Target::Slicer => slicer_takes(k),
            Target::Formply => formply_opens(k),
        };
        let mut files: Vec<SendFile> = d
            .files
            .iter()
            .filter(|f| takes(f.kind))
            .map(|f| SendFile { path: lib.path_of(&f.rel), rel: f.rel.clone(), size: f.size, kind: f.kind, on: false })
            .collect();
        if files.is_empty() {
            return self.say(
                match target {
                    Target::Slicer => t!("Keine Datei für den Slicer in diesem Modell", "No file for the slicer in this model"),
                    Target::Formply => t!("Keine Datei, die FormPly3D öffnen kann", "No file FormPly3D can open"),
                },
                ctx,
            );
        }
        if files.len() == 1 {
            let path = files.remove(0).path;
            return self.launch(target, &d.row.name, vec![path], ctx);
        }
        files.sort_by(|x, y| natural_cmp(&x.rel, &y.rel));
        match target {
            // a handful goes over as it is; with many the choice is the user's
            Target::Slicer if files.len() <= SEND_ALL_UP_TO => files.iter_mut().for_each(|f| f.on = true),
            Target::Slicer => {}
            // FormPly opens one file per window: the .formply first, else the first file
            Target::Formply => {
                let best = (0..files.len()).min_by_key(|&i| files[i].kind != Kind::Model(ModelFormat::Formply)).unwrap_or(0);
                files[best].on = true;
            }
        }
        // shown without the folder all of them share
        let prefix = common_dir(files.iter().map(|f| f.rel.as_str()));
        self.send = Some(SendDialog { target, model: d.row.name.clone(), files, prefix, filter: String::new() });
    }

    fn launch(&mut self, target: Target, model: &str, files: Vec<PathBuf>, ctx: &egui::Context) {
        match target {
            Target::Slicer => match self.slicer_exe() {
                Some((name, exe)) => match programs::open_in(&exe, &files) {
                    Ok(()) => self.say(tf!("„{model}“ in {name} geöffnet ({} Dateien)", "Opened “{model}” in {name} ({} files)", files.len()), ctx),
                    Err(e) => self.say(tf!("{name} ließ sich nicht starten: {e}", "{name} could not be started: {e}"), ctx),
                },
                None => {
                    let _ = programs::open_default(&files[0]);
                    self.say(
                        t!(
                            "Kein Slicer gefunden: mit dem Standardprogramm geöffnet (Einstellungen › Slicer)",
                            "No slicer found: opened with the default program (Settings › Slicer)"
                        ),
                        ctx,
                    );
                }
            },
            Target::Formply => {
                let Some(exe) = self.formply.clone() else {
                    return self.say(t!("FormPly3D nicht gefunden (Einstellungen › FormPly3D)", "FormPly3D not found (Settings › FormPly3D)"), ctx);
                };
                // FormPly3D opens one file per start
                let mut failed = None;
                for f in &files {
                    if let Err(e) = programs::open_in_formply(&exe, f) {
                        failed = Some(e);
                        break;
                    }
                }
                match failed {
                    Some(e) => self.say(tf!("FormPly3D ließ sich nicht starten: {e}", "FormPly3D could not be started: {e}"), ctx),
                    None => self.say(tf!("„{model}“ in FormPly3D geöffnet ({} Dateien)", "Opened “{model}” in FormPly3D ({} files)", files.len()), ctx),
                }
            }
        }
    }

    pub(super) fn open_in_slicer(&mut self, id: i64, ctx: &egui::Context) {
        self.send_to(id, Target::Slicer, ctx);
    }

    pub(super) fn open_in_formply(&mut self, id: i64, ctx: &egui::Context) {
        self.send_to(id, Target::Formply, ctx);
    }

    /// The window in the middle of the screen: which files go to the slicer / FormPly3D.
    pub(super) fn send_dialog(&mut self, ctx: &egui::Context) {
        let Some(dlg) = &mut self.send else { return };
        let slicer = self
            .prefs
            .slicer
            .as_ref()
            .filter(|p| p.is_file())
            .map(|p| programs::name_of(p))
            .or_else(|| self.slicers.first().map(|s| s.name.clone()))
            .unwrap_or_else(|| "Slicer".into());
        let title = match dlg.target {
            Target::Slicer => tf!("An {slicer} senden", "Send to {slicer}"),
            Target::Formply => t!("An FormPly3D senden", "Send to FormPly3D").to_string(),
        };
        let mut send = false;
        let mut cancel = false;
        egui::Modal::new(egui::Id::unique("send-dialog")).show(ctx, |ui| {
            ui.set_width(560.0);
            ui.label(RichText::new(&title).size(18.0).strong());
            style::dim(ui, dlg.model.as_str());
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button(t!("Alle", "All")).clicked() {
                    let f = dlg.filter.to_lowercase();
                    dlg.files.iter_mut().filter(|x| x.rel.to_lowercase().contains(&f)).for_each(|x| x.on = true);
                }
                if ui.button(t!("Keine", "None")).clicked() {
                    dlg.files.iter_mut().for_each(|x| x.on = false);
                }
                if dlg.files.len() > 12 {
                    ui.add(egui::TextEdit::singleline(&mut dlg.filter).hint_text(t!("Filtern …", "Filter …")).desired_width(f32::INFINITY));
                }
            });
            ui.add_space(6.0);
            let filter = dlg.filter.to_lowercase();
            egui::Frame::new().stroke(Stroke::new(1.0, LINE)).corner_radius(10.0).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
                // a fixed height: filtering must not move the buttons under the mouse
                let h = (dlg.files.len() as f32 * 24.0).min(380.0);
                ui.set_min_height(h);
                egui::ScrollArea::vertical().max_height(380.0).min_scrolled_height(h).auto_shrink([false, true]).show(ui, |ui| {
                    for f in dlg.files.iter_mut().filter(|f| filter.is_empty() || f.rel.to_lowercase().contains(&filter)) {
                        ui.horizontal(|ui| {
                            let shown = f.rel.strip_prefix(dlg.prefix.as_str()).unwrap_or(&f.rel);
                            style::check(ui, &mut f.on, shown).on_hover_text(&f.rel);
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                style::dim(ui, size_text(f.size));
                            });
                        });
                    }
                });
            });
            let n = dlg.files.iter().filter(|f| f.on).count();
            let bytes: u64 = dlg.files.iter().filter(|f| f.on).map(|f| f.size).sum();
            ui.add_space(8.0);
            style::dim(ui, tf!("{n} von {} Dateien ausgewählt · {}", "{n} of {} files selected · {}", dlg.files.len(), size_text(bytes)));
            match dlg.target {
                Target::Slicer if n > SEND_ALL_UP_TO => {
                    ui.label(
                        RichText::new(t!("Viele Dateien auf einmal können den Slicer überlasten.", "Many files at once can overload the slicer."))
                            .color(ACCENT),
                    );
                }
                Target::Formply if n > 1 => {
                    style::dim(ui, t!("Jede Datei öffnet sich in einem eigenen FormPly3D-Fenster.", "Every file opens in a FormPly3D window of its own."))
                }
                _ => {}
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if style::main_button(ui, t!("Senden", "Send"), n > 0) {
                        send = true;
                    }
                    if ui.button(t!("Abbrechen", "Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        });
        // Esc closes; a click beside the window does not (one slip and the choice is gone)
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            cancel = true;
        }
        if send && let Some(dlg) = self.send.take() {
            let files: Vec<PathBuf> = dlg.files.into_iter().filter(|f| f.on).map(|f| f.path).collect();
            self.launch(dlg.target, &dlg.model, files, ctx);
        } else if cancel {
            self.send = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_order() {
        let mut v = vec!["103-17-17_foot.stl", "103-9-9_foot.stl", "103-1-1_foot.stl", "Teil B.stl", "teil a.stl"];
        v.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(v, ["103-1-1_foot.stl", "103-9-9_foot.stl", "103-17-17_foot.stl", "teil a.stl", "Teil B.stl"]);
    }

    #[test]
    fn shared_folder() {
        assert_eq!(common_dir(["a/b/x.stl", "a/b/c/y.stl"].into_iter()), "a/b/");
        assert_eq!(common_dir(["x.stl", "a/y.stl"].into_iter()), "");
    }
}
