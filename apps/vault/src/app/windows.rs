//! The windows over the library: settings, keyboard shortcuts and "About" (the same window as in
//! FormPly3D).

use super::{SOURCE_URL, VaultApp};
use crate::prefs::TILE_SIZES;
use crate::programs;
use crate::style;
use egui::{Color32, FontId, Margin, Pos2, RichText, Sense, Stroke, pos2, vec2};
use vault_core::GroupMode;

/// Width of the settings and shortcut windows (the same in every language, as in FormPly3D).
const WIN_W: f32 = 720.0;

impl VaultApp {
    /// One row of the settings: the name on the left, the controls on the right.
    fn setting_row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
        ui.horizontal_top(|ui| {
            // the choices start where FormPly3D's do: a 220 px name column, then a 24 px gap
            let (r, _) = ui.allocate_exact_size(vec2(244.0 - ui.spacing().item_spacing.x, 34.0), Sense::hover());
            ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, label, FontId::proportional(15.0), style::pal().text);
            ui.vertical(add);
        });
    }

    /// The grey line between two settings, as far apart as in FormPly3D: the spacing of the rows
    /// above and below it is the gap.
    fn rule(ui: &mut egui::Ui) {
        ui.add(egui::Separator::default().spacing(0.0));
    }

    pub(super) fn settings(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }
        let mut open = true;
        let mut reopen = false;
        let mut refresh = false;
        let mut save = false;
        let window = egui::Window::new(t!("Einstellungen", "Settings"))
            .collapsible(false)
            .resizable(false)
            .min_width(WIN_W)
            .max_width(WIN_W)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]);
        style::window_over(ctx, "settings", &mut open, window, |ui| {
            // the whole width of the window, so the lines between the settings reach both edges
            ui.set_width(ui.available_width());
            ui.add_space(6.0);
            Self::setting_row(ui, "Sprache / Language", |ui| {
                let lang = if self.prefs.english { 1 } else { 0 };
                if let Some(i) = style::segmented(ui, &["Deutsch", "English"], lang) {
                    self.prefs.english = i == 1;
                    crate::i18n::set_english(self.prefs.english);
                    save = true;
                }
            });
            Self::rule(ui);
            Self::setting_row(ui, t!("Darstellung", "Appearance"), |ui| {
                use crate::prefs::Theme::{self, Dark, Light, System};
                // "System" only where the system tells its theme
                let themes: &[Theme] = if ui.ctx().system_theme().is_some() { &[System, Light, Dark] } else { &[Light, Dark] };
                let names: Vec<&str> = themes.iter().map(|t| match t {
                    System => "System",
                    Light => t!("Hell", "Light"),
                    Dark => t!("Dunkel", "Dark"),
                }).collect();
                let sel = themes.iter().position(|t| *t == self.prefs.theme).unwrap_or(0);
                if let Some(i) = style::segmented(ui, &names, sel) {
                    self.prefs.theme = themes[i];
                    ui.ctx().set_theme(self.prefs.theme);
                    save = true;
                }
            });
            Self::rule(ui);
            Self::setting_row(ui, t!("Bibliothek", "Library"), |ui| {
                ui.horizontal(|ui| {
                    let path =
                        self.prefs.library.as_ref().map_or_else(|| t!("kein Ordner gewählt", "no folder chosen").to_string(), |p| p.display().to_string());
                    style::dim(ui, Self::elide(ui, &path, FontId::proportional(14.0), 300.0));
                    if ui.button(t!("Ändern …", "Change …")).clicked()
                        && let Some(dir) = rfd::FileDialog::new().set_title(t!("Bibliotheksordner wählen", "Choose the library folder")).pick_folder()
                    {
                        self.prefs.library = Some(dir);
                        reopen = true;
                    }
                });
            });
            Self::rule(ui);
            Self::setting_row(ui, t!("Modelle bilden", "Models"), |ui| {
                let sel = if self.prefs.mode == GroupMode::PerFolder { 0 } else { 1 };
                if let Some(i) = style::segmented(ui, &[t!("Pro Ordner", "Per folder"), t!("Pro Datei", "Per file")], sel) {
                    self.prefs.mode = if i == 0 { GroupMode::PerFolder } else { GroupMode::PerFile };
                    refresh = true;
                }
                ui.label(
                    RichText::new(if self.prefs.mode == GroupMode::PerFolder {
                        t!(
                            "Ein Ordner mit 3D-Dateien ist ein Modell, z. B. eine Figur aus mehreren STLs.",
                            "A folder with 3D files is one model, e.g. a figure made of several STLs."
                        )
                    } else {
                        t!(
                            "Jede Datei ist ein eigenes Modell, Ordner sind nur Kategorien.",
                            "Every file is a model of its own; folders are only categories."
                        )
                    })
                    .size(12.0)
                    .color(style::pal().text_dim),
                );
            });
            Self::rule(ui);
            Self::setting_row(ui, t!("Kachelgröße", "Tile size"), |ui| {
                let sel = TILE_SIZES.iter().position(|s| (*s - self.prefs.tile).abs() < 1.0).unwrap_or(1);
                if let Some(i) = style::segmented(ui, &[t!("Klein", "Small"), t!("Mittel", "Medium"), t!("Groß", "Large")], sel) {
                    self.prefs.tile = TILE_SIZES[i];
                    save = true;
                }
            });
            Self::rule(ui);
            Self::setting_row(ui, "Slicer", |ui| {
                let current = self.prefs.slicer.as_ref().map_or_else(
                    || self.slicers.first().map_or(t!("keiner gefunden", "none found").to_string(), |s| tf!("Automatisch ({})", "Automatic ({})", s.name)),
                    |p| programs::name_of(p),
                );
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("slicer").selected_text(current).width(260.0).show_ui(ui, |ui| {
                        if ui
                            .selectable_label(self.prefs.slicer.is_none(), t!("Automatisch (erster gefundener)", "Automatic (the first one found)"))
                            .clicked()
                        {
                            self.prefs.slicer = None;
                            save = true;
                        }
                        for s in self.slicers.clone() {
                            if ui.selectable_label(self.prefs.slicer.as_ref() == Some(&s.exe), &s.name).clicked() {
                                self.prefs.slicer = Some(s.exe.clone());
                                save = true;
                            }
                        }
                    });
                    if ui.button(t!("Anderes Programm …", "Other program …")).clicked()
                        && let Some(f) = rfd::FileDialog::new().add_filter(t!("Programm", "Program"), programs::PROGRAM_EXTENSIONS).pick_file()
                    {
                        self.prefs.slicer = Some(f);
                        save = true;
                    }
                });
            });
            Self::rule(ui);
            Self::setting_row(ui, "FormPly3D", |ui| {
                ui.horizontal(|ui| {
                    let path = self.formply.as_ref().map_or_else(|| t!("nicht gefunden", "not found").to_string(), |p| p.display().to_string());
                    style::dim(ui, Self::elide(ui, &path, FontId::proportional(14.0), 300.0));
                    if ui.button(t!("Auswählen …", "Choose …")).clicked()
                        && let Some(f) = rfd::FileDialog::new().add_filter(t!("Programm", "Program"), programs::PROGRAM_EXTENSIONS).pick_file()
                    {
                        self.prefs.formply = Some(f.clone());
                        self.formply = Some(f);
                        save = true;
                    }
                });
            });
            Self::rule(ui);
            Self::setting_row(ui, t!("Lokale Vorschauen verwenden", "Use local previews"), |ui| {
                let sel = if self.prefs.local_previews { 0 } else { 1 };
                if let Some(i) = style::segmented(ui, &[t!("Ein", "On"), t!("Aus", "Off")], sel) {
                    self.prefs.local_previews = i == 0;
                    self.jobs.clear_thumb_queue();
                    self.thumbs.clear();
                    save = true;
                }
                ui.label(
                    RichText::new(if self.prefs.local_previews {
                        t!(
                            "Bilder im Modellordner (JPG, PNG …) und in 3MF-Dateien eingebettete Vorschauen werden als Vorschau genommen.",
                            "Pictures in the model folder (JPG, PNG …) and previews embedded in 3MF files are used as previews."
                        )
                    } else {
                        t!(
                            "Der Vault rendert alle Vorschauen selbst. Ein von Hand gewähltes Titelbild bleibt.",
                            "The Vault renders every preview itself. A cover chosen by hand stays."
                        )
                    })
                    .size(12.0)
                    .color(style::pal().text_dim),
                );
            });
            Self::rule(ui);
            Self::setting_row(ui, t!("Vorschaubilder", "Previews"), |ui| {
                if ui.button(t!("Alle neu erstellen", "Make all again")).clicked() {
                    self.jobs.clear_cache();
                    self.thumbs.clear();
                }
            });
            Self::rule(ui);
            Self::setting_row(ui, t!("Tastenkürzel", "Shortcuts"), |ui| {
                if ui.button(t!("Anzeigen (F1)", "Show (F1)")).clicked() {
                    self.keys_open = true;
                }
            });
        });
        if !open {
            self.settings_open = false;
        }
        if reopen || refresh || save {
            self.prefs.save();
        }
        if reopen {
            self.open_library();
        } else if refresh {
            self.thumbs.clear();
            self.start_refresh();
        }
    }

    /// "Über FormPly3D Vault": the same window as in FormPly3D.
    pub(super) fn about(&mut self, ctx: &egui::Context) {
        let mut open = self.about_open;
        // as tall as the screen allows: egui would otherwise keep a scrolled window small
        let tall = (ctx.content_rect().height() - 160.0).max(200.0);
        style::window_over(ctx, "about", &mut open, egui::Window::new(t!("Über FormPly3D Vault", "About FormPly3D Vault")).collapsible(false).resizable(false).default_width(600.0).max_width(600.0).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]), |ui| {
            egui::ScrollArea::vertical().max_height(tall).min_scrolled_height(tall).show(ui, |ui| {
                ui.vertical_centered(about_body);
            });
        });
        self.about_open = open;
    }

    pub(super) fn shortcuts(&mut self, ctx: &egui::Context) {
        if !self.keys_open {
            return;
        }
        let mut open = true;
        let window = egui::Window::new(t!("Tastenkürzel", "Shortcuts"))
            .collapsible(false)
            .resizable(false)
            .min_width(WIN_W)
            .max_width(WIN_W)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]);
        style::window_over(ctx, "shortcuts", &mut open, window, |ui| {
            ui.set_width(ui.available_width());
            egui::Grid::new("keys").num_columns(2).spacing(vec2(24.0, 8.0)).show(ui, |ui| {
                for (k, what) in [
                    (t!("Strg+F", "Ctrl+F"), t!("Suchen", "Search")),
                    ("F5", t!("Bibliothek neu einlesen", "Read the library again")),
                    ("Esc", t!("Auswahl aufheben, Vorschau schließen", "Clear the selection, close the preview")),
                    (t!("Strg+A", "Ctrl+A"), t!("Alle Modelle auswählen", "Select all models")),
                    (t!("Strg+Klick", "Ctrl+click"), t!("Mehrere Modelle auswählen", "Select several models")),
                    (t!("Umschalt+Klick", "Shift+click"), t!("Bereich auswählen", "Select a range")),
                    (t!("Doppelklick", "Double-click"), t!("Im Slicer öffnen", "Open in the slicer")),
                    (t!("Rechtsklick", "Right-click"), t!("Menü des Modells", "The model's menu")),
                    ("F1", t!("Diese Übersicht", "This overview")),
                ] {
                    ui.label(RichText::new(programs::keys(k)).strong());
                    ui.label(what);
                    ui.end_row();
                }
            });
        });
        if !open {
            self.keys_open = false;
        }
    }
}

