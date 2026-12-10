//! Month calendar: the home screen, its day sheet and the widget-facing state.

use crate::app::{App, Route, Cell};
use crate::civil::Date;
use crate::theme::{self, Palette};
use eframe::egui::{self, Color32, CornerRadius, FontId, RichText, Sense, Stroke, Vec2};

/// Festivals that come from abroad; everything else counts as a Chinese one.
/// Keep in sync with `WidgetRender.FOREIGN_FESTIVALS` on the Kotlin side.
const FOREIGN_FESTIVALS: [&str; 9] = [
    "情人节",
    "愚人节",
    "母亲节",
    "父亲节",
    "万圣节",
    "感恩节",
    "平安夜",
    "圣诞节",
    "复活节",
];

pub fn is_foreign_festival(name: &str) -> bool {
    FOREIGN_FESTIVALS.contains(&name)
}

const SOLAR_TERMS: [&str; 24] = [
    "立春", "雨水", "惊蛰", "春分", "清明", "谷雨", "立夏", "小满", "芒种", "夏至",
    "小暑", "大暑", "立秋", "处暑", "白露", "秋分", "寒露", "霜降", "立冬", "小雪",
    "大雪", "冬至", "小寒", "大寒",
];

pub fn is_solar_term(name: &str) -> bool {
    SOLAR_TERMS.contains(&name)
}

pub fn festival_color(p: &Palette, name: &str) -> Color32 {
    if is_solar_term(name) {
        p.term
    } else if is_foreign_festival(name) {
        p.foreign_festival
    } else {
        p.cn_festival
    }
}

pub fn screen(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    header(app, ui, p);
    weekday_row(app, ui, p);
    grid(app, ui, p);
    ui.add_space(6.0);
    selected_card(app, ui, p);
    floating_add(app, ui, p);
    if let Some(date) = app.sheet_date {
        day_sheet(app, ui, p, date);
    }
}

fn header(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{}年", app.month.year))
                        .size(17.0)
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
            let (rect, _) = ui.allocate_exact_size(Vec2::new(cell, 20.0), Sense::hover());
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                *label,
                FontId::new(12.5, egui::FontFamily::Proportional),
                if weekend { p.weekend } else { p.text_secondary },
            );
        }
    });
}

