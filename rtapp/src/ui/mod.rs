//! Shared screen chrome: bottom navigation, date picker, small helpers.

pub mod agenda;
pub mod calendar;
pub mod day;
pub mod editor;
pub mod settings;

use crate::app::{App, Route};
use crate::civil::Date;
use crate::theme::{self, Palette};
use eframe::egui::{self, Color32, CornerRadius, FontId, RichText, Sense, Stroke, Vec2};

/// Small line icons drawn by hand so the bottom bar does not depend on an
/// icon font. `kind`: 0 = calendar, 1 = agenda, 2 = settings.
fn nav_icon(painter: &egui::Painter, p: &Palette, center: egui::Pos2, kind: u8, color: Color32) {
    let stroke = Stroke::new(1.8, color);
    match kind {
        0 => {
            let rect = egui::Rect::from_center_size(center, Vec2::new(18.0, 16.0));
            painter.rect_stroke(rect, CornerRadius::same(4), stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 1.0, rect.top() + 5.5),
                    egui::pos2(rect.right() - 1.0, rect.top() + 5.5),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(rect.left() + 5.0, rect.top() - 2.5),
                    egui::pos2(rect.left() + 5.0, rect.top() + 2.0),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    egui::pos2(rect.right() - 5.0, rect.top() - 2.5),
                    egui::pos2(rect.right() - 5.0, rect.top() + 2.0),
                ],
                stroke,
            );
            for i in 0..3 {
                for j in 0..2 {
                    painter.circle_filled(
                        egui::pos2(rect.left() + 4.5 + i as f32 * 4.5, rect.top() + 9.5 + j as f32 * 3.5),
                        1.1,
                        color,
                    );
                }
            }
        }
        1 => {
            for j in 0..3 {
                let y = center.y - 5.0 + j as f32 * 5.0;
                painter.circle_filled(egui::pos2(center.x - 7.0, y), 1.5, color);
                painter.line_segment(
                    [egui::pos2(center.x - 3.0, y), egui::pos2(center.x + 8.0, y)],
                    stroke,
                );
            }
        }
        _ => {
            let knobs = [-3.0_f32, 3.0, -1.0];
            for (j, knob) in knobs.iter().enumerate() {
                let y = center.y - 5.0 + j as f32 * 5.0;
                painter.line_segment(
                    [egui::pos2(center.x - 8.0, y), egui::pos2(center.x + 8.0, y)],
                    stroke,
                );
                let knob_center = egui::pos2(center.x + knob, y);
                painter.circle_filled(knob_center, 2.8, p.surface);
                painter.circle_stroke(knob_center, 2.8, stroke);
            }
        }
    }
}

pub fn nav_bar(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    theme::hairline(ui, p);
    ui.add_space(6.0);
    let width = ui.available_width();
    let tab_width = width / 3.0;
    let mut clicked: Option<Route> = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (index, (route, label)) in [
            (Route::Calendar, "日历"),
            (Route::Agenda, "日程"),
            (Route::Settings, "设置"),
        ]
        .into_iter()
        .enumerate()
        {
            let selected = app.route == route;
            let (rect, response) = ui.allocate_exact_size(Vec2::new(tab_width, 52.0), Sense::click());
            if response.clicked() {
                clicked = Some(route.clone());
            }
            let painter = ui.painter();
            if selected {
                painter.rect_filled(
                    rect.shrink2(Vec2::new(tab_width * 0.16, 2.0)),
                    CornerRadius::same(16),
                    p.accent_soft,
                );
            }
            let color = if selected { p.accent_deep } else { p.text_secondary };
            nav_icon(
                painter,
                p,
                egui::pos2(rect.center().x, rect.top() + 18.0),
                index as u8,
                color,
            );
            let galley = if selected {
                painter.layout_no_wrap(label.to_owned(), theme::bold(13.0), color)
            } else {
                painter.layout_no_wrap(
                    label.to_owned(),
                    FontId::new(13.0, egui::FontFamily::Proportional),
                    color,
                )
            };
            painter.galley(
                egui::pos2(rect.center().x - galley.size().x / 2.0, rect.top() + 32.0),
                galley,
                color,
            );
        }
    });
    if let Some(route) = clicked {
        app.back_stack.clear();
        app.route = route;
    }
}