/// The eight notes of the info window (as in FormPly3D, adapted to the Vault).
fn notes() -> [(&'static str, &'static str); 8] {
    [
        (
            t!("1. Wofür FormPly3D Vault gedacht ist.", "1. What FormPly3D Vault is for."),
            t!(
                "Verwalten, Durchsuchen, Ordnen und Vorschauen von 3D-Druck-Dateien (z. B. STL, 3MF, STEP, OBJ) sowie das Öffnen in einem Slicer oder in FormPly3D – für 3D-Druck und Hobby.",
                "Managing, searching, sorting and previewing 3D printing files (e.g. STL, 3MF, STEP, OBJ) and opening them in a slicer or in FormPly3D – for 3D printing and hobby use."
            ),
        ),
        (
            t!("2. Was FormPly3D Vault nicht macht.", "2. What FormPly3D Vault does not do."),
            t!(
                "Es verändert keine Modelle, führt keine Berechnungen zu Statik, Festigkeit oder Toleranzen durch und erzeugt keine Maschinenbefehle (z. B. G-Code). Die Aufbereitung für den Drucker geschieht im Slicer.",
                "It does not change models, does no calculations of statics, strength or tolerances and creates no machine instructions (e.g. G-code). Preparing for the printer happens in the slicer."
            ),
        ),
        (
            t!("3. Nicht für sicherheitskritische Teile.", "3. Not for safety-critical parts."),
            t!(
                "Ob ein Modell für einen Einsatzzweck geeignet ist, lässt sich mit FormPly3D Vault nicht beurteilen – insbesondere nicht für Teile, deren Versagen Menschen verletzen oder erhebliche Schäden verursachen kann.",
                "FormPly3D Vault cannot judge whether a model is fit for a purpose – in particular not for parts whose failure can injure people or cause serious damage."
            ),
        ),
        (
            t!("4. Vor dem Drucken prüfen.", "4. Check before printing."),
            t!(
                "Maße, Maßeinheit, Skalierung und ein geschlossenes Netz bitte im Slicer kontrollieren.",
                "Please check dimensions, unit, scale and a closed mesh in the slicer."
            ),
        ),
        (
            t!("5. Daten sichern.", "5. Back up your data."),
            t!(
                "Die Bibliothek regelmäßig zusätzlich auf einem anderen Datenträger sichern. Ohne deine Sync-Passphrase kann niemand verschlüsselte Dateien wiederherstellen.",
                "Back up the library regularly on another drive as well. Without your sync passphrase nobody can restore encrypted files."
            ),
        ),
        (
            t!("6. Open Source.", "6. Open source."),
            t!(
                "Kostenlos und außerhalb einer Geschäftstätigkeit bereitgestellt; der Quellcode ist öffentlich.",
                "Provided free of charge and outside any business activity; the source code is public."
            ),
        ),
        (
            t!("7. Updates.", "7. Updates."),
            t!(
                "Fehlerbehebungen und Sicherheits-Updates nach Möglichkeit. Bitte immer die aktuelle Version nutzen.",
                "Bug fixes and security updates where possible. Please always use the latest version."
            ),
        ),
        (
            t!("8. Kontakt.", "8. Contact."),
            t!("Fehler und Sicherheitslücken bitte über GitHub Issues melden.", "Please report bugs and security issues via GitHub Issues."),
        ),
    ]
}

