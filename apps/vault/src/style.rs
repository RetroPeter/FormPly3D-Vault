//! The look of FormPly3D, taken over for the Vault: floating cards over a soft ground, light
//! or dark (graphite), the coral of the logo as the only accent.

use crate::icons::Icon;
use egui::{Color32, CornerRadius, FontFamily, FontId, Margin, RichText, Shadow, Stroke, TextStyle, Visuals};

/// The colours of one look (as in FormPly3D).
pub struct Palette {
    pub view_top: Color32,
    pub panel: Color32,
    pub panel_soft: Color32,
    pub line: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    /// Running text of several lines (About): between the two above.
    pub text_body: Color32,
    pub icon: Color32,
    /// The part of a symbol a function makes or changes.
    pub icon_accent: Color32,
    /// The logo's coral as text, lines and marks: readable on the panels of this look.
    pub accent: Color32,
    /// The coral that fills a button with white text on it.
    pub accent_fill: Color32,
    pub accent_soft: Color32,
    /// Sync is fine.
    pub ok: Color32,
    /// Gold of a favourite's star.
    pub star: Color32,
    /// Behind a preview picture, and the symbol shown while there is none.
    pub thumb_bg: Color32,
    pub ghost: Color32,
    /// The outline of an empty box to tick.
    pub check_edge: Color32,
    /// The box around the support button in About, and its outline.
    pub note: Color32,
    pub note_line: Color32,
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Light: floating white cards over a soft grey.
const LIGHT: Palette = Palette {
    view_top: rgb(0xF4F6F9),
    panel: rgb(0xFFFFFF),
    panel_soft: rgb(0xF4F5F7),
    line: rgb(0xE2E5EA),
    text: rgb(0x1F2329),
    text_dim: rgb(0x5F6670),
    text_body: rgb(0x4A505C),
    icon: rgb(0x3A4048),
    icon_accent: rgb(0xCD4D65),
    accent: rgb(0xD6304F),
    accent_fill: rgb(0xD6304F),
    accent_soft: rgb(0xFDE9EC),
    ok: rgb(0x1F8A55),
    star: rgb(0xF2A91B),
    thumb_bg: rgb(0xF1F2F5),
    ghost: rgb(0xBEBEBE),
    check_edge: rgb(0xA4A9B0),
    note: rgb(0xFFF8E1),
    note_line: rgb(0xF3E2A6),
};

/// Dark (graphite): the same cards in dark grey, the coral lighter where it is text.
const DARK: Palette = Palette {
    view_top: rgb(0x17191D),
    panel: rgb(0x23262B),
    panel_soft: rgb(0x2E3238),
    line: rgb(0x363B42),
    text: rgb(0xE6E8EB),
    text_dim: rgb(0xA3AAB3),
    text_body: rgb(0xC5CAD1),
    icon: rgb(0xC5CAD1),
    icon_accent: rgb(0xE5486A),
    accent: rgb(0xF28AA0),
    accent_fill: rgb(0xD6304F),
    accent_soft: rgb(0x40252C),
    ok: rgb(0x3FB97A),
    star: rgb(0xF2A91B),
    thumb_bg: rgb(0x2B2F35),
    ghost: rgb(0x4A515B),
    check_edge: rgb(0x6B727C),
    note: rgb(0x3A331C),
    note_line: rgb(0x5C5126),
};

/// Whether the dark look is on: what the theme in use (the setting, or the system's) came to
/// this frame. Kept here because colours are asked for where no egui context is at hand.
static IS_DARK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The colours of the look in use.
pub fn pal() -> &'static Palette {
    if IS_DARK.load(std::sync::atomic::Ordering::Relaxed) { &DARK } else { &LIGHT }
}

/// Takes over the theme egui resolved for this frame. True when the look just changed.
pub fn follow(ctx: &egui::Context) -> bool {
    let dark = ctx.theme() == egui::Theme::Dark;
    IS_DARK.swap(dark, std::sync::atomic::Ordering::Relaxed) != dark
}

