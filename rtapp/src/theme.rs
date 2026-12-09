//! The macaron look: palette, typography and the few widgets that give the app
//! its personality (rounded cards, pills, switches).

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Margin, Response, RichText, Sense, Stroke, TextStyle, Ui, Vec2};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    System,
    Light,
    Dark,
    Black,
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub background: Color32,
    pub surface: Color32,
    pub surface_alt: Color32,
    pub surface_sunken: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_tertiary: Color32,
    pub accent: Color32,
    pub accent_deep: Color32,
    pub accent_soft: Color32,
    pub accent_container: Color32,
    pub mint: Color32,
    pub mint_container: Color32,
    pub mint_text: Color32,
    pub lavender: Color32,
    pub lavender_container: Color32,
    pub lavender_text: Color32,
    pub blue: Color32,
    pub blue_container: Color32,
    pub blue_text: Color32,
    pub peach: Color32,
    pub peach_container: Color32,
    pub peach_text: Color32,
    pub sun: Color32,
    pub sun_container: Color32,
    pub sun_text: Color32,
    pub weekend: Color32,
    pub term: Color32,
    pub cn_festival: Color32,
    pub foreign_festival: Color32,
    pub work: Color32,
    pub border: Color32,
    pub shadow: Color32,
    pub is_dark: bool,
}

/// Light palette. The values follow the v1.1.0 look (warm near-white ground,
/// saturated macaron pastels, cool dark text) rather than a greyed-out beige.
pub const LIGHT: Palette = Palette {
    background: Color32::from_rgb(0xFF, 0xF9, 0xF5),
    surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    surface_alt: Color32::from_rgb(0xF8, 0xF0, 0xF3),
    surface_sunken: Color32::from_rgb(0xEF, 0xE6, 0xEA),
    text_primary: Color32::from_rgb(0x20, 0x1D, 0x24),
    text_secondary: Color32::from_rgb(0x5B, 0x50, 0x59),
    text_tertiary: Color32::from_rgb(0x8A, 0x80, 0x88),
    accent: Color32::from_rgb(0xE8, 0x6A, 0x93),
    accent_deep: Color32::from_rgb(0xC2, 0x45, 0x6F),
    accent_soft: Color32::from_rgb(0xFF, 0xDC, 0xE6),
    accent_container: Color32::from_rgb(0xFF, 0xEB, 0xF1),
    mint: Color32::from_rgb(0x9F, 0xE0, 0xC7),
    mint_container: Color32::from_rgb(0xD8, 0xF4, 0xE9),
    mint_text: Color32::from_rgb(0x2E, 0x8B, 0x6F),
    lavender: Color32::from_rgb(0xC9, 0xBD, 0xF5),
    lavender_container: Color32::from_rgb(0xE8, 0xE2, 0xFB),
    lavender_text: Color32::from_rgb(0x6B, 0x58, 0xC4),
    blue: Color32::from_rgb(0xA9, 0xD6, 0xFF),
    blue_container: Color32::from_rgb(0xDC, 0xEB, 0xFB),
    blue_text: Color32::from_rgb(0x3F, 0x7F, 0xC0),
    peach: Color32::from_rgb(0xFF, 0xC6, 0xA5),
    peach_container: Color32::from_rgb(0xFF, 0xE3, 0xD5),
    peach_text: Color32::from_rgb(0xB8, 0x5C, 0x2E),
    sun: Color32::from_rgb(0xFF, 0xE0, 0x8A),
    sun_container: Color32::from_rgb(0xFF, 0xF1, 0xC4),
    sun_text: Color32::from_rgb(0x94, 0x62, 0x00),
    weekend: Color32::from_rgb(0xE8, 0x70, 0x7E),
    term: Color32::from_rgb(0x2F, 0x8F, 0x7B),
    cn_festival: Color32::from_rgb(0xC2, 0x45, 0x2F),
    foreign_festival: Color32::from_rgb(0x3F, 0x7F, 0xC0),
    work: Color32::from_rgb(0xC9, 0x6A, 0x3C),
    border: Color32::from_rgb(0xEF, 0xE3, 0xE8),
    shadow: Color32::from_rgb(0x8A, 0x6A, 0x7A),
    is_dark: false,
};