fn grid(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    let width = ui.available_width();
    let cell_w = width / 7.0;
    let cell_h = 54.0;
    let grid_rect = egui::Rect::from_min_size(ui.cursor().min, Vec2::new(width, cell_h * 6.0));
    ui.allocate_rect(grid_rect, Sense::hover());

    let resp = ui.interact(
        grid_rect,
        egui::Id::new("month_pager"),
        Sense::click_and_drag(),
    );
    let dt = ui.ctx().input(|i| i.stable_dt).clamp(0.001, 0.05);

    // --- finger tracking ------------------------------------------------
    if resp.drag_started() {
        app.ensure_neighbours();
        app.swipe_target = 0.0;
        app.swipe_dir = 0;
        // Track the absolute finger position: summing per-frame deltas loses
        // distance whenever the app renders fewer frames than the input stream.
        if let Some(pos) = resp.interact_pointer_pos() {
            app.swipe_start_x = pos.x - app.swipe_offset;
        }
    }
    if resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let raw = pos.x - app.swipe_start_x;
            app.swipe_offset = if raw > width {
                width + (raw - width) * 0.22
            } else if raw < -width {
                -width + (raw + width) * 0.22
            } else {
                raw
            };
        }
    }
    if resp.drag_stopped() {
        // A short drag is enough now: either a fifth of the width, or a quick
        // flick (the thumb barely moves). Dragging edge-to-edge is no longer
        // required to change month.
        let velocity = ui.ctx().input(|i| i.pointer.velocity().x);
        let far = app.swipe_offset.abs() > width * 0.12;
        let fling = velocity.abs() > 240.0;
        let dir = if app.swipe_offset < -1.0 || velocity < -240.0 {
            1
        } else if app.swipe_offset > 1.0 || velocity > 240.0 {
            -1
        } else {
            0
        };
        if (far || fling) && dir != 0 {
            app.swipe_target = if dir > 0 { -width } else { width };
            app.swipe_dir = dir;
        } else {
            app.swipe_target = 0.0;
            app.swipe_dir = 0;
        }
    }

    // --- tap ------------------------------------------------------------
    if resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let local = pos - grid_rect.min - Vec2::new(app.swipe_offset, 0.0);
            let col = (local.x / cell_w).floor() as i32;
            let row = (local.y / cell_h).floor() as i32;
            if (0..7).contains(&col) && (0..6).contains(&row) {
                let index = (row * 7 + col) as usize;
                if let Some(cell) = app.cells.get(index) {
                    let date = cell.date;
                    app.select_day(date);
                    app.sheet_date = Some(date);
                }
            }
        }
    }

    // --- settle animation ----------------------------------------------
    if app.swipe_target != 0.0 || app.swipe_offset != 0.0 {
        let target = app.swipe_target;
        let k = 1.0 - (-dt * 22.0).exp();
        app.swipe_offset += (target - app.swipe_offset) * k;
        if (app.swipe_offset - target).abs() < 0.5 {
            app.swipe_offset = target;
            if target != 0.0 && app.swipe_dir != 0 {
                let next = app.month.first_of_month().add_months(app.swipe_dir);
                app.swipe_dir = 0;
                app.swipe_target = 0.0;
                app.swipe_offset = 0.0;
                app.show_month(next);
            } else {
                app.swipe_target = 0.0;
            }
        }
        ui.ctx().request_repaint();
    }

    // --- paint ----------------------------------------------------------
    let painter = ui.painter().with_clip_rect(grid_rect);
    let settings = app.settings.clone();
    let today = app.today;
    let selected = app.selected;
    let offset = app.swipe_offset;
    paint_cells(
        &painter, p, &app.cells, grid_rect.min, cell_w, cell_h, offset, &settings, today, selected,
    );
    if offset.abs() > 0.5 {
        let (neighbour, dx) = if offset > 0.0 {
            (&app.cells_prev, offset - width)
        } else {
            (&app.cells_next, offset + width)
        };
        paint_cells(
            &painter, p, neighbour, grid_rect.min, cell_w, cell_h, dx, &settings, today, selected,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_cells(
    painter: &egui::Painter,
    p: &Palette,
    cells: &[Cell],
    origin: egui::Pos2,
    cell_w: f32,
    cell_h: f32,
    dx: f32,
    settings: &crate::data::Settings,
    today: Date,
    selected: Date,
) {
    for (index, cell) in cells.iter().enumerate() {
        let col = (index % 7) as f32;
        let row = (index / 7) as f32;
        let rect = egui::Rect::from_min_size(
            origin + Vec2::new(col * cell_w + dx, row * cell_h),
            Vec2::new(cell_w, cell_h),
        );
        paint_cell(painter, p, cell, rect, settings, today, selected);
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_cell(
    painter: &egui::Painter,
    p: &Palette,
    cell: &Cell,
    rect: egui::Rect,
    settings: &crate::data::Settings,
    today: Date,
    selected: Date,
) {
    let is_selected = cell.date == selected;
    let is_today = cell.date == today;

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

    if settings.show_lunar && cell.in_month {
        if let Some(day) = &cell.month_day {
            let (text, color, emphasised) = if let Some(festival) = day.festivals.first() {
                (festival.clone(), festival_color(p, festival), true)
            } else if let Some(term) = &day.solar_term {
                (term.clone(), p.term, true)
            } else {
                (day.lunar_day_name.clone(), p.text_secondary, false)
            };
            let (color, emphasised) = if is_today {
                (Color32::WHITE, emphasised)
            } else {
                (color, emphasised)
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
    let mut open_sheet = false;
    let mut edit_event: Option<i64> = None;
    let (_, events) = app.day_data(date);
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
                    open_sheet = true;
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
                    line.push_str(&format!(
                        " · 宜{}",
                        almanac.yi.iter().take(2).cloned().collect::<Vec<_>>().join("、")
                    ));
                }
            }
        }
        ui.label(RichText::new(line).size(13.0).color(p.text_secondary));
        ui.add_space(8.0);

        if events.is_empty() {
            ui.label(RichText::new("这一天还没有安排").size(14.0).color(p.text_tertiary));
        } else {
            for event in events.iter().take(3) {
                let row = ui
                    .scope(|ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (dot, _) = ui.allocate_exact_size(Vec2::new(4.0, 28.0), Sense::hover());
                            ui.painter().rect_filled(dot, CornerRadius::same(2), p.accent);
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
                    .interact(row.rect, egui::Id::new(("card_event", event.id)), Sense::click())
                    .clicked()
                {
                    edit_event = Some(event.id);
                }
            }
        }
    });

    if open_sheet {
        app.sheet_date = Some(date);
    }
    if let Some(id) = edit_event {
        if let Some(event) = app.events.iter().find(|e| e.id == id) {
            app.editor = Some(crate::ui::editor::Editor::new(Some(event), date));
            app.navigate(Route::Editor);
        }
    }
}

/// The day sheet from 1.x: big day number, countdown, events, and the almanac.
fn day_sheet(app: &mut App, ui: &mut egui::Ui, p: &Palette, date: Date) {
    let screen = ui.max_rect();
    let dim = ui.interact(screen, egui::Id::new("sheet_dim"), Sense::click());
    ui.painter()
        .rect_filled(screen, CornerRadius::ZERO, Color32::from_black_alpha(90));

    let sheet_height = (screen.height() * 0.7).min(600.0);
    let sheet = egui::Rect::from_min_max(
        egui::pos2(screen.left(), screen.bottom() - sheet_height),
        screen.max,
    );
    ui.painter().rect_filled(
        sheet,
        egui::CornerRadius {
            nw: 26,
            ne: 26,
            sw: 0,
            se: 0,
        },
        p.surface,
    );

    let mut close = dim.clicked();
    let (info, events) = app.day_data(date);
    let days_away = date.to_epoch_day() - app.today.to_epoch_day();
    let mut edit_event: Option<i64> = None;
    let mut pending_delete: Option<i64> = None;
    let mut add_event = false;
    let mut open_day = false;

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(sheet.shrink2(Vec2::new(20.0, 12.0)))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    let sheet_ui = &mut child;

    let (handle_rect, _) = sheet_ui.allocate_exact_size(
        Vec2::new(sheet_ui.available_width(), 8.0),
        Sense::hover(),
    );
    sheet_ui.painter().rect_filled(
        egui::Rect::from_center_size(handle_rect.center(), Vec2::new(44.0, 4.0)),
        CornerRadius::same(2),
        p.border,
    );

    sheet_ui.add_space(8.0);
    sheet_ui.horizontal(|ui| {
        ui.label(
            RichText::new(date.day.to_string())
                .size(42.0)
                .font(theme::bold(42.0))
                .color(p.accent),
        );
        ui.vertical(|ui| {
            ui.add_space(10.0);
            ui.label(
                RichText::new(format!("{}月 · {}", date.month, date.weekday_label()))
                    .size(14.0)
                    .color(p.text_primary),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let countdown = match days_away {
                0 => "今天".to_owned(),
                d if d > 0 => format!("还有 {d} 天"),
                d => format!("{} 天前", -d),
            };
            ui.label(
                RichText::new(countdown)
                    .size(13.0)
                    .color(if days_away == 0 { p.accent_deep } else { p.text_secondary }),
            );
        });
    });

    let mut line = String::new();
    if info.ok {
        line = format!("农历{}", info.lunar.full);
        if !info.ganzhi.year.is_empty() {
            line = format!("{}{}年 · {}", info.ganzhi.year, info.lunar.zodiac, line);
        }
    }
    if !line.is_empty() {
        sheet_ui.label(RichText::new(line).size(12.5).color(p.text_secondary));
    }

    sheet_ui.add_space(8.0);
    theme::divider(sheet_ui, p);
    sheet_ui.add_space(6.0);

    egui::ScrollArea::vertical()
        .id_salt("day_sheet_scroll")
        .max_height(sheet_height - 210.0)
        .show(sheet_ui, |ui| {
            ui.label(RichText::new("当天的安排").size(13.0).color(p.text_secondary));
            ui.add_space(4.0);
            if events.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(2.0);
                    ui.label(RichText::new("这一天还空着").size(15.0).color(p.text_primary));
                    ui.label(
                        RichText::new("点下面的按钮，安排点什么吧")
                            .size(12.0)
                            .color(p.text_tertiary),
                    );
                });
            } else {
                for event in &events {
                    let row = ui
                        .scope(|ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(event.time_label())
                                        .size(13.0)
                                        .color(p.accent_deep),
                                );
                                // Keep the row inside the sheet: a long title is
                                // cut with an ellipsis instead of pushing the
                                // trash bin off-screen.
                                let title_width = (ui.available_width() - 38.0).max(40.0);
                                ui.allocate_ui_with_layout(
                                    egui::vec2(title_width, ui.spacing().interact_size.y),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&event.title)
                                                    .size(15.0)
                                                    .color(p.text_primary),
                                            )
                                            .truncate(),
                                        );
                                    },
                                );
                            });
                        })
                        .response;
                    // 1.x puts a trash bin on the right of every event row.
                    let trash_rect = egui::Rect::from_center_size(
                        egui::pos2(row.rect.right() - 16.0, row.rect.center().y),
                        Vec2::splat(32.0),
                    );
                    if ui
                        .interact(row.rect, egui::Id::new(("sheet_event", event.id)), Sense::click())
                        .clicked()
                    {
                        edit_event = Some(event.id);
                    }
                    let trash = ui.interact(
                        trash_rect,
                        egui::Id::new(("sheet_event_delete", event.id)),
                        Sense::click(),
                    );
                    if trash.clicked() {
                        pending_delete = Some(event.id);
                    }
                    draw_trash(
                        ui.painter(),
                        trash_rect,
                        if trash.hovered() { p.weekend } else { p.text_tertiary },
                    );
                }
            }

            if let Some(almanac) = &info.almanac {
                ui.add_space(8.0);
                theme::divider(ui, p);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("宜").size(12.0).color(p.mint_text));
                    ui.label(
                        RichText::new(almanac.yi.iter().take(5).cloned().collect::<Vec<_>>().join(" "))
                            .size(12.5)
                            .color(p.text_primary),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("忌").size(12.0).color(p.accent_deep));
                    ui.label(
                        RichText::new(almanac.ji.iter().take(5).cloned().collect::<Vec<_>>().join(" "))
                            .size(12.5)
                            .color(p.text_primary),
                    );
                });
                ui.label(
                    RichText::new(format!(
                        "{} · {} · {}",
                        almanac.zhi_shen.name, almanac.jian_chu, almanac.chong_sha
                    ))
                    .size(11.5)
                    .color(p.text_tertiary),
                );
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("完整黄历 ›").size(12.0).color(p.accent),
                        )
                        .frame(false),
                    )
                    .clicked()
                {
                    open_day = true;
                }
            }
        });

    sheet_ui.add_space(6.0);
    let (button_rect, _) = sheet_ui.allocate_exact_size(
        Vec2::new(sheet_ui.available_width(), 50.0),
        Sense::hover(),
    );
    ui.painter()
        .rect_filled(button_rect, CornerRadius::same(25), p.accent);
    ui.painter().text(
        button_rect.center(),
        egui::Align2::CENTER_CENTER,
        "＋ 添加日程",
        theme::bold(16.0),
        Color32::WHITE,
    );
    if ui
        .interact(button_rect, egui::Id::new("sheet_add"), Sense::click())
        .clicked()
    {
        add_event = true;
    }

    if let Some(id) = pending_delete {
        app.ask_delete(id, false);
    }
    if close {
        app.sheet_date = None;
    }
    if add_event {
        app.editor = Some(crate::ui::editor::Editor::new(None, date));
        app.sheet_date = None;
        app.navigate(Route::Editor);
    }
    if open_day {
        app.sheet_date = None;
        app.navigate(Route::Day(date));
    }
    if let Some(id) = edit_event {
        if let Some(event) = app.events.iter().find(|e| e.id == id) {
            app.editor = Some(crate::ui::editor::Editor::new(Some(event), date));
            app.sheet_date = None;
            app.navigate(Route::Editor);
        }
    }
}