/// A floating card with a soft shadow.
pub fn card() -> egui::Frame {
    egui::Frame::new()
        .fill(pal().panel)
        .stroke(Stroke::new(1.0, pal().line))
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
    ui.add_enabled(enabled, egui::Button::new(egui::RichText::new(text).color(Color32::WHITE)).fill(pal().accent_fill).corner_radius(14.0)).clicked()
}

/// A grey pill for the actions beside the main button, so they read as buttons.
pub fn pill(ui: &mut egui::Ui, text: &str, enabled: bool) -> egui::Response {
    ui.add_enabled(enabled, egui::Button::new(text).fill(pal().line).corner_radius(14.0))
}

/// A quiet label: a field's name, a unit, what to do next.
pub fn dim(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(egui::RichText::new(text).color(pal().text_dim));
}

/// egui's visuals in the colours of `p`.
fn visuals(mut v: Visuals, p: &Palette) -> Visuals {
    v.panel_fill = p.panel;
    v.window_fill = p.panel;
    v.extreme_bg_color = p.panel_soft;
    v.faint_bg_color = p.panel_soft;
    v.override_text_color = Some(p.text);
    v.selection.bg_fill = p.accent_soft;
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.hyperlink_color = p.accent;
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(12);
    v.window_stroke = Stroke::new(1.0, p.line);
    v.window_shadow = Shadow { offset: [0, 6], blur: 24, spread: 0, color: Color32::from_black_alpha(30) };
    v.popup_shadow = Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(26) };
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
        w.corner_radius = CornerRadius::same(10);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
    v.widgets.inactive.weak_bg_fill = p.panel_soft;
    v.widgets.inactive.bg_fill = p.panel_soft;
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.hovered.weak_bg_fill = p.line;
    v.widgets.hovered.bg_fill = p.panel_soft;
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.active.weak_bg_fill = p.accent_soft;
    v.widgets.active.bg_stroke = Stroke::NONE;
    v
}

pub fn install(ctx: &egui::Context) {
    // the app's own look in both themes (else egui's own blue selection shows up)
    ctx.options_mut(|o| o.fallback_theme = egui::Theme::Light);
    ctx.set_visuals_of(egui::Theme::Light, visuals(Visuals::light(), &LIGHT));
    ctx.set_visuals_of(egui::Theme::Dark, visuals(Visuals::dark(), &DARK));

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
        let w = ui.painter().layout_no_wrap(t.clone(), font.clone(), pal().text).size().x + 12.0 + 5.0;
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
                let r = chip(ui, t, if *on { pal().accent_fill } else { pal().panel_soft }, if *on { Color32::WHITE } else { pal().text }).interact(egui::Sense::click());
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
            let text = egui::RichText::new(*o).size(14.5).color(if on { Color32::WHITE } else { pal().text });
            let b = egui::Button::new(text)
                .fill(if on { pal().accent_fill } else { pal().panel_soft })
                .stroke(egui::Stroke::new(1.0, if on { pal().accent_fill } else { pal().line }))
                .corner_radius(18.0)
                .min_size(egui::vec2(0.0, 34.0));
            if ui.add(b).clicked() && !on {
                hit = Some(i);
            }
        }
    });
    hit
}

/// A button of [`centered_buttons`], and what pressing it means to the caller. The main action
/// (filled with the accent) goes last, on the right.
pub struct Btn<'a, T> {
    text: &'a str,
    /// The main action, and whether it can be pressed yet; `None` for a plain button.
    main: Option<bool>,
    means: T,
}

impl<'a, T> Btn<'a, T> {
    pub fn plain(text: &'a str, means: T) -> Self {
        Btn { text, main: None, means }
    }

    pub fn main(text: &'a str, ready: bool, means: T) -> Self {
        Btn { text, main: Some(ready), means }
    }
}