pub const DARK: Palette = Palette {
    background: Color32::from_rgb(0x17, 0x15, 0x1A),
    surface: Color32::from_rgb(0x21, 0x1E, 0x25),
    surface_alt: Color32::from_rgb(0x2A, 0x26, 0x30),
    surface_sunken: Color32::from_rgb(0x1D, 0x1A, 0x21),
    text_primary: Color32::from_rgb(0xF5, 0xF0, 0xF4),
    text_secondary: Color32::from_rgb(0xC2, 0xB9, 0xC6),
    text_tertiary: Color32::from_rgb(0x8F, 0x85, 0x93),
    accent: Color32::from_rgb(0xF2, 0x83, 0xA6),
    accent_deep: Color32::from_rgb(0xFF, 0xB3, 0xC7),
    accent_soft: Color32::from_rgb(0x4A, 0x2C, 0x36),
    accent_container: Color32::from_rgb(0x3A, 0x25, 0x2C),
    mint: Color32::from_rgb(0x6F, 0xBC, 0xA6),
    mint_container: Color32::from_rgb(0x23, 0x3A, 0x33),
    mint_text: Color32::from_rgb(0x9B, 0xDC, 0xC8),
    lavender: Color32::from_rgb(0x8E, 0x7B, 0xD6),
    lavender_container: Color32::from_rgb(0x33, 0x2D, 0x42),
    lavender_text: Color32::from_rgb(0xC3, 0xB6, 0xFF),
    blue: Color32::from_rgb(0x7F, 0xB8, 0xE8),
    blue_container: Color32::from_rgb(0x22, 0x30, 0x3F),
    blue_text: Color32::from_rgb(0xA9, 0xD6, 0xFF),
    peach: Color32::from_rgb(0xE8, 0xA5, 0x7C),
    peach_container: Color32::from_rgb(0x3A, 0x2A, 0x22),
    peach_text: Color32::from_rgb(0xFF, 0xC6, 0xA5),
    sun: Color32::from_rgb(0xE8, 0xC6, 0x6A),
    sun_container: Color32::from_rgb(0x3A, 0x33, 0x20),
    sun_text: Color32::from_rgb(0xFF, 0xE0, 0x8A),
    weekend: Color32::from_rgb(0xF0, 0x85, 0xA3),
    term: Color32::from_rgb(0x7A, 0xD3, 0xBC),
    cn_festival: Color32::from_rgb(0xF2, 0x8B, 0x74),
    foreign_festival: Color32::from_rgb(0x8F, 0xBE, 0xEF),
    work: Color32::from_rgb(0xE0, 0xA4, 0x58),
    border: Color32::from_rgb(0x32, 0x2D, 0x38),
    shadow: Color32::from_rgb(0x00, 0x00, 0x00),
    is_dark: true,
};

pub const BLACK: Palette = Palette {
    background: Color32::BLACK,
    surface: Color32::from_rgb(0x0D, 0x0C, 0x0E),
    surface_alt: Color32::from_rgb(0x15, 0x13, 0x17),
    surface_sunken: Color32::from_rgb(0x0A, 0x09, 0x0B),
    border: Color32::from_rgb(0x20, 0x1D, 0x22),
    ..DARK
};

pub fn palette(mode: Mode) -> Palette {
    match mode {
        Mode::Light => LIGHT,
        Mode::Dark => DARK,
        Mode::Black => BLACK,
        Mode::System => {
            // egui does not expose the Android system setting here; the app
            // treats "system" as light unless the platform says otherwise.
            if crate::platform::system_dark() {
                DARK
            } else {
                LIGHT
            }
        }
    }
}

// ---------------------------------------------------------------- typography

/// The bold face. egui never synthesises bold, so the weight has to be a real
/// font registered under its own family.
pub fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, bold_family())
}

/// Bold label text — the replacement for `RichText::strong()`, which in egui
/// only changes the colour and never the weight.
pub fn strong(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text).font(bold(size)).color(color)
}