pub fn page_title(ui: &mut egui::Ui, p: &Palette, title: &str, subtitle: &str) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(theme::strong(title, 26.0, p.text_primary));
        if !subtitle.is_empty() {
            ui.label(RichText::new(subtitle).size(13.0).color(p.text_secondary));
        }
    });
    ui.add_space(4.0);
}

pub fn back_row(ui: &mut egui::Ui, p: &Palette, title: &str, subtitle: &str) -> bool {
    let mut back = false;
    ui.horizontal(|ui| {
        if theme::circle_button(ui, p, "<", p.lavender_container, p.lavender_text).clicked() {
            back = true;
        }
        ui.vertical(|ui| {
            ui.label(theme::strong(title, 17.0, p.text_primary));
            if !subtitle.is_empty() {
                ui.label(RichText::new(subtitle).size(12.5).color(p.text_secondary));
            }
        });
    });
    back
}

/// A single-line title that never grows past the space left on its row.
///
/// `reserve` keeps that many points free for whatever sits to the right of
/// the title (the trash bin in the day sheet). A title that does not fit is
/// cut with an ellipsis instead of pushing the rest of the row off-screen.
pub fn title_label(ui: &mut egui::Ui, text: &str, size: f32, color: Color32, reserve: f32) {
    let width = (ui.available_width() - reserve).max(40.0);
    ui.allocate_ui_with_layout(
        Vec2::new(width, ui.spacing().interact_size.y),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.add(egui::Label::new(RichText::new(text).size(size).color(color)).truncate());
        },
    );
}

/// Compact month grid used by the date picker popups.
pub fn date_picker(ui: &mut egui::Ui, p: &Palette, date: &mut Date, month: &mut Date) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        if theme::circle_button(ui, p, "<", p.lavender_container, p.lavender_text).clicked() {
            *month = month.first_of_month().add_months(-1);
        }
        ui.label(theme::strong(
            format!("{}年{}月", month.year, month.month),
            15.0,
            p.text_primary,
        ));
        if theme::circle_button(ui, p, ">", p.lavender_container, p.lavender_text).clicked() {
            *month = month.first_of_month().add_months(1);
        }
    });
    let labels = crate::app::weekday_labels(true);
    let width = ui.available_width().min(300.0);
    let cell = width / 7.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for label in labels {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(cell, 18.0), Sense::hover());
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                FontId::new(12.0, egui::FontFamily::Proportional),
                p.text_secondary,
            );
        }
    });
    let first = month.first_of_month();
    let offset = first.weekday() as i64 - 1;
    let start = first.add_days(-offset);
    for row in 0..6 {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for col in 0..7 {
                let day = start.add_days((row * 7 + col) as i64);
                let selected = day == *date;
                let (rect, response) = ui.allocate_exact_size(Vec2::new(cell, 32.0), Sense::click());
                if response.clicked() {
                    *date = day;
                    changed = true;
                }
                let painter = ui.painter();
                if selected {
                    painter.rect_filled(
                        rect.shrink2(Vec2::new(4.0, 2.0)),
                        CornerRadius::same(12),
                        p.accent,
                    );
                }
                let color = if selected {
                    Color32::WHITE
                } else if day.month == month.month {
                    p.text_primary
                } else {
                    p.text_tertiary
                };
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    day.day.to_string(),
                    if selected {
                        theme::bold(13.5)
                    } else {
                        FontId::new(13.5, egui::FontFamily::Proportional)
                    },
                    color,
                );
            }
        });
    }
    changed
}

