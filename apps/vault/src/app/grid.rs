//! The middle of the window: the tiles of the models, or the welcome when no library is open.

use super::{Thumb, VaultApp, format_label};
use crate::programs;
use crate::icons::{self, Icon};
use crate::style;
use egui::{Color32, FontId, Margin, Rect, RichText, Sense, Stroke, pos2, vec2};
use vault_core::GroupMode;

fn formats_text(formats: &[String]) -> String {
    formats.iter().map(|f| format_label(f)).collect::<Vec<_>>().join(" · ")
}

impl VaultApp {
    pub(super) fn welcome(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() / 2.0 - 230.0).max(20.0));
            style::card().inner_margin(Margin::same(28)).show(ui, |ui| {
                ui.set_width(480.0);
                ui.vertical_centered(|ui| {
                    if let Some(l) = &style::lockup(ui.ctx()) {
                        let (rect, _) = ui.allocate_exact_size(vec2(366.0, 72.0), egui::Sense::hover());
                        style::paint_lockup(ui, l, rect);
                    }
                    ui.add_space(8.0);
                    ui.label(RichText::new(t!("Willkommen bei FormPly3D Vault", "Welcome to FormPly3D Vault")).size(20.0).strong());
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(t!(
                            "Wähle den Ordner, in dem deine 3D-Druck-Dateien liegen. Der Vault liest ihn ein, erstellt Vorschaubilder und ordnet alles nach Kategorien. Deine Dateien bleiben, wo sie sind.",
                            "Choose the folder that holds your 3D printing files. The Vault reads it, makes previews and sorts everything into categories. Your files stay where they are."
                        ))
                        .color(style::pal().text_dim),
                    );
                    ui.add_space(14.0);
                    let sel = if self.prefs.mode == GroupMode::PerFolder { 0 } else { 1 };
                    if let Some(i) = style::segmented(ui, &[t!("Ein Ordner = ein Modell", "One folder = one model"), t!("Jede Datei einzeln", "Every file on its own")], sel) {
                        self.prefs.mode = if i == 0 { GroupMode::PerFolder } else { GroupMode::PerFile };
                    }
                    ui.add_space(14.0);
                    if style::main_button(ui, t!("Bibliotheksordner wählen …", "Choose the library folder …"), true) {
                        self.pick_library();
                    }
                });
            });
        });
    }

    pub(super) fn tile(&mut self, ui: &mut egui::Ui, idx: usize, rect: Rect, ctx: &egui::Context) {
        let m = self.rows[idx].clone();
        self.ensure_thumb(&m);
        let resp = ui.interact(rect, egui::Id::unique(("tile", m.id)), Sense::click());
        let selected = self.selected.contains(&m.id);
        let p = ui.painter();
        let shadow = Rect::from_min_size(rect.min + vec2(0.0, 2.0), rect.size());
        p.rect_filled(shadow, 14.0, Color32::from_black_alpha(if resp.hovered() { 22 } else { 12 }));
        p.rect(rect, 14.0, style::pal().panel, if selected { Stroke::new(2.0, style::pal().accent) } else { Stroke::new(1.0, style::pal().line) }, egui::StrokeKind::Inside);
        let side = rect.width() - 16.0;
        let pic = Rect::from_min_size(rect.min + vec2(8.0, 8.0), vec2(side, side));
        p.rect_filled(pic, 10.0, style::pal().thumb_bg);
        match self.thumbs.get(&m.id) {
            Some(Thumb::Ready(t)) => {
                let [w, h] = t.resolution();
                let s = (pic.width() - 8.0) / (w.max(h) as f32);
                let r = Rect::from_center_size(pic.center(), vec2(w as f32 * s, h as f32 * s));
                p.image(t.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            Some(Thumb::Pending) => {
                icons::paint(p, Rect::from_center_size(pic.center(), vec2(34.0, 34.0)), Icon::Cube, style::pal().ghost);
            }
            _ => {
                icons::paint(p, Rect::from_center_size(pic.center() - vec2(0.0, 10.0), vec2(40.0, 40.0)), Icon::Cube, style::pal().ghost);
                p.text(pic.center() + vec2(0.0, 24.0), egui::Align2::CENTER_CENTER, formats_text(&m.formats), FontId::proportional(12.0), style::pal().text_dim);
            }
        }
        // favourite star in the corner of the picture
        let star = Rect::from_min_size(pos2(pic.right() - 30.0, pic.top() + 6.0), vec2(24.0, 24.0));
        let star_resp = ui.interact(star, egui::Id::unique(("star", m.id)), Sense::click());
        if m.favorite {
            icons::paint(ui.painter(), star, Icon::StarFilled, style::pal().star);
        } else if resp.hovered() || star_resp.hovered() {
            icons::paint(ui.painter(), star, Icon::Star, if star_resp.hovered() { style::pal().star } else { style::pal().text_dim });
        }
        if star_resp.clicked() {
            self.toggle_favorite(m.id, !m.favorite);
            return;
        }
        let p = ui.painter();
        let tx = rect.left() + 12.0;
        let w = rect.width() - 24.0;
        let name = Self::elide(ui, &m.name, FontId::proportional(13.5), w);
        p.text(pos2(tx, pic.bottom() + 8.0), egui::Align2::LEFT_TOP, name, FontId::proportional(13.5), style::pal().text);
        let mut info = formats_text(&m.formats);
        if m.parts > 1 {
            info = tf!("{} Teile · {info}", "{} parts · {info}", m.parts);
        }
        if !m.category.is_empty() {
            info = format!("{} · {info}", m.category.last().cloned().unwrap_or_default());
        }
        let info = Self::elide(ui, &info, FontId::proportional(11.5), w);
        p.text(pos2(tx, pic.bottom() + 28.0), egui::Align2::LEFT_TOP, info, FontId::proportional(11.5), style::pal().text_dim);

        if resp.clicked() {
            let (ctrl, shift) = ctx.input(|i| (i.modifiers.command, i.modifiers.shift));
            if shift && let Some(a) = self.anchor {
                let (lo, hi) = (a.min(idx), a.max(idx));
                if !ctrl {
                    self.selected.clear();
                }
                for r in &self.rows[lo..=hi.min(self.rows.len() - 1)] {
                    self.selected.insert(r.id);
                }
            } else if ctrl {
                if !self.selected.remove(&m.id) {
                    self.selected.insert(m.id);
                }
                self.anchor = Some(idx);
            } else {
                self.selected.clear();
                self.selected.insert(m.id);
                self.anchor = Some(idx);
            }
            self.load_detail();
        }
        if resp.double_clicked() {
            self.open_in_slicer(m.id, ctx);
        }
        egui::Popup::context_menu(&resp).id(egui::Id::unique(("menu", m.id))).show(|ui| {
            // no selection change here: opening the detail panel would reflow the tiles
            // under the open menu
            ui.set_min_width(230.0);
            if style::menu_row(ui, Icon::Slicer, t!("Im Slicer öffnen", "Open in the slicer"), "") {
                self.open_in_slicer(m.id, ctx);
            }
            if style::menu_row(ui, Icon::Cube, t!("In FormPly3D öffnen", "Open in FormPly3D"), "") {
                self.open_in_formply(m.id, ctx);
            }
            if style::menu_row(ui, Icon::Reveal, programs::reveal_label(), "") {
                self.reveal_model(m.id);
            }
            ui.separator();
            let (star, label) = if m.favorite { (Icon::StarFilled, t!("Favorit entfernen", "Remove from favourites")) } else { (Icon::Star, t!("Als Favorit markieren", "Mark as favourite")) };
            if style::menu_row(ui, star, label, "") {
                self.toggle_favorite(m.id, !m.favorite);
            }
            if m.key.starts_with("d:")
                && m.parts > 1
                && self.prefs.mode == GroupMode::PerFolder
                && style::menu_row(ui, Icon::Split, t!("In Einzelmodelle aufteilen", "Split into single models"), "")
            {
                self.split(m.id, ctx);
            }
            let folder = m.category.join("/");
            let last = m.category.last().cloned().unwrap_or_default();
            if m.key.starts_with("f:")
                && self.split.contains(&folder)
                && style::menu_row(ui, Icon::Join, &tf!("„{last}“ wieder als ein Modell", "Make “{last}” one model again"), "")
            {
                self.join(&folder, ctx);
            }
        });
    }

    pub(super) fn grid(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if self.rows.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space((ui.available_height() / 2.0 - 40.0).max(0.0));
                if self.refreshing && self.total == 0 {
                    ui.add(egui::Spinner::new().size(26.0).color(style::pal().accent));
                    ui.add_space(8.0);
                    ui.label(RichText::new(t!("Bibliothek wird eingelesen …", "Reading the library …")).size(15.0).color(style::pal().text));
                    let (text, frac) = self.progress_text();
                    ui.label(RichText::new(text).size(13.0).color(style::pal().text_dim));
                    if let Some(f) = frac {
                        ui.add_space(6.0);
                        ui.add(egui::ProgressBar::new(f).desired_width(320.0).desired_height(6.0).fill(style::pal().accent));
                    }
                    ui.add_space(4.0);
                    let hint = if self.network {
                        t!(
                            "Beim ersten Mal über das Netzwerk kann das eine Weile dauern. Danach liest der Vault nur noch Neues.",
                            "The first time over the network this can take a while. After that the Vault only reads what is new."
                        )
                    } else {
                        t!("Beim ersten Mal kann das bei großen Bibliotheken eine Weile dauern.", "The first time this can take a while for big libraries.")
                    };
                    ui.label(RichText::new(hint).size(12.0).color(style::pal().text_dim));
                } else if self.total == 0 {
                    ui.label(
                        RichText::new(t!("Im Bibliotheksordner sind noch keine 3D-Dateien.", "There are no 3D files in the library folder yet."))
                            .size(15.0)
                            .color(style::pal().text_dim),
                    );
                } else {
                    ui.label(RichText::new(t!("Keine Modelle für diese Auswahl.", "No models for this selection.")).size(15.0).color(style::pal().text_dim));
                }
            });
            return;
        }
        let gap = 14.0;
        let tile_w = self.prefs.tile;
        let width = ui.available_width() - 4.0;
        let cols = ((width + gap) / (tile_w + gap)).floor().max(1.0) as usize;
        let tile_w = ((width + gap) / cols as f32 - gap).max(100.0);
        let tile_h = tile_w + 38.0;
        let n_rows = self.rows.len().div_ceil(cols);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, tile_h + gap - ui.spacing().item_spacing.y, n_rows, |ui, range| {
            for r in range {
                let (row_rect, _) = ui.allocate_exact_size(vec2(width, tile_h + gap - ui.spacing().item_spacing.y), Sense::hover());
                for c in 0..cols {
                    let idx = r * cols + c;
                    if idx >= self.rows.len() {
                        break;
                    }
                    let rect = Rect::from_min_size(row_rect.min + vec2(c as f32 * (tile_w + gap), 0.0), vec2(tile_w, tile_h));
                    self.tile(ui, idx, rect, &ctx);
                    if idx >= self.rows.len() {
                        return; // the list changed under us (favourite toggled)
                    }
                }
            }
        });
    }
}