pub fn install_fonts(ctx: &egui::Context) {
    const NOTO: &[u8] = include_bytes!("../assets/NotoSansSC-Regular-subset.otf");
    const NOTO_BOLD: &[u8] = include_bytes!("../assets/NotoSansSC-Bold-subset.otf");
    let mut fonts = egui::FontDefinitions::default();
    fonts
        .font_data
        .insert("noto_sans_sc".to_owned(), Arc::new(egui::FontData::from_static(NOTO)));
    fonts.font_data.insert(
        "noto_sans_sc_bold".to_owned(),
        Arc::new(egui::FontData::from_static(NOTO_BOLD)),
    );
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, "noto_sans_sc".to_owned());
    }
    fonts.families.insert(
        bold_family(),
        vec!["noto_sans_sc_bold".to_owned(), "noto_sans_sc".to_owned()],
    );
    ctx.set_fonts(fonts);
}

pub fn apply_style(ctx: &egui::Context, p: &Palette) {
    let mut style = (*ctx.global_style()).clone();
    style.visuals = if p.is_dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    style.visuals.override_text_color = Some(p.text_primary);
    style.visuals.panel_fill = p.background;
    style.visuals.window_fill = p.surface;
    style.visuals.extreme_bg_color = p.surface_alt;
    style.visuals.faint_bg_color = p.surface_alt;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    style.visuals.widgets.inactive.bg_fill = p.surface;
    style.visuals.widgets.inactive.weak_bg_fill = p.surface_alt;
    style.visuals.widgets.hovered.bg_fill = p.surface_alt;
    style.visuals.widgets.active.bg_fill = p.accent_soft;
    style.visuals.selection.bg_fill = p.accent_soft;
    style.visuals.selection.stroke = Stroke::new(1.0, p.accent_deep);
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(14.0, 8.0);
    style.spacing.interact_size = Vec2::new(44.0, 40.0);

    style.text_styles = [
        (TextStyle::Heading, bold(24.0)),
        (TextStyle::Body, FontId::new(15.0, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(15.0, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
        (TextStyle::Small, FontId::new(12.0, FontFamily::Proportional)),
    ]
    .into();

    ctx.set_global_style(style);
}

// ---------------------------------------------------------------- widgets

fn card_shadow(p: &Palette) -> egui::epaint::Shadow {
    // `shadow` holds the opaque tone; the alpha is applied here because
    // `Color32::from_rgba_unmultiplied` is not a const fn.
    let tone = p.shadow;
    let alpha = if p.is_dark { 90 } else { 22 };
    egui::epaint::Shadow {
        offset: [0, 2],
        blur: 10,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(tone.r(), tone.g(), tone.b(), alpha),
    }
}

/// A white rounded card with inner padding — the basic building block.
pub fn card<R>(ui: &mut Ui, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(20))
        .shadow(card_shadow(p))
        .inner_margin(Margin::symmetric(16, 14))
        .outer_margin(Margin::symmetric(0, 6))
        .show(ui, |ui| {
            // Cards span the page: shrink-wrapping looks broken next to a
            // full-width neighbour.
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn card_tinted<R>(ui: &mut Ui, p: &Palette, fill: Color32, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(20))
        .shadow(card_shadow(p))
        .inner_margin(Margin::symmetric(16, 14))
        .outer_margin(Margin::symmetric(0, 6))
        .show(ui, |ui| {
            // Cards span the page: shrink-wrapping looks broken next to a
            // full-width neighbour.
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn section_label(ui: &mut Ui, p: &Palette, text: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(text).size(13.0).color(p.text_secondary));
    ui.add_space(2.0);
}

fn pill_geometry(ui: &Ui, text: &str, size: f32, fg: Color32, width_pad: f32, height: f32) -> (Vec2, std::sync::Arc<egui::Galley>) {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::new(size, FontFamily::Proportional),
        fg,
    );
    (Vec2::new(galley.size().x + width_pad, height), galley)
}

/// Pill button: selected uses the soft accent fill and a bold label.
pub fn pill(ui: &mut Ui, p: &Palette, text: &str, selected: bool) -> Response {
    let (fill, fg) = if selected {
        (p.accent_soft, p.accent_deep)
    } else {
        (p.surface, p.text_secondary)
    };
    let (size, _) = pill_geometry(ui, text, 13.5, fg, 30.0, 36.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(18), fill);
    if !selected {
        painter.rect_stroke(rect, CornerRadius::same(18), Stroke::new(1.0, p.border), egui::StrokeKind::Inside);
    }
    let galley = if selected {
        painter.layout_no_wrap(text.to_owned(), bold(13.5), fg)
    } else {
        painter.layout_no_wrap(text.to_owned(), FontId::new(13.5, FontFamily::Proportional), fg)
    };
    painter.galley(rect.center() - galley.size() / 2.0, galley, fg);
    response
}

/// Call-to-action pill: tinted fill plus an accent outline, so it reads as a
/// button rather than as a toggle that happens to be on.
pub fn action_pill(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    let fg = p.accent_deep;
    let (size, _) = pill_geometry(ui, text, 13.5, fg, 30.0, 36.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(18), p.accent_container);
    painter.rect_stroke(rect, CornerRadius::same(18), Stroke::new(1.0, p.accent), egui::StrokeKind::Inside);
    let galley = painter.layout_no_wrap(text.to_owned(), bold(13.5), fg);
    painter.galley(rect.center() - galley.size() / 2.0, galley, fg);
    response
}

/// Compact tinted chip (holiday badges, 宜/忌 items).
pub fn chip(ui: &mut Ui, _p: &Palette, text: &str, fg: Color32, bg: Color32, font_size: f32, bold_face: bool) {
    let font = if bold_face {
        bold(font_size)
    } else {
        FontId::new(font_size, FontFamily::Proportional)
    };
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, fg);
    let size = Vec2::new(galley.size().x + 14.0, galley.size().y + 8.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(8), bg);
    painter.galley(rect.center() - galley.size() / 2.0, galley, fg);
}

pub fn circle_button(ui: &mut Ui, _p: &Palette, glyph: &str, bg: Color32, fg: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::click());
    let painter = ui.painter();
    painter.circle_filled(rect.center(), 20.0, bg);
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, glyph, bold(18.0), fg);
    response
}

pub fn switch(ui: &mut Ui, p: &Palette, on: &mut bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(48.0, 30.0), Sense::click());
    if response.clicked() {
        *on = !*on;
    }
    let track = if *on { p.accent } else { p.surface_sunken };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(15), track);
    let knob_x = if *on { rect.right() - 15.0 } else { rect.left() + 15.0 };
    painter.circle_filled(egui::pos2(knob_x, rect.center().y), 11.0, Color32::WHITE);
    response
}