/// The about window's content, centred.
fn about_body(ui: &mut egui::Ui) {
    let dim = style::pal().text_body;
    let issues = format!("{SOURCE_URL}/issues");
    ui.add_space(8.0);
    // name and version
    let mut head = egui::text::LayoutJob::default();
    head.append("FormPly3D Vault  ", 0.0, egui::TextFormat { font_id: FontId::proportional(28.0), color: style::pal().text, ..Default::default() });
    head.append(env!("CARGO_PKG_VERSION"), 0.0, egui::TextFormat { font_id: FontId::proportional(20.0), color: style::pal().text_dim, valign: egui::Align::BOTTOM, ..Default::default() });
    ui.label(head);
    ui.add_space(4.0);
    ui.label(RichText::new("© 2026 Peter Schäfer (RetroPeter)").size(14.0));
    ui.label(RichText::new(t!("FormPly3D, FormPly3D Sync und FormPly3D Vault", "FormPly3D, FormPly3D Sync and FormPly3D Vault")).size(14.0));
    link_row(ui, &[("www.FormPly3D.de", "https://www.FormPly3D.de".into()), ("www.RetroPeter.de", "https://www.RetroPeter.de".into())]);
    link_row(ui, &[(t!("Impressum", "Legal notice"), t!("https://www.FormPly3D.de/impressum.html", "https://www.FormPly3D.de/en/impressum.html").into()), (t!("Datenschutz", "Privacy policy"), t!("https://www.FormPly3D.de/datenschutz.html", "https://www.FormPly3D.de/en/datenschutz.html").into())]);
    ui.add_space(12.0);
    ui.separator();
    ui.add_space(12.0);
    // supporting the project
    egui::Frame::new().fill(style::pal().note).stroke(Stroke::new(1.0, style::pal().note_line)).corner_radius(12.0).inner_margin(Margin::same(16)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(t!("Wenn du das Projekt unterstützen willst, freue ich mich über einen Kaffee. FormPly3D Vault bleibt kostenlos und frei.", "If you want to support the project, I'd be glad of a coffee. FormPly3D Vault stays free of charge and free software.")).size(14.0).color(style::pal().text));
            ui.add_space(8.0);
            let b = egui::Button::new(RichText::new("      Buy me a coffee").size(15.0).strong().color(Color32::BLACK)).fill(Color32::from_rgb(0xFF, 0xDD, 0x00)).stroke(Stroke::NONE).corner_radius(10.0).min_size(vec2(0.0, 40.0));
            let r = ui.add(b);
            coffee_cup(ui.painter(), pos2(r.rect.left() + 22.0, r.rect.center().y));
            if r.clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab("https://www.buymeacoffee.com/RetroPeter"));
            }
        });
    });
    ui.add_space(12.0);
    ui.separator();
    ui.add_space(12.0);
    // the license and where to go
    ui.label(RichText::new(t!("Freie Software unter der GNU Affero General Public License, Version 3 oder später.", "Free software under the GNU Affero General Public License, version 3 or later.")).size(13.0).color(dim));
    link_row(ui, &[(t!("Quellcode", "Source code"), SOURCE_URL.to_string()), (t!("Fehler melden", "Report a problem"), issues.clone()), (t!("Lizenzen", "Licenses"), format!("{SOURCE_URL}/blob/main/THIRD_PARTY_LICENSES.md"))]);
    ui.add_space(12.0);
    ui.separator();
    ui.add_space(8.0);
    // the intended use (product liability law from 9 December 2026: what the program is for)
    ui.label(RichText::new(t!("Zweckbestimmung und Nutzungshinweise", "Intended use and notes")).size(17.0).strong().color(style::pal().text));
    ui.add_space(6.0);
    for (head, body) in notes() {
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = ui.available_width();
        job.halign = egui::Align::Center;
        job.append(head, 0.0, egui::TextFormat { font_id: FontId::proportional(13.5), color: style::pal().text, ..Default::default() });
        // the font has no bold face: the heading stands out in the darker text colour
        job.append(" ", 0.0, egui::TextFormat { font_id: FontId::proportional(13.0), color: dim, ..Default::default() });
        job.append(body, 0.0, egui::TextFormat { font_id: FontId::proportional(13.0), color: dim, ..Default::default() });
        ui.label(job);
        ui.add_space(6.0);
    }
    ui.hyperlink_to(RichText::new(t!("Fehler und Sicherheitslücken melden", "Report problems and security issues")).size(13.0).color(style::pal().accent), issues);
    ui.add_space(8.0);
}

