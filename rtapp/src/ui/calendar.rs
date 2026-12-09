//! Month calendar: the home screen.

use crate::app::{App, Route, Cell};
use crate::civil::Date;
use crate::theme::{self, Palette};
use eframe::egui::{self, Color32, CornerRadius, FontId, RichText, Sense, Stroke, Vec2};

pub fn screen(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    header(app, ui, p);
    weekday_row(app, ui, p);
    grid(app, ui, p);
    ui.add_space(6.0);
    selected_card(app, ui, p);
    floating_add(app, ui, p);
}

fn header(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{}年", app.month.year))
                        .size(16.0)
                        .color(p.text_secondary),
                );
                ui.label(theme::strong(
                    format!("{}月", app.month.month),
                    38.0,
                    p.text_primary,
                ));
            });
            if let Some(day) = &app.selected_day {
                ui.label(
                    RichText::new(format!(
                        "{}{}年 · 农历{}",
                        day.lunar.year_name, day.lunar.zodiac, day.lunar.month_name
                    ))
                    .size(13.0)
                    .color(p.text_secondary),
                );
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::circle_button(ui, p, ">", p.lavender_container, p.lavender_text).clicked() {
                let next = app.month.first_of_month().add_months(1);
                app.show_month(next);
            }
            if theme::action_pill(ui, p, "今天").clicked() {
                app.go_today();
            }
            if theme::circle_button(ui, p, "<", p.lavender_container, p.lavender_text).clicked() {
                let previous = app.month.first_of_month().add_months(-1);
                app.show_month(previous);
            }
        });
    });
    ui.add_space(4.0);
}

fn weekday_row(app: &App, ui: &mut egui::Ui, p: &Palette) {
    let labels = crate::app::weekday_labels(app.settings.week_start_monday);
    let width = ui.available_width();
    let cell = width / 7.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (index, label) in labels.iter().enumerate() {
            let weekend = if app.settings.week_start_monday {
                index >= 5
            } else {
                index == 0 || index == 6
            };
            let (rect, _) = ui.allocate_exact_size(Vec2::new(cell, 22.0), Sense::hover());
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                *label,
                FontId::new(13.0, egui::FontFamily::Proportional),
                if weekend { p.weekend } else { p.text_secondary },
            );
        }
    });
}

fn grid(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    let width = ui.available_width();
    let cell = width / 7.0;
    let cell_height = 56.0;
    let mut clicked: Option<Date> = None;
    let settings = app.settings.clone();
    let today = app.today;
    let selected = app.selected;

    for row in 0..6 {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for col in 0..7 {
                let index = row * 7 + col;
                let Some(cell_data) = app.cells.get(index).cloned() else {
                    continue;
                };
                cell_widget(
                    ui,
                    p,
                    &cell_data,
                    Vec2::new(cell, cell_height),
                    &settings,
                    today,
                    selected,
                    &mut clicked,
                );
            }
        });
    }

    if let Some(date) = clicked {
        app.select_day(date);
        // Tapping a day opens that day, like 1.x did.
        app.navigate(Route::Day(date));
    }
}

#[allow(clippy::too_many_arguments)]
fn cell_widget(
    ui: &mut egui::Ui,
    p: &Palette,
    cell: &Cell,
    size: Vec2,
    settings: &crate::data::Settings,
    today: Date,
    selected: Date,
    clicked: &mut Option<Date>,
) {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *clicked = Some(cell.date);
    }
    let is_selected = cell.date == selected;
    let is_today = cell.date == today;
    let painter = ui.painter();

    // Today is a solid accent block with a white number; any other selected
    // day is a tinted block with an accent outline.
    if is_today {
        painter.rect_filled(rect.shrink2(Vec2::new(3.0, 3.0)), CornerRadius::same(14), p.accent);
    } else if is_selected {
        let inner = rect.shrink2(Vec2::new(3.0, 3.0));
        painter.rect_filled(inner, CornerRadius::same(14), p.accent_container);
        painter.rect_stroke(
            inner,
            CornerRadius::same(14),
            Stroke::new(1.5, p.accent),
            egui::StrokeKind::Inside,
        );
    }

    let weekend = cell.date.is_weekend();
    let number_color = if is_today {
        Color32::WHITE
    } else if is_selected {
        p.accent_deep
    } else if !cell.in_month {
        p.text_tertiary.gamma_multiply(0.72)
    } else if weekend {
        p.weekend
    } else {
        p.text_primary
    };

    painter.text(
        egui::pos2(rect.center().x, rect.top() + 17.0),
        egui::Align2::CENTER_CENTER,
        cell.date.day.to_string(),
        theme::bold(if cell.in_month { 19.0 } else { 15.0 }),
        number_color,
    );

    // 休 / 班 badge, parked in the top-right corner so the number stays centred.
    if settings.show_holiday {
        if let Some(holiday) = &cell.holiday {
            let (bg, fg) = if holiday.off {
                (p.mint_container, p.mint_text)
            } else {
                (p.peach_container, p.peach_text)
            };
            let badge_rect = egui::Rect::from_min_size(
                egui::pos2(rect.right() - 21.0, rect.top() + 7.0),
                Vec2::new(15.0, 13.0),
            );
            painter.rect_filled(badge_rect, CornerRadius::same(4), bg);
            painter.text(
                badge_rect.center(),
                egui::Align2::CENTER_CENTER,
                if holiday.off { "休" } else { "班" },
                theme::bold(9.5),
                fg,
            );
        }
    }

    // Secondary line: festival > solar term > lunar day. Neighbouring months
    // keep their line too, dimmed, so a month boundary still reads as a date.
    if settings.show_lunar && cell.in_month {
        if let Some(day) = &cell.month_day {
            let (text, color, emphasised) = if let Some(festival) = day.festivals.first() {
                (festival.clone(), p.blue_text, true)
            } else if let Some(term) = &day.solar_term {
                (term.clone(), p.lavender_text, true)
            } else {
                (day.lunar_day_name.clone(), p.text_secondary, false)
            };
            let (color, emphasised) = if is_today {
                // The today cell is a solid accent block, so the line has to be
                // white to stay readable on it.
                (Color32::WHITE, emphasised)
            } else if cell.in_month {
                (color, emphasised)
            } else {
                (p.text_tertiary, false)
            };
            if !text.is_empty() {
                let font = if emphasised {
                    theme::bold(11.0)
                } else {
                    FontId::new(11.0, egui::FontFamily::Proportional)
                };
                painter.text(
                    egui::pos2(rect.center().x, rect.top() + 38.0),
                    egui::Align2::CENTER_CENTER,
                    text,
                    font,
                    color,
                );
            }
        }
    }

    if settings.show_dots && cell.has_events && cell.in_month {
        painter.circle_filled(
            egui::pos2(rect.center().x, rect.bottom() - 7.0),
            2.4,
            if is_today { Color32::WHITE } else { p.accent },
        );
    }
}