pub fn switch_row(ui: &mut Ui, p: &Palette, title: &str, subtitle: Option<&str>, on: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(title).size(16.0).color(p.text_primary));
            if let Some(s) = subtitle {
                ui.label(RichText::new(s).size(12.5).color(p.text_secondary));
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if switch(ui, p, on).clicked() {
                changed = true;
            }
        });
    });
    changed
}

pub fn divider(ui: &mut Ui, p: &Palette) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, p.border);
}

/// 1px hairline across the current width, used to separate chrome from content.
pub fn hairline(ui: &mut Ui, p: &Palette) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::ZERO, p.border);
}

/// Full-width flat row that acts like a list item.
pub fn row_button<R>(ui: &mut Ui, _p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> Response {
    let response = ui
        .scope(|ui| {
            ui.set_width(ui.available_width());
            add(ui);
        })
        .response;
    response.interact(Sense::click())
}

/// Accent colours cycled by event id so the agenda is not one flat pink.
pub fn event_tint(p: &Palette, id: i64) -> (Color32, Color32) {
    match id.rem_euclid(5) {
        0 => (p.accent, p.accent_container),
        1 => (p.mint_text, p.mint_container),
        2 => (p.lavender_text, p.lavender_container),
        3 => (p.blue_text, p.blue_container),
        _ => (p.peach_text, p.peach_container),
    }
}
