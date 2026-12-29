//! The bars around the tiles: the top bar, the side bar with library, categories and tags, and
//! the status bar.

use super::{Nav, Thumb, VaultApp, format_label, thousands};
use crate::icons::{self, Icon};
use crate::prefs::{SIDEBAR_MAX, SIDEBAR_MIN};
use crate::style;
use egui::{FontId, Margin, Rect, RichText, Sense, Stroke, vec2};
use vault_core::Sort;

const SEARCH_ID: &str = "vault-search";

fn sort_label(s: Sort) -> &'static str {
    match s {
        Sort::Name => t!("Name", "Name"),
        Sort::Added => t!("Neueste zuerst", "Newest first"),
        Sort::Updated => t!("Zuletzt geändert", "Recently changed"),
        Sort::Size => t!("Größe", "Size"),
        Sort::Category => t!("Kategorie", "Category"),
    }
}

impl VaultApp {
    /// The top: the lockup with the program's menu (left), the title pill with the library's
    /// name, the search and the sort menu “⋯” (middle), sync, settings and info (right).
    pub(super) fn top_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("top").frame(egui::Frame::new().fill(style::pal().view_top).inner_margin(Margin { left: 16, right: 16, top: 10, bottom: 10 })).show(ui, |ui| {
            ui.horizontal(|ui| {
                self.lockup_button(ui);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    // the same order as in FormPly3D (right to left: info, settings, cloud)
                    if Self::card_button(ui, |ui| icons::button(ui, Icon::Info, t!("Über FormPly3D Vault", "About FormPly3D Vault"), self.about_open)) {
                        self.about_open = !self.about_open;
                    }
                    if Self::card_button(ui, |ui| icons::button(ui, Icon::Settings, t!("Einstellungen", "Settings"), self.settings_open)) {
                        self.settings_open = !self.settings_open;
                    }
                    if Self::card_button(ui, |ui| self.sync.button(ui, self.sync_open)) {
                        self.sync_open = !self.sync_open;
                    }
                    if self.lib.is_some() {
                        // centred in the room between the lockup and the buttons (by its width last
                        // frame), laid out left to right in its own area
                        let id = egui::Id::unique("title-pill");
                        let room = ui.available_rect_before_wrap();
                        let width = ui.ctx().data(|d| d.get_temp::<f32>(id)).unwrap_or(room.width()).min(room.width());
                        let rect = Rect::from_center_size(room.center(), vec2(width, room.height()));
                        let builder = egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center));
                        let shown = ui.scope_builder(builder, |ui| self.title_pill(ui)).inner.rect.width();
                        if shown != width {
                            ui.ctx().data_mut(|d| d.insert_temp(id, shown));
                            ui.ctx().request_repaint();
                        }
                    }
                });
            });
        });
    }

    /// A card in the top bar. It has no shadow: the bar would cut one off at its lower edge.
    fn bar_card() -> egui::Frame {
        style::card().shadow(egui::Shadow::NONE)
    }

    /// An icon button on a small white card, as on the rails of FormPly3D.
    fn card_button(ui: &mut egui::Ui, button: impl FnOnce(&mut egui::Ui) -> bool) -> bool {
        Self::bar_card().corner_radius(12.0).inner_margin(Margin::same(2)).show(ui, button).inner
    }

    /// The lockup, which opens the program's menu.
    fn lockup_button(&mut self, ui: &mut egui::Ui) {
        let (rect, resp) = ui.allocate_exact_size(vec2(236.0, 52.0), Sense::click());
        let p = ui.painter();
        p.add(Self::bar_card().inner_margin(Margin::ZERO).paint(rect));
        p.rect_stroke(rect, 14.0, Stroke::new(1.0, if resp.hovered() { style::pal().accent } else { style::pal().line }), egui::StrokeKind::Inside);
        if let Some(l) = &style::lockup(ui.ctx()) {
            style::paint_lockup(ui, l, Rect::from_min_size(rect.min + vec2(8.0, 6.0), vec2(203.0, 40.0)));
        }
        let c = egui::pos2(rect.right() - 14.0, rect.center().y);
        p.add(egui::Shape::line(vec![c + vec2(-4.0, -2.0), c + vec2(0.0, 2.0), c + vec2(4.0, -2.0)], Stroke::new(2.0, style::pal().text_dim)));
        let resp = resp.on_hover_text(t!("Bibliothek, Einstellungen, Tastenkürzel …", "Library, settings, shortcuts …"));
        egui::Popup::menu(&resp).align(egui::RectAlign::BOTTOM_START).gap(6.0).show(|ui| {
            ui.set_min_width(260.0);
            if style::menu_row(ui, Icon::Folder, t!("Bibliotheksordner wählen …", "Choose the library folder …"), "") {
                self.pick_library();
            }
            if self.lib.is_some() && style::menu_row(ui, Icon::Refresh, t!("Neu einlesen", "Read again"), "F5") {
                self.start_refresh();
            }
            ui.separator();
            if style::menu_row(ui, Icon::Keyboard, t!("Tastenkürzel", "Keyboard shortcuts"), "F1") {
                self.keys_open = true;
            }
            if style::menu_row(ui, Icon::Settings, t!("Einstellungen", "Settings"), "") {
                self.settings_open = true;
            }
            if style::menu_row(ui, Icon::Info, t!("Über FormPly3D Vault", "About FormPly3D Vault"), "") {
                self.about_open = true;
            }
        });
    }

    /// The title pill: the library's name, the search and “⋯” with the order of the tiles.
    /// Returns where it was drawn.
    fn title_pill(&mut self, ui: &mut egui::Ui) -> egui::Response {
        let name = self.prefs.library.as_ref().and_then(|r| r.file_name()).map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        Self::bar_card().corner_radius(24.0).inner_margin(Margin { left: 16, right: 6, top: 5, bottom: 5 }).show(ui, |ui| {
            ui.horizontal(|ui| {
                // as high as the “⋯” button from the start: the name and the search field are
                // then centred in the pill, not in a lower row that the button stretches later
                ui.set_min_height(36.0);
                ui.label(RichText::new(name).strong().size(15.5));
                ui.add_space(6.0);
                let search = ui.add(
                    egui::TextEdit::singleline(&mut self.query.text)
                        .id(egui::Id::unique(SEARCH_ID))
                        .hint_text(t!("Modelle, Tags, Notizen suchen", "Search models, tags, notes"))
                        .desired_width(320.0),
                );
                if self.focus_search {
                    search.request_focus();
                    self.focus_search = false;
                }
                if search.changed() {
                    self.reload();
                }
                if !self.query.text.is_empty() && icons::button(ui, Icon::Cancel, t!("Suche leeren", "Clear the search"), false) {
                    self.query.text.clear();
                    self.reload();
                }
                if self.refreshing {
                    ui.add(egui::Spinner::new().size(18.0).color(style::pal().accent)).on_hover_text(t!("Bibliothek wird eingelesen …", "Reading the library …"));
                }
                let (rect, menu) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::click());
                if menu.hovered() {
                    ui.painter().rect_filled(rect, 10.0, style::pal().panel_soft);
                }
                icons::draw(ui.painter(), rect.shrink(6.0), Icon::Dots, icons::State::Normal);
                let menu = menu.on_hover_text(t!("Reihenfolge, neu einlesen", "Order, read again"));
                egui::Popup::menu(&menu).align(egui::RectAlign::BOTTOM_END).gap(6.0).show(|ui| self.sort_menu(ui));
            });
        })
        .response
    }

    /// The order of the tiles, and reading the library again.
    fn sort_menu(&mut self, ui: &mut egui::Ui) {
        ui.set_min_width(220.0);
        ui.label(RichText::new(t!("Sortieren nach", "Sort by")).size(11.0).color(style::pal().text_dim));
        let before = (self.query.sort, self.query.descending);
        for s in [Sort::Name, Sort::Added, Sort::Updated, Sort::Size, Sort::Category] {
            ui.radio_value(&mut self.query.sort, s, sort_label(s));
        }
        ui.separator();
        ui.checkbox(&mut self.query.descending, t!("Absteigend", "Descending"));
        if before != (self.query.sort, self.query.descending) {
            self.prefs.sort = self.query.sort;
            self.prefs.descending = self.query.descending;
            self.prefs.save();
            self.reload();
        }
        ui.separator();
        if !self.refreshing && style::menu_row(ui, Icon::Refresh, t!("Bibliothek neu einlesen", "Read the library again"), "F5") {
            self.start_refresh();
        }
    }

    /// `count` None: not known yet (shown as "–").
    fn nav_item(ui: &mut egui::Ui, icon: Icon, text: &str, count: Option<usize>, active: bool) -> bool {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
        if active || resp.hovered() {
            ui.painter().rect_filled(rect, 8.0, if active { style::pal().accent_soft } else { style::pal().panel_soft });
        }
        let col = if active { style::pal().accent } else { style::pal().text };
        icons::draw(
            ui.painter(),
            Rect::from_center_size(rect.left_center() + vec2(17.0, 0.0), vec2(22.0, 22.0)),
            icon,
            if active { icons::State::Active } else { icons::State::Normal },
        );
        ui.painter().text(rect.left_center() + vec2(36.0, 0.0), egui::Align2::LEFT_CENTER, text, FontId::proportional(13.5), col);
        ui.painter().text(rect.right_center() - vec2(8.0, 0.0), egui::Align2::RIGHT_CENTER, count.map_or("–".into(), |n| n.to_string()), FontId::proportional(12.0), style::pal().text_dim);
        resp.clicked()
    }

    fn section(ui: &mut egui::Ui, text: &str) {
        ui.add_space(12.0);
        ui.label(RichText::new(text).size(11.0).strong().color(style::pal().text_dim));
        ui.add_space(2.0);
    }

    pub(super) fn side_bar(&mut self, ui: &mut egui::Ui) {
        let resp = egui::Panel::left("side")
            .resizable(true)
            .default_size(self.prefs.sidebar)
            .size_range(SIDEBAR_MIN..=SIDEBAR_MAX)
            .frame(style::card().inner_margin(Margin::same(12)).outer_margin(Margin { left: 16, right: 4, top: 8, bottom: 4 }))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    Self::section(ui, t!("BIBLIOTHEK", "LIBRARY"));
                    let mut changed = false;
                    for (nav, icon, text, n) in [
                        (Nav::All, Icon::Templates, t!("Alle Modelle", "All models"), Some(self.total)),
                        (Nav::Favorites, Icon::Star, t!("Favoriten", "Favourites"), Some(self.favorites)),
                        (Nav::Duplicates, Icon::Copies, t!("Duplikate", "Duplicates"), self.duplicates.scanned_at.map(|_| self.duplicates.groups.len())),
                    ] {
                        let active = self.nav == nav
                            && (nav != Nav::All || (self.query.category.is_empty() && self.query.tags.is_empty() && self.query.formats.is_empty()));
                        if Self::nav_item(ui, icon, text, n, active) {
                            self.nav = nav;
                            // the duplicates open without a model beside them
                            if nav == Nav::Duplicates {
                                self.selected.clear();
                            }
                            if nav == Nav::All {
                                self.query.category.clear();
                                self.query.tags.clear();
                                self.query.formats.clear();
                            }
                            changed = true;
                        }
                    }

                    if !self.categories.is_empty() {
                        Self::section(ui, t!("KATEGORIEN", "CATEGORIES"));
                        changed |= self.category_tree(ui);
                    }

                    if !self.tags.is_empty() {
                        Self::section(ui, "TAGS");
                        let items: Vec<(String, bool)> =
                            self.tags.iter().map(|(t, n)| (format!("{t}  {n}"), self.query.tags.iter().any(|x| x.eq_ignore_ascii_case(t)))).collect();
                        let mut hit = None;
                        style::chip_rows(ui, &items, |i| hit = Some(i));
                        if let Some(i) = hit {
                            let t = self.tags[i].0.clone();
                            if items[i].1 {
                                self.query.tags.retain(|x| !x.eq_ignore_ascii_case(&t));
                            } else {
                                self.query.tags.push(t);
                            }
                            if self.nav == Nav::Duplicates {
                                self.nav = Nav::All;
                            }
                            changed = true;
                        }
                    }

                    Self::section(ui, t!("FORMATE", "FORMATS"));
                    const FORMATS: [&str; 7] = ["STL", "3MF", "OBJ", "STEP", "FormPly", "G-Code", "Archiv"];
                    let items: Vec<(String, bool)> = FORMATS.iter().map(|f| (format_label(f).to_string(), self.query.formats.iter().any(|x| x == f))).collect();
                    let mut hit = None;
                    style::chip_rows(ui, &items, |i| hit = Some(i));
                    if let Some(i) = hit {
                        let f = FORMATS[i].to_string();
                        if items[i].1 {
                            self.query.formats.retain(|x| *x != f);
                        } else {
                            self.query.formats.push(f);
                        }
                        if self.nav == Nav::Duplicates {
                            self.nav = Nav::All;
                        }
                        changed = true;
                    }
                    if changed {
                        self.jobs.clear_thumb_queue();
                        self.thumbs.retain(|_, t| !matches!(t, Thumb::Pending));
                        self.reload();
                    }
                });
            });
        // the width the user dragged to is kept (once the mouse lets go)
        let w = resp.response.rect.width().clamp(SIDEBAR_MIN, SIDEBAR_MAX);
        if (w - self.prefs.sidebar).abs() > 0.5 && !ui.ctx().input(|i| i.pointer.any_down()) {
            self.prefs.sidebar = w;
            self.prefs.save();
        }
    }

    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui) {
        let now = ui.ctx().input(|i| i.time);
        egui::Panel::bottom("status").frame(egui::Frame::new().fill(style::pal().view_top).inner_margin(Margin::symmetric(18, 6))).show(
            ui,
            |ui| {
                ui.horizontal(|ui| {
                    let n = self.rows.len();
                    let text = if n == self.total { tf!("{n} Modelle", "{n} models") } else { tf!("{n} von {} Modellen", "{n} of {} models", self.total) };
                    style::dim(ui, text);
                    if self.selected.len() > 1 {
                        style::dim(ui, tf!("· {} ausgewählt", "· {} selected", self.selected.len()));
                    }
                    if self.refreshing {
                        style::dim(ui, format!("· {}", self.progress_text().0));
                    } else if self.prerender_pos < self.all_rows.len() && self.jobs.background_waiting() > 0 {
                        style::dim(
                            ui,
                            tf!(
                                "· Vorschauen werden vorbereitet … {} von {}",
                                "· Preparing previews … {} of {}",
                                thousands(self.prerender_pos as u64),
                                thousands(self.all_rows.len() as u64)
                            ),
                        );
                    }
                    if let Some((s, at)) = &self.status
                        && (now - at < 8.0 || *at == 0.0)
                    {
                        ui.label(RichText::new(format!("· {s}")).color(style::pal().text));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(root) = &self.prefs.library {
                            style::dim(ui, root.display().to_string());
                        }
                    });
                });
            },
        );
    }

    pub(super) fn elide(ui: &egui::Ui, text: &str, font: FontId, width: f32) -> String {
        let fits = |s: &str| ui.painter().layout_no_wrap(s.to_string(), font.clone(), style::pal().text).size().x <= width;
        if fits(text) {
            return text.to_string();
        }
        let chars: Vec<char> = text.chars().collect();
        let (mut lo, mut hi) = (0, chars.len());
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            let s: String = chars[..mid].iter().collect::<String>() + "…";
            if fits(&s) { lo = mid } else { hi = mid - 1 }
        }
        chars[..lo].iter().collect::<String>() + "…"
    }
}
