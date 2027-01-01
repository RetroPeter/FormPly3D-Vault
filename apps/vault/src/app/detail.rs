//! The panel on the right: the chosen model, or what to do with several chosen ones.

use super::{Thumb, VaultApp, format_label, formply_opens, size_text, slicer_takes};
use crate::icons::{self, Icon};
use crate::programs;
use crate::style;
use egui::{Color32, FontId, Margin, Rect, RichText, Sense, Stroke, pos2, vec2};
use vault_core::{GroupMode, Kind, ModelRow};

fn time_text(s: u64) -> String {
    let (h, m) = (s / 3600, (s % 3600) / 60);
    if h > 0 { format!("{h} h {m} min") } else { format!("{m} min") }
}

fn decimal(v: f32, unit: &str) -> String {
    let s = format!("{v} {unit}");
    if crate::i18n::english() { s } else { s.replace('.', ",") }
}

/// The name of a file kind in the window's language.
fn kind_label(k: Kind) -> &'static str {
    match k {
        Kind::Image => t!("Bild", "Picture"),
        Kind::Document => t!("Dokument", "Document"),
        Kind::Archive => t!("Archiv", "Archive"),
        Kind::Other => t!("Datei", "File"),
        k => k.label(),
    }
}

impl VaultApp {
    pub(super) fn detail_panel(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if self.selected.is_empty() {
            return;
        }
        egui::Panel::right("detail")
            .resizable(false)
            .exact_size(390.0)
            .frame(style::card().inner_margin(Margin::same(14)).outer_margin(Margin { left: 4, right: 16, top: 8, bottom: 4 }))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    if self.selected.len() > 1 {
                        self.batch_panel(ui, &ctx);
                    } else if self.detail.is_some() {
                        self.single_panel(ui, &ctx);
                    }
                });
            });
    }

    fn batch_panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let ids: Vec<i64> = self.selected.iter().copied().collect();
        ui.horizontal(|ui| {
            ui.label(RichText::new(tf!("{} Modelle ausgewählt", "{} models selected", ids.len())).size(18.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icons::button(ui, Icon::Cancel, t!("Auswahl aufheben (Esc)", "Clear the selection (Esc)"), false) {
                    self.close_detail();
                }
            });
        });
        ui.add_space(10.0);
        style::dim(ui, t!("Tag für alle hinzufügen", "Add a tag to all"));
        let r = ui.add(egui::TextEdit::singleline(&mut self.tag_input).hint_text(t!("Tag eingeben, Enter", "Type a tag, Enter")).desired_width(f32::INFINITY));
        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.tag_input.trim().is_empty() {
            let t = std::mem::take(&mut self.tag_input);
            if let Some(lib) = &mut self.lib {
                let _ = lib.add_tag(&ids, &t);
            }
            self.say(tf!("Tag „{}“ für {} Modelle", "Tag “{}” for {} models", t.trim(), ids.len()), ctx);
            self.reload();
            r.request_focus();
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button(t!("Alle als Favorit", "All as favourites")).clicked() {
                if let Some(lib) = &mut self.lib {
                    for id in &ids {
                        let _ = lib.set_favorite(*id, true);
                    }
                }
                self.reload();
            }
            if ui.button(t!("Favorit entfernen", "Remove from favourites")).clicked() {
                if let Some(lib) = &mut self.lib {
                    for id in &ids {
                        let _ = lib.set_favorite(*id, false);
                    }
                }
                self.reload();
            }
        });
        // tags all of them share can be removed together
        let rows: Vec<&ModelRow> = self.rows.iter().filter(|r| self.selected.contains(&r.id)).collect();
        let mut common: Vec<String> = rows.first().map(|r| r.tags.clone()).unwrap_or_default();
        common.retain(|t| rows.iter().all(|r| r.tags.contains(t)));
        if !common.is_empty() {
            ui.add_space(10.0);
            style::dim(ui, t!("Gemeinsame Tags (Klick entfernt bei allen)", "Shared tags (a click removes it from all)"));
            ui.horizontal_wrapped(|ui| {
                for t in common {
                    if style::chip(ui, &format!("{t}  ×"), style::pal().accent_soft, style::pal().accent).interact(Sense::click()).clicked() {
                        if let Some(lib) = &mut self.lib {
                            let _ = lib.remove_tag(&ids, &t);
                        }
                        self.reload();
                    }
                }
            });
        }
    }

    fn single_panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(d) = self.detail.clone() else { return };
        let id = d.row.id;
        // the model, turnable with the mouse
        let side = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(vec2(side, side), Sense::drag());
        ui.painter().rect_filled(rect, 12.0, style::pal().thumb_bg);
        let tex = match &self.view {
            Some((vid, t)) if *vid == id => Some(t.clone()),
            _ => match self.thumbs.get(&id) {
                Some(Thumb::Ready(t)) => Some(t.clone()),
                _ => None,
            },
        };
        if let Some(t) = tex {
            let [w, h] = t.resolution();
            let s = (rect.width() - 8.0) / w.max(h) as f32;
            ui.painter().image(
                t.id(),
                Rect::from_center_size(rect.center(), vec2(w as f32 * s, h as f32 * s)),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            icons::paint(ui.painter(), Rect::from_center_size(rect.center(), vec2(48.0, 48.0)), Icon::Cube, style::pal().ghost);
        }
        // a box top right with star and close: a normal pointer there, no turning
        let close = Rect::from_min_size(pos2(rect.right() - 42.0, rect.top() + 8.0), vec2(34.0, 34.0));
        let star = Rect::from_min_size(pos2(close.left() - 36.0, close.top()), vec2(34.0, 34.0));
        let buttons = Rect::from_min_max(star.min - vec2(4.0, 4.0), close.max + vec2(4.0, 4.0));
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let over_buttons = pointer.is_some_and(|p| buttons.contains(p));
        let pressed_on_buttons = ctx.input(|i| i.pointer.press_origin()).is_some_and(|p| buttons.contains(p));

        // a design turns once its view is there: only a newer one carries a mesh to draw it from
        let can_turn = d.files.iter().any(|f| vault_render::can_render(&f.rel)) || self.view.as_ref().is_some_and(|(vid, _)| *vid == id);
        if can_turn {
            if resp.dragged() && !pressed_on_buttons {
                let dl = resp.drag_delta();
                if dl != egui::Vec2::ZERO {
                    self.view_angle.0 -= dl.x * 0.6;
                    self.view_angle.1 = (self.view_angle.1 + dl.y * 0.4).clamp(-20.0, 89.0);
                    self.view_auto = false;
                    self.request_view(true);
                }
                ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
            } else if resp.hovered() && !over_buttons {
                ctx.set_cursor_icon(egui::CursorIcon::Grab);
            }
            // mouse let go: the same angle again, now sharp
            if resp.drag_stopped() && !pressed_on_buttons {
                self.request_view(false);
            }
            ui.painter().text(
                rect.left_bottom() + vec2(10.0, -10.0),
                egui::Align2::LEFT_BOTTOM,
                t!("Ziehen zum Drehen", "Drag to turn"),
                FontId::proportional(11.0),
                style::pal().text_dim,
            );
        }
        ui.painter().rect_filled(buttons, 12.0, style::pal().panel.gamma_multiply(215.0 / 255.0));
        ui.painter().rect_stroke(buttons, 12.0, Stroke::new(1.0, style::pal().line), egui::StrokeKind::Inside);
        let cr = ui.interact(close, egui::Id::unique("detail-close"), Sense::click()).on_hover_text(t!("Schließen (Esc)", "Close (Esc)"));
        if cr.hovered() {
            ui.painter().rect_filled(close, 9.0, style::pal().accent_soft);
        }
        icons::draw(ui.painter(), close.shrink(8.0), Icon::Cancel, if cr.hovered() { icons::State::Active } else { icons::State::Normal });
        if cr.clicked() {
            self.close_detail();
            return;
        }
        let sr = ui.interact(star, egui::Id::unique("detail-star"), Sense::click()).on_hover_text(if d.row.favorite {
            t!("Favorit entfernen", "Remove from favourites")
        } else {
            t!("Als Favorit markieren", "Mark as favourite")
        });
        if sr.hovered() {
            ui.painter().rect_filled(star, 9.0, style::pal().panel_soft);
        }
        icons::paint(
            ui.painter(),
            star.shrink(5.0),
            if d.row.favorite { Icon::StarFilled } else { Icon::Star },
            if d.row.favorite || sr.hovered() { style::pal().star } else { style::pal().icon },
        );
        if sr.clicked() {
            self.toggle_favorite(id, !d.row.favorite);
        }
        if over_buttons {
            ctx.set_cursor_icon(if cr.hovered() || sr.hovered() { egui::CursorIcon::PointingHand } else { egui::CursorIcon::Default });
        }

        ui.add_space(10.0);
        ui.label(RichText::new(&d.row.name).size(19.0).strong());
        if !d.row.category.is_empty() {
            style::dim(ui, d.row.category.join(" › "));
        }
        let mut facts = vec![size_text(d.row.bytes)];
        if d.row.parts > 1 {
            facts.insert(0, tf!("{} Teile", "{} parts", d.row.parts));
        }
        facts.push(d.row.formats.iter().map(|f| format_label(f)).collect::<Vec<_>>().join(", "));
        style::dim(ui, facts.join(" · "));
        ui.add_space(8.0);

        let slicer_name = self.slicer_exe().map(|s| s.0).unwrap_or_else(|| "Slicer".into());
        let for_slicer = d.files.iter().any(|f| slicer_takes(f.kind));
        let for_formply = d.files.iter().any(|f| formply_opens(f.kind));
        ui.horizontal_wrapped(|ui| {
            if for_slicer && style::main_button(ui, &tf!("In {slicer_name} öffnen", "Open in {slicer_name}"), true) {
                self.open_in_slicer(id, ctx);
            }
            if for_formply
                && ui
                    .add_enabled(self.formply.is_some(), egui::Button::new(t!("In FormPly3D öffnen", "Open in FormPly3D")))
                    .on_disabled_hover_text(t!("FormPly3D nicht gefunden", "FormPly3D not found"))
                    .clicked()
            {
                self.open_in_formply(id, ctx);
            }
            if icons::button(ui, Icon::Reveal, programs::reveal_label(), false) {
                self.reveal_model(id);
            }
            if icons::button(ui, Icon::Trash, self.removal().model_tip(), false) {
                // looked at once here, not in every frame of the question (a NAS can be slow)
                let subfolders = d.row.key.strip_prefix("d:").zip(self.lib.as_ref()).is_some_and(|(f, lib)| {
                    std::fs::read_dir(lib.path_of(f)).is_ok_and(|rd| {
                        rd.flatten().any(|e| e.file_type().is_ok_and(|t| t.is_dir()) && !vault_core::kinds::is_ignored(&e.file_name().to_string_lossy()))
                    })
                });
                self.model_delete = Some((id, subfolders));
            }
        });

        // tags
        ui.add_space(12.0);
        ui.label(RichText::new("Tags").strong());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
            for t in &d.row.tags {
                if style::chip(ui, &format!("{t}  ×"), style::pal().accent_soft, style::pal().accent).interact(Sense::click()).on_hover_text(t!("Entfernen", "Remove")).clicked() {
                    if let Some(lib) = &mut self.lib {
                        let _ = lib.remove_tag(&[id], t);
                    }
                    self.reload();
                    return;
                }
            }
        });
        let r = ui.add(
            egui::TextEdit::singleline(&mut self.tag_input)
                .hint_text(t!("Tag hinzufügen, Enter (mehrere mit Komma)", "Add a tag, Enter (several with commas)"))
                .desired_width(f32::INFINITY),
        );
        if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.tag_input.trim().is_empty() {
            let input = std::mem::take(&mut self.tag_input);
            if let Some(lib) = &mut self.lib {
                for t in input.split(',') {
                    let _ = lib.add_tag(&[id], t);
                }
            }
            self.reload();
            r.request_focus();
        }
        // suggestions: existing tags that start like the input
        if !self.tag_input.trim().is_empty() {
            let typed = self.tag_input.trim().to_lowercase();
            let sugg: Vec<String> =
                self.tags.iter().map(|(t, _)| t.clone()).filter(|t| t.to_lowercase().starts_with(&typed) && !d.row.tags.contains(t)).take(6).collect();
            ui.horizontal_wrapped(|ui| {
                for s in sugg {
                    if style::chip(ui, &s, style::pal().panel_soft, style::pal().text).interact(Sense::click()).clicked() {
                        if let Some(lib) = &mut self.lib {
                            let _ = lib.add_tag(&[id], &s);
                        }
                        self.tag_input.clear();
                        self.reload();
                    }
                }
            });
        }

        // note
        ui.add_space(12.0);
        ui.label(RichText::new(t!("Notiz", "Note")).strong());
        let r = ui.add(
            egui::TextEdit::multiline(&mut self.note)
                .hint_text(t!("Druckeinstellungen, Erfahrungen, Quelle …", "Print settings, experience, source …"))
                .desired_rows(3)
                .desired_width(f32::INFINITY),
        );
        if r.lost_focus() && self.note != d.note {
            if let Some(lib) = &mut self.lib {
                let _ = lib.set_note(id, &self.note);
            }
            self.reload();
        }

        // print data from 3MF / G-code
        if let Some(info) = d.files.iter().find_map(|f| f.info.clone()) {
            let mut lines: Vec<(&str, String)> = Vec::new();
            if let Some(v) = &info.printer {
                lines.push((t!("Drucker", "Printer"), v.clone()));
            }
            if let Some(v) = &info.material {
                lines.push(("Material", v.clone()));
            }
            if let Some(v) = info.nozzle_mm {
                lines.push((t!("Düse", "Nozzle"), decimal(v, "mm")));
            }
            if let Some(v) = info.layer_mm {
                lines.push((t!("Schicht", "Layer"), decimal(v, "mm")));
            }
            if let Some(v) = info.time_s {
                lines.push((t!("Druckzeit", "Print time"), time_text(v)));
            }
            if let Some(v) = info.filament_g {
                lines.push(("Filament", decimal((v * 10.0).round() / 10.0, "g")));
            }
            if let Some(v) = &info.designer {
                lines.push((t!("Urheber", "Designer"), v.clone()));
            }
            if !lines.is_empty() {
                ui.add_space(12.0);
                ui.label(RichText::new(t!("Druckdaten", "Print data")).strong());
                egui::Grid::new("print").num_columns(2).spacing(vec2(12.0, 4.0)).show(ui, |ui| {
                    for (k, v) in lines {
                        style::dim(ui, k);
                        ui.label(v);
                        ui.end_row();
                    }
                });
            }
        }

        // files
        ui.add_space(12.0);
        ui.label(RichText::new(tf!("Dateien ({})", "Files ({})", d.files.len())).strong());
        let Some(lib) = &self.lib else { return };
        let mut set_cover: Option<Option<String>> = None;
        for f in &d.files {
            ui.horizontal(|ui| {
                style::chip(ui, kind_label(f.kind), style::pal().panel_soft, style::pal().text_dim);
                let name = Self::elide(ui, f.file_name(), FontId::proportional(13.0), ui.available_width() - 110.0);
                let r = ui.add(egui::Label::new(name).sense(Sense::click())).on_hover_text(tf!(
                    "{}\n{}\nKlick: {}",
                    "{}\n{}\nClick: {}",
                    f.rel,
                    size_text(f.size),
                    programs::reveal_label()
                ));
                if r.clicked() {
                    let _ = programs::reveal(&lib.path_of(&f.rel));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    style::dim(ui, size_text(f.size));
                    if f.kind == Kind::Image {
                        let is_cover = d.row.cover.as_deref() == Some(f.rel.as_str());
                        if is_cover {
                            style::chip(ui, t!("Titelbild", "Cover"), style::pal().accent_soft, style::pal().accent);
                        } else if ui.small_button(t!("Titelbild", "Cover")).clicked() {
                            set_cover = Some(Some(f.rel.clone()));
                        }
                    }
                });
            });
        }
        if let Some(c) = set_cover {
            if let Some(lib) = &mut self.lib {
                let _ = lib.set_cover(id, c.as_deref());
            }
            self.thumbs.remove(&id);
            self.reload();
        }

        // folder: split into single models, or join back
        ui.add_space(14.0);
        let folder = d.row.category.join("/");
        let last = d.row.category.last().cloned().unwrap_or_default();
        if self.prefs.mode == GroupMode::PerFolder && d.row.key.starts_with("d:") && d.row.parts > 1 {
            if ui
                .add(egui::Button::new(t!("In Einzelmodelle aufteilen", "Split into single models")))
                .on_hover_text(t!(
                    "Jede Datei dieses Ordners wird ein eigenes Modell; die Tags übernehmen alle.",
                    "Every file of this folder becomes a model of its own; all of them keep the tags."
                ))
                .clicked()
            {
                self.split(id, ctx);
            }
        } else if d.row.key.starts_with("f:")
            && self.split.contains(&folder)
            && ui.button(tf!("„{last}“ wieder als ein Modell", "Make “{last}” one model again")).clicked()
        {
            self.join(&folder, ctx);
        }
    }
}
