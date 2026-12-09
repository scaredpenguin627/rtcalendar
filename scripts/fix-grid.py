p = "rtapp/src/ui/calendar.rs"
s = open(p, encoding="utf-8").read()

old_grid_start = """    let mut clicked: Option<Date> = None;
    let settings = app.settings.clone();
    let today = app.today;
    let selected = app.selected;

    let area = ui
        .scope(|ui| {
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
        })
        .response;

    // Horizontal swipe flips the month, the way every calendar app does it.
    let swipe = ui.interact(area.rect, egui::Id::new("month_swipe"), Sense::drag());
"""
new_grid_start = """    let mut clicked: Option<Date> = None;
    let settings = app.settings.clone();
    let today = app.today;
    let selected = app.selected;

    let grid_rect = egui::Rect::from_min_size(
        ui.cursor().min,
        Vec2::new(width, cell_height * 6.0),
    );
    ui.allocate_rect(grid_rect, Sense::hover());
    // Registered before the cells so a cell click still wins over the swipe.
    let swipe = ui.interact(grid_rect, egui::Id::new("month_swipe"), Sense::drag());

    let mut grid_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(grid_rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    for row in 0..6 {
        grid_ui.horizontal(|ui| {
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
"""
assert old_grid_start in s, "grid block not found"
s = s.replace(old_grid_start, new_grid_start)

# solar terms are sometimes reported as festivals; give them the term colour
s = s.replace('''pub fn festival_color(p: &Palette, name: &str) -> Color32 {
    if is_foreign_festival(name) {
        p.foreign_festival
    } else {
        p.cn_festival
    }
}''', '''const SOLAR_TERMS: [&str; 24] = [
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
}''')
open(p, "w", encoding="utf-8").write(s)
print("grid + term colours patched")