fn selected_card(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    let date = app.selected;
    let mut open_detail = false;
    let mut edit_event: Option<i64> = None;
    let events = app.events_on(date);
    let info = app.selected_day.clone();

    theme::card(ui, p, |ui| {
        ui.horizontal(|ui| {
            ui.label(theme::strong(
                format!("{}月{}日", date.month, date.day),
                19.0,
                p.text_primary,
            ));
            ui.label(
                RichText::new(date.weekday_label())
                    .size(14.0)
                    .color(p.text_secondary),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(egui::Button::new(theme::strong("查看", 14.0, p.accent_deep)).frame(false))
                    .clicked()
                {
                    open_detail = true;
                }
            });
        });

        let mut line = String::new();
        if let Some(info) = &info {
            line.push_str(&format!("农历{}", info.lunar.full));
            if let Some(term) = &info.solar_term {
                line.push_str(&format!(" · {term}"));
            }
            if let Some(almanac) = &info.almanac {
                if !almanac.yi.is_empty() {
                    line.push_str(&format!(" · 宜{}", almanac.yi.iter().take(2).cloned().collect::<Vec<_>>().join("、")));
                }
            }
        }
        ui.label(RichText::new(line).size(13.0).color(p.text_secondary));
        ui.add_space(8.0);

        if events.is_empty() {
            ui.label(RichText::new("这一天还没有安排").size(14.0).color(p.text_tertiary));
        } else {
            for event in events.iter().take(3) {
                let (bar, _) = theme::event_tint(p, event.id);
                let row = ui
                    .scope(|ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (dot, _) = ui.allocate_exact_size(Vec2::new(4.0, 28.0), Sense::hover());
                            ui.painter().rect_filled(dot, CornerRadius::same(2), bar);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&event.title).size(15.0).color(p.text_primary));
                                let mut sub = event.time_label();
                                if event.repeat.is_repeating() {
                                    sub.push_str(" · ");
                                    sub.push_str(&event.repeat.summary());
                                }
                                ui.label(RichText::new(sub).size(12.0).color(p.text_secondary));
                            });
                        });
                    })
                    .response;
                if ui
                    .interact(
                        row.rect,
                        egui::Id::new(("card_event", event.id)),
                        Sense::click(),
                    )
                    .clicked()
                {
                    edit_event = Some(event.id);
                }
            }
        }
    });

    if open_detail {
        app.navigate(Route::Day(date));
    }
    if let Some(id) = edit_event {
        if let Some(event) = app.events.iter().find(|e| e.id == id) {
            let editor = crate::ui::editor::Editor::new(Some(event), date);
            app.editor = Some(editor);
            app.navigate(Route::Editor);
        }
    }
}

fn floating_add(app: &mut App, ui: &egui::Ui, p: &Palette) {
    let screen = ui.max_rect();
    let position = egui::pos2(screen.right() - 86.0, screen.bottom() - 96.0);
    let mut add = false;
    egui::Area::new(egui::Id::new("calendar_fab"))
        .fixed_pos(position)
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(58.0), Sense::click());
            let painter = ui.painter();
            // Soft halo instead of a hard drop shadow.
            painter.circle_filled(rect.center(), 34.0, p.accent_soft.gamma_multiply(0.55));
            painter.circle_filled(rect.center(), 29.0, p.accent);
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "+",
                theme::bold(28.0),
                Color32::WHITE,
            );
            if response.clicked() {
                add = true;
            }
        });
    if add {
        let editor = crate::ui::editor::Editor::new(None, app.selected);
        app.editor = Some(editor);
        app.navigate(Route::Editor);
    }
}
