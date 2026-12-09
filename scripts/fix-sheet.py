p = "rtapp/src/ui/calendar.rs"
s = open(p, encoding="utf-8").read()

# --- swipe: reset on start, ignore a month change as a tap ---
old = '''    if swipe.dragged() {
        app.swipe_dx += ui.ctx().input(|i| i.pointer.delta().x);
    }
    if swipe.drag_stopped() {
        let dx = std::mem::take(&mut app.swipe_dx);
        if dx < -60.0 {
            let next = app.month.first_of_month().add_months(1);
            app.show_month(next);
        } else if dx > 60.0 {
            let previous = app.month.first_of_month().add_months(-1);
            app.show_month(previous);
        }
    }

    if let Some(date) = clicked {
        app.select_day(date);
        app.sheet_date = Some(date);
    }'''
new = '''    if swipe.drag_started() {
        app.swipe_dx = 0.0;
    }
    if swipe.dragged() {
        app.swipe_dx += ui.ctx().input(|i| i.pointer.delta().x);
    }
    if swipe.drag_stopped() {
        let dx = std::mem::take(&mut app.swipe_dx);
        if dx < -70.0 {
            let next = app.month.first_of_month().add_months(1);
            app.show_month(next);
            return;
        } else if dx > 70.0 {
            let previous = app.month.first_of_month().add_months(-1);
            app.show_month(previous);
            return;
        }
    }

    if let Some(date) = clicked {
        app.select_day(date);
        app.sheet_date = Some(date);
    }'''
assert old in s
s = s.replace(old, new)

# --- rewrite the sheet body so every widget lives in sheet_ui ---
start = s.index("fn day_sheet(")
end = s.index("fn floating_add(")
sheet = '''fn day_sheet(app: &mut App, ui: &mut egui::Ui, p: &Palette, date: Date) {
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
    let info = rtcore::api::day_info(date.year, date.month, date.day);
    let events = app.events_on(date);
    let days_away = date.to_epoch_day() - app.today.to_epoch_day();
    let mut edit_event: Option<i64> = None;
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
                                ui.label(
                                    RichText::new(&event.title).size(15.0).color(p.text_primary),
                                );
                            });
                        })
                        .response;
                    if ui
                        .interact(row.rect, egui::Id::new(("sheet_event", event.id)), Sense::click())
                        .clicked()
                    {
                        edit_event = Some(event.id);
                    }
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

'''
s = s[:start] + sheet + s[end:]
open(p, "w", encoding="utf-8").write(s)
print("sheet rewritten")