/// Links side by side, centred.
fn link_row(ui: &mut egui::Ui, links: &[(&str, String)]) {
    let font = FontId::proportional(14.0);
    let gap = 18.0;
    let total: f32 = links.iter().map(|(l, _)| ui.painter().layout_no_wrap((*l).to_string(), font.clone(), style::pal().accent).size().x).sum::<f32>() + gap * (links.len() - 1) as f32;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.add_space(((ui.available_width() - total) / 2.0).max(0.0));
        for (label, url) in links {
            ui.hyperlink_to(RichText::new(*label).size(14.0).color(style::pal().accent), url);
        }
    });
}

/// A small coffee cup in lines, for the support button.
fn coffee_cup(p: &egui::Painter, at: Pos2) {
    let s = Stroke::new(1.8, Color32::BLACK);
    let q = |x: f32, y: f32| at + vec2(x, y);
    p.add(egui::Shape::closed_line(vec![q(-8.0, -3.0), q(4.0, -3.0), q(4.0, 3.0), q(1.0, 7.0), q(-5.0, 7.0), q(-8.0, 3.0)], s));
    p.add(egui::Shape::line(vec![q(4.0, -1.0), q(7.0, -1.0), q(8.0, 1.0), q(7.0, 3.0), q(4.0, 3.0)], s));
    p.line_segment([q(-4.0, -9.0), q(-3.0, -6.0)], s);
    p.line_segment([q(0.0, -9.0), q(1.0, -6.0)], s);
}
