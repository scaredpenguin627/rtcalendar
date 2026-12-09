//! Settings: looks, calendar switches, widget look, holidays, permissions.

use crate::app::App;
use crate::platform;
use crate::theme::{self, Palette};
use eframe::egui::{self, RichText};

const ALPHAS: [(i32, &str); 5] = [(100, "100%"), (80, "80%"), (60, "60%"), (40, "40%"), (0, "透明")];
const THEMES: [(&str, &str); 4] = [("SYSTEM", "系统"), ("LIGHT", "浅色"), ("DARK", "深色"), ("BLACK", "纯黑")];

pub fn screen(app: &mut App, ui: &mut egui::Ui, p: &Palette) {
    let mut changed = false;

    egui::ScrollArea::vertical().show(ui, |ui| {
        crate::ui::page_title(ui, p, "设置", "");
        ui.add_space(2.0);

        // ------------------------------------------------------------ theme
        theme::section_label(ui, p, "外观");
        theme::card(ui, p, |ui| {
            ui.horizontal(|ui| {
                let width = (ui.available_width() - 24.0) / 4.0;
                for (mode, label) in THEMES {
                    let selected = app.settings.theme_mode == mode;
                    let (rect, response) = ui.allocate_exact_size(
                        egui::Vec2::new(width, 62.0),
                        egui::Sense::click(),
                    );
                    if response.clicked() {
                        app.settings.theme_mode = mode.to_owned();
                        changed = true;
                    }
                    let painter = ui.painter();
                    painter.rect_filled(
                        rect.shrink(2.0),
                        egui::CornerRadius::same(14),
                        match mode {
                            "DARK" => egui::Color32::from_rgb(0x2B, 0x26, 0x25),
                            "BLACK" => egui::Color32::BLACK,
                            "LIGHT" => egui::Color32::WHITE,
                            _ => p.surface_alt,
                        },
                    );
                    if selected {
                        painter.rect_stroke(
                            rect.shrink(2.0),
                            egui::CornerRadius::same(14),
                            egui::Stroke::new(1.6, p.accent),
                            egui::StrokeKind::Inside,
                        );
                    }
                    let dot_colors = [p.accent, p.mint, p.lavender];
                    for (i, color) in dot_colors.iter().enumerate() {
                        painter.circle_filled(
                            egui::pos2(rect.center().x - 12.0 + i as f32 * 12.0, rect.top() + 20.0),
                            4.0,
                            *color,
                        );
                    }
                    // The two dark previews are dark cards whatever the app
                    // theme is, so their label has to be light to stay readable.
                    let dark_card = matches!(mode, "DARK" | "BLACK");
                    let label_color = if dark_card {
                        egui::Color32::from_rgb(0xEC, 0xE8, 0xEE)
                    } else if selected {
                        p.accent_deep
                    } else {
                        p.text_secondary
                    };
                    painter.text(
                        egui::pos2(rect.center().x, rect.top() + 42.0),
                        egui::Align2::CENTER_CENTER,
                        label,
                        if selected {
                            theme::bold(12.5)
                        } else {
                            egui::FontId::new(12.5, egui::FontFamily::Proportional)
                        },
                        label_color,
                    );
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new("纯黑模式会关闭像素发光，OLED 屏上最省电。")
                    .size(12.0)
                    .color(p.text_tertiary),
            );
        });

        // -------------------------------------------------------- calendar
        theme::section_label(ui, p, "日历显示");
        theme::card(ui, p, |ui| {
            if theme::switch_row(ui, p, "每周从周一开始", Some("国内习惯周一开头"), &mut app.settings.week_start_monday) {
                changed = true;
            }
            theme::divider(ui, p);
            if theme::switch_row(ui, p, "显示农历", Some("格子里的农历日期、节日与节气"), &mut app.settings.show_lunar) {
                changed = true;
            }
            theme::divider(ui, p);
            if theme::switch_row(ui, p, "显示休 / 班", Some("法定节假日与调休上班标记"), &mut app.settings.show_holiday) {
                changed = true;
            }
            theme::divider(ui, p);
            if theme::switch_row(ui, p, "显示日程圆点", Some("有安排的日期下方显示小圆点"), &mut app.settings.show_dots) {
                changed = true;
            }
        });

        // ---------------------------------------------------------- widget
        theme::section_label(ui, p, "桌面小组件");
        theme::card(ui, p, |ui| {
            ui.label(RichText::new("风格").size(13.0).color(p.text_tertiary));
            ui.horizontal(|ui| {
                for (style, label) in [("MACARON", "马卡龙"), ("LARGE", "大字")] {
                    if theme::pill(ui, p, label, app.settings.widget_style == style).clicked() {
                        app.settings.widget_style = style.to_owned();
                        changed = true;
                    }
                }
            });
            ui.add_space(10.0);
            ui.label(RichText::new("背景不透明度").size(13.0).color(p.text_tertiary));
            ui.horizontal_wrapped(|ui| {
                for (alpha, label) in ALPHAS {
                    if theme::pill(ui, p, label, app.settings.widget_alpha == alpha).clicked() {
                        app.settings.widget_alpha = alpha;
                        changed = true;
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new("调到 0% 只剩数字和文字，直接压在壁纸上也不挡图；改完立刻生效，不用重新添加小组件。")
                    .size(12.0)
                    .color(p.text_tertiary),
            );
        });

        // -------------------------------------------------------- holidays
        theme::section_label(ui, p, "节假日数据");
        theme::card(ui, p, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(if app.holiday_imported { "已导入数据" } else { "内置数据" })
                            .size(16.0)
                            .color(p.text_primary),
                    );
                    ui.label(
                        RichText::new(format!("{} · 共 {} 天", app.holiday_source, app.holiday_count))
                            .size(12.0)
                            .color(p.text_tertiary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if app.holiday_imported
                        && ui
                            .add(egui::Button::new(RichText::new("恢复内置").size(12.5).color(p.accent)).frame(false))
                            .clicked()
                    {
                        app.clear_imported_holidays();
                    }
                });
            });
            theme::divider(ui, p);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("从文件导入").size(16.0).color(p.text_primary));
                    ui.label(
                        RichText::new("支持 JSON / TXT，导入后覆盖内置数据")
                            .size(12.0)
                            .color(p.text_tertiary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(egui::Button::new(RichText::new("选择文件").size(13.0).color(p.accent)).frame(false))
                        .clicked()
                    {
                        platform::request_file_picker();
                        app.picker_pending = true;
                    }
                });
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new("格式：每行一条「日期 名称 休/班」，也认 JSON 数组。")
                    .size(11.5)
                    .color(p.text_tertiary),
            );
            ui.label(
                RichText::new("2027-01-01 元旦 休\n2027-02-06 春节 班\n{\"entries\":[{\"date\":\"2027-01-01\",\"name\":\"元旦\",\"off\":true}]}")
                    .size(11.0)
                    .color(p.text_tertiary)
                    .monospace(),
            );
        });

        // ------------------------------------------------------ reminders
        theme::section_label(ui, p, "提醒");
        let notifications = platform::notifications_enabled();
        let exact = platform::exact_alarm_allowed();
        app.notifications_enabled = notifications;
        app.exact_alarm_allowed = exact;
        theme::card(ui, p, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("通知权限").size(16.0).color(p.text_primary));
                    if !notifications {
                        ui.label(
                            RichText::new("未开启，点这里去系统里打开")
                                .size(12.0)
                                .color(p.weekend),
                        );
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !notifications
                        && ui
                            .add(egui::Button::new(RichText::new("去开启").size(13.0).color(p.accent)).frame(false))
                            .clicked()
                    {
                        platform::open_notification_settings();
                    }
                });
            });
            theme::divider(ui, p);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("精确闹钟").size(16.0).color(p.text_primary));
                    if !exact {
                        ui.label(
                            RichText::new("未开启，到点可能晚几分钟")
                                .size(12.0)
                                .color(p.work),
                        );
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !exact
                        && ui
                            .add(egui::Button::new(RichText::new("去开启").size(13.0).color(p.accent)).frame(false))
                            .clicked()
                    {
                        platform::open_exact_alarm_settings();
                    }
                });
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new("提醒只在设定的那一刻唤醒手机，平时完全静默。")
                    .size(11.5)
                    .color(p.text_tertiary),
            );
        });

        // ----------------------------------------------------------- about
        theme::section_label(ui, p, "关于");
        theme::card(ui, p, |ui| {
            ui.label(theme::strong("软糖日历", 16.0, p.text_primary));
            ui.label(
                RichText::new(format!("v{} · 无广告 · 不联网", env!("CARGO_PKG_VERSION")))
                    .size(12.0)
                    .color(p.text_tertiary),
            );
            ui.add_space(6.0);
            for line in [
                "· Rust 日历内核：农历、节气、黄历离线计算",
                "· 农历与节气覆盖 1900–2100 年",
                "· 没有联网权限，没有常驻服务",
            ] {
                ui.label(RichText::new(line).size(12.0).color(p.text_secondary));
            }
            theme::divider(ui, p);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("开源项目 · MIT").size(11.0).color(p.text_tertiary));
            });
        });

        ui.add_space(24.0);
    });

    if changed {
        app.save_settings();
        app.rebuild_month();
    }
}