/// A row of buttons in the middle, in the given order, all as wide as the widest (or each as wide
/// as its text when that would not fit), as in FormPly3D: what the one pressed means.
pub fn centered_buttons<T: Copy>(ui: &mut egui::Ui, buttons: &[Btn<T>]) -> Option<T> {
    let texts: Vec<String> = buttons.iter().map(|b| b.text.to_string()).collect();
    let font = egui::TextStyle::Button.resolve(ui.style());
    let own: Vec<f32> = texts.iter().map(|t| (ui.fonts_mut(|f| f.layout_no_wrap(t.clone(), font.clone(), pal().text).size().x) + 28.0).max(96.0)).collect();
    let gap = 8.0;
    let gaps = gap * (buttons.len().saturating_sub(1)) as f32;
    let widest = own.iter().copied().fold(0.0, f32::max);
    let widths = if widest * own.len() as f32 + gaps <= ui.available_width() { vec![widest; own.len()] } else { own };
    let total = widths.iter().sum::<f32>() + gaps;
    let mut pressed = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.add_space(((ui.available_width() - total) / 2.0).max(0.0));
        for ((button, text), w) in buttons.iter().zip(&texts).zip(widths) {
            let (b, enabled) = match button.main {
                Some(ready) => (egui::Button::new(RichText::new(text).color(Color32::WHITE)).fill(pal().accent_fill), ready),
                None => (egui::Button::new(text.as_str()), true),
            };
            if ui.add_enabled_ui(enabled, |ui| ui.add_sized([w, 32.0], b.corner_radius(14.0))).inner.clicked() {
                pressed = Some(button.means);
            }
        }
    });
    pressed
}

/// A menu row as in FormPly3D: icon, text and, where there is one, its keyboard shortcut. Closes
/// the menu when clicked.
pub fn menu_row(ui: &mut egui::Ui, icon: Icon, text: &str, keys: &str) -> bool {
    let icon = egui::Atom::paint(egui::vec2(20.0, 20.0), move |ui, a| crate::icons::paint(ui.painter(), a.rect, icon, pal().icon));
    let button = egui::Button::new((icon, text)).min_size(egui::vec2(0.0, 34.0));
    let button = if keys.is_empty() { button } else { button.shortcut_text(RichText::new(keys).size(12.0).color(pal().text_dim)) };
    let clicked = ui.add(button).clicked();
    if clicked {
        ui.close();
    }
    clicked
}

/// A clearly visible box to tick (egui's own hardly shows on white), with text beside
/// it; whether the tick changed.
pub fn check(ui: &mut egui::Ui, on: &mut bool, text: &str) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), egui::FontId::proportional(14.0), pal().text);
    let size = egui::vec2(18.0 + if text.is_empty() { 0.0 } else { 8.0 + galley.size().x }, 22.0f32.max(galley.size().y));
    let (rect, mut resp) = ui.allocate_exact_size(size, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let b = egui::Rect::from_center_size(egui::pos2(rect.left() + 9.0, rect.center().y), egui::vec2(18.0, 18.0));
    let p = ui.painter();
    if *on {
        p.rect_filled(b, 5.0, pal().accent_fill);
        let k = |x: f32, y: f32| b.min + egui::vec2(x, y);
        p.add(egui::Shape::line(vec![k(4.5, 9.5), k(7.8, 12.8), k(13.5, 5.8)], Stroke::new(2.0, Color32::WHITE)));
    } else {
        p.rect_filled(b, 5.0, pal().panel);
        let edge = if resp.hovered() { pal().accent } else { pal().check_edge };
        p.rect_stroke(b, 5.0, Stroke::new(1.5, edge), egui::StrokeKind::Inside);
    }
    if !text.is_empty() {
        p.galley(egui::pos2(b.right() + 8.0, rect.center().y - galley.size().y / 2.0), galley, pal().text);
    }
    resp
}