/// The 1.x delete confirmation: a Material dialog with the event title in
/// 「」 and 取消 / 删除 at the bottom right.
///
/// Geometry and colours are measured from the 1.1.0 dialog on a Pixel 10a
/// (2.625 px/dp): a 276 x 191 dp card in the M3 surfaceContainerHigh tone
/// (#ECE6F0) under a 60% black scrim, centred 16 dp below the window centre;
/// title 24sp #3A3339, body 14sp #8A7F88, and two 14sp text buttons 24 dp
/// from the right edge, 27 dp from the bottom, 12 dp apart. A long title
/// wraps and the card grows, exactly like the original.
pub fn delete_dialog(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    let Some(target) = app.pending_delete.clone() else {
        return;
    };
    let window = ui.max_rect();
    let dim = ui.interact(window, egui::Id::new("delete_scrim"), Sense::click());
    ui.painter()
        .rect_filled(window, egui::CornerRadius::ZERO, egui::Color32::from_black_alpha(153));

    let dark = (p.background.r() as u32 + p.background.g() as u32 + p.background.b() as u32) < 300;
    let card_bg = if dark {
        egui::Color32::from_rgb(0x2E, 0x28, 0x33)
    } else {
        egui::Color32::from_rgb(0xEC, 0xE6, 0xF0)
    };
    let (title_color, body_color) = if dark {
        (p.text_primary, p.text_secondary)
    } else {
        (
            egui::Color32::from_rgb(0x3A, 0x33, 0x39),
            egui::Color32::from_rgb(0x8A, 0x7F, 0x88),
        )
    };

    // Lay the text out first: its height decides how tall the card has to be.
    let width = 276.0f32.min(window.width() - 40.0);
    let title = ui.painter().layout_no_wrap(
        "删除这条日程？".to_owned(),
        FontId::new(24.0, egui::FontFamily::Proportional),
        title_color,
    );
    let body = ui.painter().layout(
        format!("「{}」删除后无法恢复。", target.title),
        FontId::new(14.0, egui::FontFamily::Proportional),
        body_color,
        width - 48.0,
    );
    let title_height = title.size().y;
    let text_bottom = 25.0 + title_height + 15.0 + body.size().y;
    let height = (text_bottom + 20.0 + 40.0 + 27.0).max(191.0);
    let card = egui::Rect::from_center_size(
        egui::pos2(window.center().x, window.center().y + 16.0),
        egui::vec2(width, height),
    );
    ui.painter().rect_filled(card, egui::CornerRadius::same(28), card_bg);
    ui.painter()
        .galley(egui::pos2(card.left() + 24.0, card.top() + 25.0), title, title_color);
    ui.painter().galley(
        egui::pos2(card.left() + 24.0, card.top() + 25.0 + title_height + 15.0),
        body,
        body_color,
    );

    // Swallow clicks on the card itself, then the two text buttons on top.
    let _ = ui.interact(card, egui::Id::new("delete_card"), Sense::click());
    let button_size = egui::vec2(54.0, 40.0);
    let delete_rect = egui::Rect::from_min_size(
        egui::pos2(
            card.right() - 24.0 - button_size.x,
            card.bottom() - 27.0 - button_size.y,
        ),
        button_size,
    );
    let cancel_rect = egui::Rect::from_min_size(
        egui::pos2(delete_rect.left() - 12.0 - button_size.x, delete_rect.top()),
        button_size,
    );
    let button_font = FontId::new(14.0, egui::FontFamily::Proportional);
    ui.painter().text(
        delete_rect.center(),
        egui::Align2::CENTER_CENTER,
        "删除",
        button_font.clone(),
        egui::Color32::from_rgb(0xE5, 0x48, 0x4D),
    );
    ui.painter().text(
        cancel_rect.center(),
        egui::Align2::CENTER_CENTER,
        "取消",
        button_font,
        p.accent,
    );
    if ui
        .interact(delete_rect, egui::Id::new("delete_confirm"), Sense::click())
        .clicked()
    {
        app.perform_delete();
        return;
    }
    if ui
        .interact(cancel_rect, egui::Id::new("delete_cancel"), Sense::click())
        .clicked()
        || dim.clicked()
    {
        app.pending_delete = None;
    }
}
