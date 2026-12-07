//! Das Aussehen von FormPly3D, übernommen für den Vault: hell, schwebende weiße Karten über
//! sanftem Grau, das Koralle des Logos als einziger Akzent.

use egui::{Color32, CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle, Visuals};

pub const VIEW_TOP: Color32 = Color32::from_rgb(0xF4, 0xF6, 0xF9);
pub const PANEL: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const PANEL_SOFT: Color32 = Color32::from_rgb(0xF4, 0xF5, 0xF7);
pub const LINE: Color32 = Color32::from_rgb(0xE2, 0xE5, 0xEA);
pub const TEXT: Color32 = Color32::from_rgb(0x1F, 0x23, 0x29);
pub const TEXT_DIM: Color32 = Color32::from_rgb(0x5F, 0x66, 0x70);
pub const ICON: Color32 = Color32::from_rgb(0x3A, 0x40, 0x48);
/// The part of a symbol a function makes or changes (as in FormPly3D).
pub const ICON_ACCENT: Color32 = Color32::from_rgb(0xCD, 0x4D, 0x65);
/// Coral of the logo, dark enough for text on white.
pub const ACCENT: Color32 = Color32::from_rgb(0xD6, 0x30, 0x4F);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0xFD, 0xE9, 0xEC);
/// Gold of a favourite's star.
/// Sync is fine.
pub const OK: Color32 = Color32::from_rgb(0x1F, 0x8A, 0x55);
pub const STAR: Color32 = Color32::from_rgb(0xF2, 0xA9, 0x1B);
/// Behind a preview picture.
pub const THUMB_BG: Color32 = Color32::from_rgb(0xF1, 0xF2, 0xF5);

/// A floating white card with a soft shadow.
pub fn card() -> egui::Frame {
    egui::Frame::new()
        .fill(PANEL)
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(8))
        .shadow(Shadow { offset: [0, 4], blur: 18, spread: 0, color: Color32::from_black_alpha(28) })
}

/// A small rounded label: a format, a tag.
pub fn chip(ui: &mut egui::Ui, text: &str, fill: Color32, color: Color32) -> egui::Response {
    egui::Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(6, 1))
        .show(ui, |ui| ui.add(egui::Label::new(egui::RichText::new(text).size(11.0).color(color)).wrap_mode(egui::TextWrapMode::Extend)))
        .response
}

/// The main button of a bar or dialog, filled with the accent: whether it was pressed.
pub fn main_button(ui: &mut egui::Ui, text: &str, enabled: bool) -> bool {
    ui.add_enabled(enabled, egui::Button::new(egui::RichText::new(text).color(Color32::WHITE)).fill(ACCENT).corner_radius(14.0)).clicked()
}

/// A grey pill for the actions beside the main button, so they read as buttons.
pub fn pill(ui: &mut egui::Ui, text: &str, enabled: bool) -> egui::Response {
    ui.add_enabled(enabled, egui::Button::new(text).fill(LINE).corner_radius(14.0))
}

/// A quiet label: a field's name, a unit, what to do next.
pub fn dim(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(egui::RichText::new(text).color(TEXT_DIM));
}

pub fn install(ctx: &egui::Context) {
    let mut v = Visuals::light();
    v.panel_fill = PANEL;
    v.window_fill = PANEL;
    v.extreme_bg_color = PANEL_SOFT;
    v.faint_bg_color = PANEL_SOFT;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = ACCENT_SOFT;
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    v.hyperlink_color = ACCENT;
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(12);
    v.window_stroke = Stroke::new(1.0, LINE);
    v.window_shadow = Shadow { offset: [0, 6], blur: 24, spread: 0, color: Color32::from_black_alpha(30) };
    v.popup_shadow = Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(26) };
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
        w.corner_radius = CornerRadius::same(10);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_fill = PANEL_SOFT;
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.hovered.weak_bg_fill = PANEL_SOFT;
    v.widgets.hovered.bg_fill = PANEL_SOFT;
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.active.weak_bg_fill = ACCENT_SOFT;
    v.widgets.active.bg_stroke = Stroke::NONE;
    // the same light look whatever theme the system asks for (else egui's own blue selection
    // shows up when Windows switches between light and dark)
    ctx.set_visuals_of(egui::Theme::Light, v.clone());
    ctx.set_visuals_of(egui::Theme::Dark, v);
    ctx.set_theme(egui::ThemePreference::Light);

    ctx.all_styles_mut(|s| {
        // texts are read, not copied: a click on one does not select it
        s.interaction.selectable_labels = false;
        s.spacing.item_spacing = egui::vec2(6.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 6.0);
        s.spacing.interact_size.y = 30.0;
        s.text_styles.insert(TextStyle::Heading, FontId::new(15.0, FontFamily::Proportional));
        s.text_styles.insert(TextStyle::Body, FontId::new(13.5, FontFamily::Proportional));
        s.text_styles.insert(TextStyle::Button, FontId::new(13.5, FontFamily::Proportional));
        s.text_styles.insert(TextStyle::Small, FontId::new(10.5, FontFamily::Proportional));
    });
}