/// The Vault's lockup (logo and name) for the look in use, decoded once and kept in the context.
pub fn lockup(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let dark = std::ptr::eq(pal(), &DARK);
    let id = egui::Id::unique(("lockup", dark));
    if let Some(tex) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(tex);
    }
    // on the dark cards the lockup with white letters and no ground of its own
    let png: &[u8] = if dark { include_bytes!("../../../branding/png/lockup/formply3d-vault-lockup-dark-clear-600.png") } else { include_bytes!("../../../branding/png/lockup/formply3d-vault-lockup-light-600.png") };
    let i = image::load_from_memory(png).ok()?.to_rgba8();
    let tex = ctx.load_texture(if dark { "lockup-dark" } else { "lockup" }, egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i.as_raw()), egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    Some(tex)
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

/// Shows `window` (while `open`) over a layer that takes every tap beside it: nothing behind the
/// window reacts any more (a near miss of its X used to press the button below), and that tap
/// closes the window like its X. `salt` tells the layers of different windows apart.
pub fn window_over<R>(ctx: &egui::Context, salt: &str, open: &mut bool, window: egui::Window<'_>, add: impl FnOnce(&mut egui::Ui) -> R) {
    if !*open {
        return;
    }
    // a tap beside an open list (a choice box in the window) only closes the list
    let popup = egui::Popup::is_any_open(ctx);
    // shown before the window, so the window opens above it
    let beside = egui::Area::new(egui::Id::unique(("beside", salt)))
        .fixed_pos(egui::Pos2::ZERO)
        .movable(false)
        .constrain(false)
        .show(ctx, |ui| ui.allocate_rect(ctx.viewport_rect(), egui::Sense::click()))
        .inner;
    if let Some(shown) = window.open(open).show(ctx, add) {
        // the window stays above the layer, and the layers below it take no input
        ctx.move_to_top(shown.response.layer_id);
        ctx.memory_mut(|m| m.set_modal_layer(beside.layer_id));
    }
    if beside.clicked() && !popup {
        *open = false;
    }
}

#[cfg(test)]
mod beside_tests {
    use super::window_over;

    /// One frame with a button behind and a window over it, with these input events.
    /// Returns (button behind clicked, window to close).
    fn frame(ctx: &egui::Context, events: Vec<egui::Event>) -> (bool, bool) {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0))), events, ..Default::default() };
        let (mut behind, mut close) = (false, false);
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            egui::CentralPanel::default().show(ui, |ui| {
                behind = ui.put(egui::Rect::from_min_size(egui::pos2(20.0, 20.0), egui::vec2(120.0, 40.0)), egui::Button::new("dahinter")).clicked();
            });
            let mut open = true;
            window_over(&ctx, "test", &mut open, egui::Window::new("Fenster").collapsible(false).resizable(false).fixed_pos(egui::pos2(300.0, 200.0)), |ui| {
                ui.label("Inhalt");
            });
            close = !open;
        });
        // nothing paints here: the font textures are not needed
        out.textures_delta.clear();
        (behind, close)
    }

    fn tap(ctx: &egui::Context, at: egui::Pos2) -> (bool, bool) {
        let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        frame(ctx, vec![egui::Event::PointerMoved(at), button(true)]);
        frame(ctx, vec![button(false)])
    }

    #[test]
    fn a_tap_beside_closes_and_reaches_nothing_behind() {
        let ctx = egui::Context::default();
        for _ in 0..3 {
            frame(&ctx, Vec::new());
        }
        assert_eq!(tap(&ctx, egui::pos2(310.0, 230.0)), (false, false), "inside the window");
        assert_eq!(tap(&ctx, egui::pos2(60.0, 40.0)), (false, true), "on the button behind");
        assert_eq!(tap(&ctx, egui::pos2(700.0, 550.0)), (false, true), "on empty ground");
    }
}
