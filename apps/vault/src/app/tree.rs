//! The category tree in the side bar, opened and closed like in Explorer.

use super::{Nav, VaultApp};
use crate::icons::{self, Icon};
use crate::style;
use egui::{FontId, Rect, Sense, Stroke, pos2, vec2};
use std::collections::BTreeSet;

impl VaultApp {
    /// Draws the tree; `true` when the chosen category changed.
    pub(super) fn category_tree(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        // a tree like in Explorer: the arrow opens and closes, so does a double click
        let parents: BTreeSet<Vec<String>> = self.categories.iter().filter(|c| c.path.len() > 1).map(|c| c.path[..c.path.len() - 1].to_vec()).collect();
        let mut toggle: Option<String> = None;
        for c in self.categories.clone() {
            // shown when every folder above it is open; the way to the chosen one always is
            let open = |p: &[String]| self.prefs.expanded.contains(&p.join("/")) || self.query.category.starts_with(p);
            if (1..c.path.len()).any(|n| !open(&c.path[..n])) {
                continue;
            }
            let depth = c.path.len() - 1;
            let active = self.query.category == c.path;
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
            if active || resp.hovered() {
                ui.painter().rect_filled(rect, 8.0, if active { style::pal().accent_soft } else { style::pal().panel_soft });
            }
            let col = if active { style::pal().accent } else { style::pal().text };
            let x = rect.left() + 22.0 + depth as f32 * 14.0;
            let has_children = parents.contains(&c.path);
            let arrow = Rect::from_center_size(pos2(x - 9.0, rect.center().y), vec2(14.0, 20.0));
            if has_children {
                let is_open = open(&c.path);
                let p = arrow.center();
                let st = Stroke::new(1.5, if active { style::pal().accent } else { style::pal().text_dim });
                let pts = if is_open {
                    [p + vec2(-3.5, -1.8), p + vec2(0.0, 1.8), p + vec2(3.5, -1.8)]
                } else {
                    [p + vec2(-1.8, -3.5), p + vec2(1.8, 0.0), p + vec2(-1.8, 3.5)]
                };
                ui.painter().line_segment([pts[0], pts[1]], st);
                ui.painter().line_segment([pts[1], pts[2]], st);
            }
            let on_arrow = has_children && resp.interact_pointer_pos().is_some_and(|p| p.x < arrow.right() + 2.0);
            icons::draw(
                ui.painter(),
                Rect::from_center_size(pos2(x + 7.0, rect.center().y), vec2(19.0, 19.0)),
                Icon::Folder,
                if active { icons::State::Active } else { icons::State::Normal },
            );
            // long names end with "…" before the count
            let name = c.path.last().cloned().unwrap_or_default();
            let room = rect.right() - 34.0 - (x + 20.0);
            let shown = Self::elide(ui, &name, FontId::proportional(13.0), room);
            ui.painter().text(pos2(x + 20.0, rect.center().y), egui::Align2::LEFT_CENTER, &shown, FontId::proportional(13.0), col);
            ui.painter().text(rect.right_center() - vec2(8.0, 0.0), egui::Align2::RIGHT_CENTER, c.models.to_string(), FontId::proportional(12.0), style::pal().text_dim);
            let resp = if shown != name { resp.on_hover_text(&name) } else { resp };
            if has_children && resp.double_clicked() {
                // the first click chose it, the second one only opens or closes
                toggle = Some(c.path.join("/"));
                if self.query.category != c.path {
                    self.query.category = c.path.clone();
                    changed = true;
                }
            } else if on_arrow && resp.clicked() {
                toggle = Some(c.path.join("/"));
            } else if resp.clicked() {
                self.query.category = if active { Vec::new() } else { c.path.clone() };
                if self.nav == Nav::Duplicates {
                    self.nav = Nav::All;
                }
                changed = true;
            }
        }
        if let Some(k) = toggle {
            let path: Vec<String> = k.split('/').map(str::to_string).collect();
            let open_now = self.prefs.expanded.contains(&k) || self.query.category.starts_with(&path);
            if open_now {
                self.prefs.expanded.remove(&k);
                // closing a folder that holds the chosen category chooses the folder
                if self.query.category.len() > path.len() && self.query.category.starts_with(&path) {
                    self.query.category = path;
                    changed = true;
                }
            } else {
                self.prefs.expanded.insert(k);
            }
            self.prefs.save();
        }
        changed
    }
}