/// Chips in rows that wrap at the available width; `on_click` gets the index of a clicked chip.
pub fn chip_rows(ui: &mut egui::Ui, items: &[(String, bool)], mut on_click: impl FnMut(usize)) {
    let width = ui.available_width();
    let font = egui::FontId::proportional(11.0);
    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut x = 0.0;
    for (i, (t, _)) in items.iter().enumerate() {
        let w = ui.painter().layout_no_wrap(t.clone(), font.clone(), TEXT).size().x + 12.0 + 5.0;
        if x + w > width && !rows.last().is_some_and(Vec::is_empty) {
            rows.push(Vec::new());
            x = 0.0;
        }
        rows.last_mut().expect("one row").push(i);
        x += w;
    }
    for row in rows {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
            for i in row {
                let (t, on) = &items[i];
                let r = chip(ui, t, if *on { ACCENT } else { PANEL_SOFT }, if *on { Color32::WHITE } else { TEXT }).interact(egui::Sense::click());
                if r.clicked() {
                    on_click(i);
                }
            }
        });
    }
}

/// A row of choice buttons: the chosen one filled in the FormPly red. Returns the clicked index.
pub fn segmented(ui: &mut egui::Ui, options: &[&str], selected: usize) -> Option<usize> {
    let mut hit = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        for (i, o) in options.iter().enumerate() {
            let on = i == selected;
            // the same pills as in FormPly3D's settings
            let text = egui::RichText::new(*o).size(14.5).color(if on { Color32::WHITE } else { TEXT });
            let b = egui::Button::new(text)
                .fill(if on { ACCENT } else { PANEL_SOFT })
                .stroke(egui::Stroke::new(1.0, if on { ACCENT } else { LINE }))
                .corner_radius(18.0)
                .min_size(egui::vec2(0.0, 34.0));
            if ui.add(b).clicked() && !on {
                hit = Some(i);
            }
        }
    });
    hit
}

/// Buttons side by side in the middle of the row; the first one is the main button.
/// Returns the index of a clicked one.
pub fn centered_buttons(ui: &mut egui::Ui, buttons: &[(&str, bool)]) -> Option<usize> {
    let mut hit = None;
    ui.vertical_centered(|ui| {
        ui.horizontal(|ui| {
            let font = egui::FontId::proportional(14.0);
            let w: f32 = buttons.iter().map(|(t, _)| ui.painter().layout_no_wrap(t.to_string(), font.clone(), TEXT).size().x + 24.0).sum::<f32>()
                + ui.spacing().item_spacing.x * (buttons.len() as f32 - 1.0);
            ui.add_space(((ui.available_width() - w) / 2.0).max(0.0));
            for (i, (t, main)) in buttons.iter().enumerate() {
                let clicked = if *main { main_button(ui, t, true) } else { ui.button(*t).clicked() };
                if clicked {
                    hit = Some(i);
                }
            }
        });
    });
    hit
}

/// Ein gut sichtbares Kästchen zum Anhaken (das von egui ist auf Weiß kaum zu sehen),
/// mit Text daneben; ob sich der Haken geändert hat.
pub fn check(ui: &mut egui::Ui, on: &mut bool, text: &str) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), egui::FontId::proportional(14.0), TEXT);
    let size = egui::vec2(18.0 + if text.is_empty() { 0.0 } else { 8.0 + galley.size().x }, 22.0f32.max(galley.size().y));
    let (rect, mut resp) = ui.allocate_exact_size(size, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let b = egui::Rect::from_center_size(egui::pos2(rect.left() + 9.0, rect.center().y), egui::vec2(18.0, 18.0));
    let p = ui.painter();
    if *on {
        p.rect_filled(b, 5.0, ACCENT);
        let k = |x: f32, y: f32| b.min + egui::vec2(x, y);
        p.add(egui::Shape::line(vec![k(4.5, 9.5), k(7.8, 12.8), k(13.5, 5.8)], Stroke::new(2.0, Color32::WHITE)));
    } else {
        p.rect_filled(b, 5.0, PANEL);
        let edge = if resp.hovered() { ACCENT } else { Color32::from_rgb(0xA4, 0xA9, 0xB0) };
        p.rect_stroke(b, 5.0, Stroke::new(1.5, edge), egui::StrokeKind::Inside);
    }
    if !text.is_empty() {
        p.galley(egui::pos2(b.right() + 8.0, rect.center().y - galley.size().y / 2.0), galley, TEXT);
    }
    resp
}

/// Where the vault's tile stands in the lockup picture (as fractions of it: 24 + 112 of 820 × 160
/// in branding/lockup), and its corner radius as a fraction of its width (113 of 512).
const LOCKUP_TILE: egui::Rect = egui::Rect { min: egui::pos2(24.0 / 820.0, 0.15), max: egui::pos2(136.0 / 820.0, 0.85) };
const LOCKUP_TILE_ROUND: f32 = 113.0 / 512.0;

/// The lockup in `rect`, its tile lifted off the card by a soft shadow: the picture, the shadow,
/// then the tile again on top of it (the logo's white ground would cover a shadow beneath).
pub fn paint_lockup(ui: &egui::Ui, tex: &egui::TextureHandle, rect: egui::Rect) {
    let p = ui.painter();
    p.image(tex.id(), rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
    let tile = egui::Rect::from_min_max(rect.lerp_inside(LOCKUP_TILE.min.to_vec2()), rect.lerp_inside(LOCKUP_TILE.max.to_vec2()));
    let round = tile.width() * LOCKUP_TILE_ROUND;
    p.add(egui::Shadow { offset: [0, 2], blur: 8, spread: 0, color: egui::Color32::from_black_alpha(40) }.as_shape(tile, round));
    egui::Image::new(egui::load::SizedTexture::new(tex.id(), tile.size())).uv(LOCKUP_TILE).corner_radius(round).paint_at(ui, tile);
}