fn floating_add(app: &mut App, ui: &egui::Ui, p: &Palette) {
    if app.sheet_date.is_some() {
        return;
    }
    let screen = ui.max_rect();
    let position = egui::pos2(screen.right() - 86.0, screen.bottom() - 96.0);
    let mut add = false;
    egui::Area::new(egui::Id::new("calendar_fab"))
        .fixed_pos(position)
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(58.0), Sense::click());
            ui.painter().circle_filled(rect.center(), 29.0, p.accent);
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "+",
                FontId::new(30.0, egui::FontFamily::Proportional),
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

/// Minimal trash glyph, drawn by hand because the bundled font has no icon.
fn draw_trash(painter: &egui::Painter, rect: egui::Rect, color: Color32) {
    let c = rect.center();
    let stroke = Stroke::new(1.5, color);
    painter.line_segment(
        [egui::pos2(c.x - 5.0, c.y - 5.0), egui::pos2(c.x + 5.0, c.y - 5.0)],
        stroke,
    );
    painter.line_segment(
        [egui::pos2(c.x - 2.0, c.y - 7.5), egui::pos2(c.x + 2.0, c.y - 7.5)],
        stroke,
    );
    painter.rect_stroke(
        egui::Rect::from_min_max(
            egui::pos2(c.x - 4.5, c.y - 3.0),
            egui::pos2(c.x + 4.5, c.y + 7.0),
        ),
        CornerRadius::same(2),
        stroke,
        egui::StrokeKind::Inside,
    );
    for dx in [-2.0f32, 0.0, 2.0] {
        painter.line_segment(
            [
                egui::pos2(c.x + dx, c.y - 0.5),
                egui::pos2(c.x + dx, c.y + 4.0),
            ],
            Stroke::new(1.2, color),
        );
    }
}
