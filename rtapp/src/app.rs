//! Application shell: state, persistence, navigation and the frame loop.

use crate::civil::{Date, DAY_MS};
use crate::data::{self, Event, HolidayEntry, Settings, Store};
use crate::platform;
use crate::theme::{self, Mode, Palette};
use crate::ui::editor::Editor;
use eframe::egui;
use rtcore::api::{DayInfo, MonthDay, RepeatSpec};
use std::collections::HashMap;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Route {
    Calendar,
    Agenda,
    Settings,
    Day(Date),
    Editor,
}

#[derive(Clone, Debug)]
pub struct Cell {
    pub date: Date,
    pub in_month: bool,
    pub month_day: Option<MonthDay>,
    pub holiday: Option<HolidayEntry>,
    pub has_events: bool,
}

/// An open "delete this event?" confirmation.
#[derive(Clone)]
pub struct DeleteTarget {
    pub id: i64,
    pub title: String,
    pub from_editor: bool,
}

pub struct App {
    pub store: Store,
    pub settings: Settings,
    pub events: Vec<Event>,
    pub holidays: HashMap<i64, HolidayEntry>,
    pub holiday_source: String,
    pub holiday_count: usize,
    pub holiday_imported: bool,

    pub today: Date,
    pub month: Date,
    pub selected: Date,
    pub cells: Vec<Cell>,
    pub selected_day: Option<DayInfo>,

    pub route: Route,
    pub back_stack: Vec<Route>,
    pub sheet_date: Option<Date>,
    /// Horizontal pager state: current offset in points, the offset it settles
    /// towards, and which month to apply once the settle finishes.
    pub swipe_offset: f32,
    pub swipe_start_x: f32,
    pub swipe_target: f32,
    pub swipe_dir: i32,
    pub cells_prev: Vec<Cell>,
    pub cells_next: Vec<Cell>,
    /// Which month `cells_prev`/`cells_next` were built for (None = stale).
    pub neighbours_for: Option<Date>,
    pub editor: Option<Editor>,
    pub pending_delete: Option<DeleteTarget>,

    pub toast: Option<(String, f64)>,
    pub engine_error: Option<String>,
    pub notifications_enabled: bool,
    pub exact_alarm_allowed: bool,
    pub picker_pending: bool,
    pub last_style_mode: Option<Mode>,
    pub remote_meta: Option<data::RemoteMeta>,
    pub last_remote_poll: f64,
    pub last_today_check: f64,
    pub holiday_check_done: bool,
    pub remote_mtime: Option<std::time::SystemTime>,
    /// Widget state is rewritten at most once a second: writing three JSON
    /// files and broadcasting a widget refresh on every tap made the UI stall.
    pub widget_dirty: bool,
    pub last_widget_write: f64,
    /// Memoised 黄历 + events of one day, so a screen that stays open does not
    /// recompute them on every frame.
    pub day_cache: Option<(Date, DayInfo, Vec<Event>)>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(gl) = cc.gl.as_ref() {
            unsafe {
                use eframe::glow::HasContext as _;
                let mut samples = [0i32];
                gl.get_parameter_i32_slice(eframe::glow::SAMPLES, &mut samples);
                let mut depth = [0i32];
                gl.get_parameter_i32_slice(eframe::glow::DEPTH_BITS, &mut depth);
                let mut stencil = [0i32];
                gl.get_parameter_i32_slice(eframe::glow::STENCIL_BITS, &mut stencil);
                log::warn!(
                    "GL samples={} depth={} stencil={}",
                    samples[0], depth[0], stencil[0]
                );
            }
        }
        theme::install_fonts(&cc.egui_ctx);
        let store = Store::new();
        let settings = store.load_settings();
        let events = store.load_events();

        let (holidays, holiday_source, holiday_count, holiday_imported) = load_holidays(&store);
        let remote_meta = store.remote_meta();
        // Start from the file that is already there, otherwise the first poll
        // sees a "new" file and announces an update on every launch.
        let remote_mtime = std::fs::metadata(store.dir.join("remote-holidays.json"))
            .and_then(|m| m.modified())
            .ok();

        let today = Date::today();
        let mut app = App {
            store,
            settings,
            events,
            holidays,
            holiday_source,
            holiday_count,
            holiday_imported,
            today,
            month: today.first_of_month(),
            selected: today,
            cells: Vec::new(),
            selected_day: None,
            route: Route::Calendar,
            back_stack: Vec::new(),
            sheet_date: None,
            swipe_offset: 0.0,
            swipe_start_x: 0.0,
            swipe_target: 0.0,
            swipe_dir: 0,
            cells_prev: Vec::new(),
            cells_next: Vec::new(),
            neighbours_for: None,
            editor: None,
            pending_delete: None,
            toast: None,
            engine_error: None,
            notifications_enabled: platform::notifications_enabled(),
            exact_alarm_allowed: platform::exact_alarm_allowed(),
            picker_pending: false,
            last_style_mode: None,
            remote_meta,
            last_remote_poll: 0.0,
            last_today_check: 0.0,
            holiday_check_done: false,
            remote_mtime,
            widget_dirty: false,
            last_widget_write: 0.0,
            day_cache: None,
        };
        app.rebuild_month();
        app.select_day(today);
        app.reschedule_reminders();
        app.write_widget_state();
        platform::refresh_widgets();
        app
    }

    pub fn mode(&self) -> Mode {
        match self.settings.theme_mode.as_str() {
            "LIGHT" => Mode::Light,
            "DARK" => Mode::Dark,
            "BLACK" => Mode::Black,
            _ => Mode::System,
        }
    }

    pub fn palette(&self) -> Palette {
        theme::palette(self.mode())
    }

    // ------------------------------------------------------------- data ops

    pub fn save_settings(&mut self) {
        self.store.save_settings(&self.settings);
        self.mark_widget_dirty();
    }

    pub fn save_events(&mut self) {
        self.store.save_events(&self.events);
        self.day_cache = None;
        self.rebuild_month();
        self.reschedule_reminders();
        self.mark_widget_dirty();
    }

    /// Ask for a widget-state rewrite; `logic()` flushes it at most once a second.
    pub fn mark_widget_dirty(&mut self) {
        self.widget_dirty = true;
    }

    fn flush_widget_state(&mut self) -> bool {
        if !self.widget_dirty {
            return false;
        }
        let now = now_seconds();
        if now - self.last_widget_write < 1.0 {
            return true;
        }
        self.widget_dirty = false;
        self.last_widget_write = now;
        self.write_widget_state();
        platform::refresh_widgets();
        false
    }

    /// 黄历 + events of one day, computed once per date and reused while the
    /// screen stays on it.
    pub fn day_data(&mut self, date: Date) -> (DayInfo, Vec<Event>) {
        if let Some((cached_date, info, events)) = &self.day_cache {
            if *cached_date == date {
                return (info.clone(), events.clone());
            }
        }
        let info = rtcore::api::day_info(date.year, date.month, date.day);
        let events = self.events_on(date);
        self.day_cache = Some((date, info.clone(), events.clone()));
        (info, events)
    }

    /// Everything the Kotlin widget shim reads. `calendar.json` carries the
    /// almanac/holiday data so the widgets never need JNI or the bundled data.
    pub fn write_widget_state(&self) {
        self.store.save_settings(&self.settings);
        self.store.save_events(&self.events);

        let mut months = Vec::new();
        let mut occurrences: HashMap<i64, i32> = HashMap::new();
        let mut window_start = i64::MAX;
        let mut window_end = i64::MIN;

        // Always cover a wide window around *today* (the widgets show the
        // current month even when the user browses far away in the app), plus
        // whatever month the app itself is showing.
        let mut month_keys: Vec<(i32, u32)> = Vec::new();
        for offset in -6..=6 {
            let month = self.today.first_of_month().add_months(offset);
            month_keys.push((month.year, month.month));
        }
        for offset in -2..=2 {
            let month = self.month.first_of_month().add_months(offset);
            if !month_keys.contains(&(month.year, month.month)) {
                month_keys.push((month.year, month.month));
            }
        }
        for (year, month_number) in month_keys {
            let month = Date::new(year, month_number, 1);
            let days = rtcore::api::month_days(month.year, month.month);
            if let Some(first) = days.first() {
                window_start = window_start.min(first.epoch_day);
            }
            if let Some(last) = days.last() {
                window_end = window_end.max(last.epoch_day);
            }
            let json_days: Vec<serde_json::Value> = days
                .iter()
                .map(|day| {
                    let holiday = self.holidays.get(&day.epoch_day);
                    serde_json::json!({
                        "day": day.day,
                        "epochDay": day.epoch_day,
                        "weekday": day.weekday,
                        "lunarDayName": day.lunar_day_name,
                        "lunarMonthName": day.lunar_month_name,
                        "solarTerm": day.solar_term,
                        "festivals": day.festivals,
                        "holiday": holiday.map(|h| serde_json::json!({
                            "name": h.name,
                            "off": h.off,
                        })),
                    })
                })
                .collect();
            months.push(serde_json::json!({
                "year": month.year,
                "month": month.month,
                "days": json_days,
            }));
        }

        if window_start <= window_end {
            for event in &self.events {
                for epoch in self.occurrences(event, window_start, 400) {
                    if epoch > window_end {
                        break;
                    }
                    *occurrences.entry(epoch).or_insert(0) += 1;
                }
            }
        }

        self.store
            .write_value("calendar.json", &serde_json::json!({ "months": months }));
        self.store
            .write_value("occurrences.json", &serde_json::json!({ "days": occurrences }));
    }

    pub fn upsert_event(&mut self, mut event: Event) {
        if event.id == 0 {
            event.id = self.store.next_event_id(&self.events);
            event.created_at = now_millis() / 1000;
        }
        match self.events.iter_mut().find(|e| e.id == event.id) {
            Some(existing) => *existing = event,
            None => self.events.push(event),
        }
        self.events.sort_by_key(|e| e.start_epoch_day * 1440 + e.start_minute as i64);
        self.save_events();
        self.toast("已保存日程");
    }

    /// Open the 1.x-style confirmation instead of deleting straight away.
    pub fn ask_delete(&mut self, id: i64, from_editor: bool) {
        if let Some(event) = self.events.iter().find(|event| event.id == id) {
            self.pending_delete = Some(DeleteTarget {
                id,
                title: event.title.clone(),
                from_editor,
            });
        }
    }

    /// Runs from the confirmation dialog, so the UI layer only calls this.
    pub fn perform_delete(&mut self) {
        let Some(target) = self.pending_delete.take() else {
            return;
        };
        self.delete_event(target.id);
        if target.from_editor {
            self.editor = None;
            self.back();
        }
    }

    pub fn delete_event(&mut self, id: i64) {
        self.events.retain(|e| e.id != id);
        self.save_events();
        self.toast("已删除日程");
    }

    pub fn events_on(&self, date: Date) -> Vec<Event> {
        let epoch = date.to_epoch_day();
        let mut result: Vec<Event> = self
            .events
            .iter()
            .filter(|event| self.occurs_on(event, epoch))
            .cloned()
            .collect();
        result.sort_by_key(|e| (e.all_day, e.start_minute));
        result
    }

    pub fn occurrences(&self, event: &Event, from_epoch_day: i64, limit: usize) -> Vec<i64> {
        if !event.repeat.is_repeating() {
            return if event.start_epoch_day >= from_epoch_day {
                vec![event.start_epoch_day]
            } else {
                vec![]
            };
        }
        let spec: RepeatSpec = event.repeat.to_spec(event.start_epoch_day);
        rtcore::api::expand(&spec, from_epoch_day, limit)
    }

    pub fn occurs_on(&self, event: &Event, epoch_day: i64) -> bool {
        if !event.repeat.is_repeating() {
            return event.start_epoch_day == epoch_day;
        }
        self.occurrences(event, epoch_day, 1)
            .first()
            .map(|d| *d == epoch_day)
            .unwrap_or(false)
    }

    // -------------------------------------------------------------- calendar

    pub fn rebuild_month(&mut self) {
        let first = self.month.first_of_month();
        self.cells = self.build_grid(first);
        // Neighbour pages are only needed while swiping: building them at
        // startup tripled the lunar work and made the first frame late.
        self.cells_prev.clear();
        self.cells_next.clear();
        self.neighbours_for = None;
    }

    /// Builds the neighbouring month grids once, on first drag.
    pub fn ensure_neighbours(&mut self) {
        if self.neighbours_for == Some(self.month) && !self.cells_prev.is_empty() {
            return;
        }
        let first = self.month.first_of_month();
        self.cells_prev = self.build_grid(first.add_months(-1));
        self.cells_next = self.build_grid(first.add_months(1));
        self.neighbours_for = Some(self.month);
    }

    /// One month of grid cells; the neighbouring pages reuse this.
    pub fn build_grid(&self, first: Date) -> Vec<Cell> {
        let offset = if self.settings.week_start_monday {
            first.weekday() as i64 - 1
        } else {
            (first.weekday() % 7) as i64
        };
        let grid_start = first.add_days(-offset);
        let mut cells = Vec::with_capacity(42);

        // Month metadata for the three months the grid can touch.
        let months = [
            first.add_months(-1),
            first,
            first.add_months(1),
        ];
        let mut month_lookup: HashMap<i64, MonthDay> = HashMap::new();
        for m in months {
            for day in rtcore::api::month_days(m.year, m.month) {
                month_lookup.insert(day.epoch_day, day);
            }
        }

        // One expansion per event for the whole grid window; the old code
        // expanded every event once per cell (42x the work on every tap).
        let grid_start_epoch = grid_start.to_epoch_day();
        let grid_end = grid_start_epoch + 41;
        let mut event_days: std::collections::HashSet<i64> = std::collections::HashSet::new();
        for event in &self.events {
            for epoch in self.occurrences(event, grid_start_epoch, 42) {
                if epoch > grid_end {
                    break;
                }
                event_days.insert(epoch);
            }
        }

        for i in 0..42i64 {
            let date = grid_start.add_days(i);
            let epoch = date.to_epoch_day();
            let month_day = month_lookup.get(&epoch).cloned();
            let holiday = self.holidays.get(&epoch).cloned();
            let has_events = event_days.contains(&epoch);
            cells.push(Cell {
                date,
                in_month: date.year == first.year && date.month == first.month,
                month_day,
                holiday,
                has_events,
            });
        }
        cells
    }

    pub fn select_day(&mut self, date: Date) {
        self.selected = date;
        self.month = date.first_of_month();
        let info = rtcore::api::day_info(date.year, date.month, date.day);
        let ok = info.ok;
        self.selected_day = if ok { Some(info) } else { None };
        self.engine_error = if ok {
            None
        } else {
            Some("黄历内核返回了错误".to_owned())
        };
        self.rebuild_month();
    }

    pub fn show_month(&mut self, month: Date) {
        // Paging the app does not change what the widgets show: their window
        // always covers today +/- 6 months, so no widget rewrite is queued.
        self.month = month.first_of_month();
        self.rebuild_month();
    }

    pub fn go_today(&mut self) {
        self.today = Date::today();
        self.select_day(self.today);
    }

    // ----------------------------------------------------------- navigation

    pub fn navigate(&mut self, route: Route) {
        if self.route == route {
            return;
        }
        self.back_stack.push(self.route.clone());
        self.route = route;
    }

    pub fn back(&mut self) {
        if let Some(previous) = self.back_stack.pop() {
            self.route = previous;
        }
    }

    /// Handles the Android back gesture. Returns false when the system should
    /// finish the activity (already at the calendar root).
    pub fn handle_back(&mut self) -> bool {
        if self.sheet_date.is_some() {
            self.sheet_date = None;
            return true;
        }
        if let Some(previous) = self.back_stack.pop() {
            if matches!(self.route, Route::Editor) {
                self.editor = None;
            }
            self.route = previous;
            return true;
        }
        if self.route != Route::Calendar {
            if matches!(self.route, Route::Editor) {
                self.editor = None;
            }
            self.route = Route::Calendar;
            return true;
        }
        false
    }

    fn can_handle_back(&self) -> bool {
        self.sheet_date.is_some() || !self.back_stack.is_empty() || self.route != Route::Calendar
    }

    // ---------------------------------------------------------------- toast

    pub fn toast(&mut self, message: impl Into<String>) {
        let now = now_seconds();
        self.toast = Some((message.into(), now));
        platform::toast(&self.toast.as_ref().unwrap().0);
    }

    // ------------------------------------------------------------- holidays

    pub fn reload_holidays(&mut self) {
        let (holidays, source, count, imported) = load_holidays(&self.store);
        self.holidays = holidays;
        self.holiday_source = source;
        self.holiday_count = count;
        self.holiday_imported = imported;
        self.remote_meta = self.store.remote_meta();
        self.day_cache = None;
        self.rebuild_month();
        self.mark_widget_dirty();
    }

    /// Kick off a background holiday refresh (Kotlin downloads + writes JSON).
    pub fn holiday_years(&self) -> Option<std::ops::RangeInclusive<i32>> {
        let mut min = i32::MAX;
        let mut max = i32::MIN;
        for epoch in self.holidays.keys() {
            let year = Date::from_epoch_day(*epoch).year;
            min = min.min(year);
            max = max.max(year);
        }
        if min <= max { Some(min..=max) } else { None }
    }

    pub fn maybe_update_holidays(&mut self, force: bool) {
        platform::maybe_update_holidays(force);
        self.last_remote_poll = 0.0;
        if force {
            self.toast("正在更新节假日…");
        }
    }

    /// `months` = 0 disables the refresh, otherwise 1/3/6/12.
    pub fn set_holiday_interval(&mut self, months: i32) {
        let months = months.clamp(0, 12);
        self.settings.holiday_update_months = months;
        self.settings.auto_update_holidays = months > 0;
        self.save_settings();
        if months > 0 {
            self.maybe_update_holidays(true);
        }
    }

    /// The Kotlin downloader writes `remote-holidays.json`; pick it up within a
    /// few seconds without restarting the app.
    fn poll_remote_holidays(&mut self) {
        let path = self.store.dir.join("remote-holidays.json");
        let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        if mtime != self.remote_mtime {
            self.remote_mtime = mtime;
            if mtime.is_some() {
                let before = (self.holiday_count, self.holiday_source.clone());
                self.reload_holidays();
                let after = (self.holiday_count, self.holiday_source.clone());
                if after != before {
                    self.toast("节假日已更新");
                }
            }
        }
    }

    pub fn import_holidays(&mut self, name: &str, text: &str) {
        match crate::importer::parse(text) {
            Ok(entries) if !entries.is_empty() => {
                let file = data::HolidayFile {
                    schema: 2,
                    source: format!("已导入：{name}"),
                    entries,
                };
                self.store.save_imported_holidays(&file);
                self.reload_holidays();
                let count = self.holiday_count;
                self.toast(format!("导入 {count} 条节假日"));
            }
            Ok(_) => self.toast("没有识别到任何日期"),
            Err(err) => self.toast(format!("解析失败：{err}")),
        }
    }

    pub fn clear_imported_holidays(&mut self) {
        self.store.clear_imported_holidays();
        self.reload_holidays();
        self.toast("已恢复内置节假日");
    }

    // ------------------------------------------------------------- reminders

    /// Arms the next few occurrences of every reminder. Re-run after edits and
    /// whenever the app comes to the foreground.
    pub fn reschedule_reminders(&mut self) {
        platform::cancel_reminders();
        let now_ms = now_millis();
        let today = Date::today().to_epoch_day();
        for event in &self.events {
            let Some(reminder) = event.reminder_minutes else {
                continue;
            };
            // Look from yesterday so a reminder later today is still armed.
            for epoch in self.occurrences(event, today - 1, 10) {
                // `epoch` is a local civil date, so the UTC instant is the
                // local midnight minus the timezone offset.
                let trigger_ms = epoch * DAY_MS
                    + (if event.all_day { 9 * 60 } else { event.start_minute as i64 }) * 60_000
                    - reminder as i64 * 60_000
                    - platform::utc_offset_ms();
                if trigger_ms > now_ms {
                    platform::schedule_reminder(
                        event.id,
                        trigger_ms,
                        &event.title,
                        &format!("{} {}", event.time_label(), event.date().iso()),
                    );
                }
            }
        }
    }

    // ---------------------------------------------------------------- frame

    fn check_picked_file(&mut self) {
        if let Some(file) = platform::take_picked_file() {
            self.picker_pending = false;
            self.import_holidays(&file.name, &file.text);
        }
    }

}

impl eframe::App for App {
    /// Non-UI work (file pickups, style setup, timers) — eframe calls this once
    /// per frame even when the window is hidden.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = now_seconds();
        if now - self.last_today_check > 2.0 {
            self.last_today_check = now;
            let actual = Date::today();
            if actual != self.today {
                self.today = actual;
                self.rebuild_month();
                self.day_cache = None;
                self.mark_widget_dirty();
                ctx.request_repaint();
            }
        }
        if !self.holiday_check_done && now > 1.5 {
            self.holiday_check_done = true;
            platform::maybe_update_holidays(false);
        }
        if now - self.last_remote_poll > 5.0 {
            self.last_remote_poll = now;
            self.poll_remote_holidays();
        }
        if self.flush_widget_state() {
            ctx.request_repaint_after(std::time::Duration::from_millis(300));
        }
        if platform::take_back_request() {
            self.handle_back();
        }
        platform::set_back_available(self.can_handle_back());
        self.check_picked_file();

        let palette = self.palette();
        if self.last_style_mode != Some(self.mode()) {
            theme::apply_style(ctx, &palette);
            self.last_style_mode = Some(self.mode());
        }

        ctx.request_repaint_after(std::time::Duration::from_secs(20));
        if let Some((_, shown_at)) = self.toast.clone() {
            if now_seconds() - shown_at > 2.5 {
                self.toast = None;
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(30));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let palette = self.palette();
        let (inset_top, inset_bottom) = platform::system_bar_insets();

        // Paint the whole window first: egui only fills what widgets draw.
        ui.painter()
            .rect_filled(ui.max_rect(), egui::CornerRadius::ZERO, palette.background);

        let show_nav = matches!(
            self.route,
            Route::Calendar | Route::Agenda | Route::Settings
        );
        if show_nav {
            egui::Panel::bottom("nav")
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(palette.surface)
                    .inner_margin(egui::Margin {
                        left: 12,
                        right: 12,
                        top: 6,
                        bottom: 6 + inset_bottom as i8,
                    }),
            )
                .show(ui, |ui| {
                    crate::ui::nav_bar(self, ui, &palette);
                });
        }

        let content_margin = egui::Margin {
            left: 16,
            right: 16,
            top: 4 + inset_top as i8,
            // sub-pages have no nav bar, so they have to keep clear of the
            // gesture bar themselves
            bottom: if show_nav { 6 } else { 8 + inset_bottom as i8 },
        };
        egui::Frame::new()
            .fill(palette.background)
            .inner_margin(content_margin)
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width());
                match self.route.clone() {
                    Route::Calendar => crate::ui::calendar::screen(self, ui, &palette),
                    Route::Agenda => crate::ui::agenda::screen(self, ui, &palette),
                    Route::Settings => crate::ui::settings::screen(self, ui, &palette),
                    Route::Day(date) => crate::ui::day::screen(self, ui, &palette, date),
                    Route::Editor => crate::ui::editor::screen(self, ui, &palette),
                }
            });

        // The confirmation floats above every screen, nav bar included.
        crate::ui::delete_dialog(self, ui, &palette);
    }
}

fn load_holidays(store: &Store) -> (HashMap<i64, HolidayEntry>, String, usize, bool) {
    if let Some(imported) = store.load_imported_holidays() {
        let map = data::holiday_map(&imported);
        let count = map.len();
        let source = if imported.source.is_empty() {
            "已导入".to_owned()
        } else {
            imported.source
        };
        (map, source, count, true)
    } else {
        let bundled = data::bundled_holidays();
        let merged = data::merge_holidays(&bundled, store.load_remote_holidays().as_ref());
        let map = data::holiday_map(&merged);
        let count = map.len();
        let source = if merged.source.is_empty() {
            "内置".to_owned()
        } else {
            merged.source
        };
        (map, source, count, false)
    }
}

pub fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn now_seconds() -> f64 {
    now_millis() as f64 / 1000.0
}

pub fn weekday_labels(monday_first: bool) -> [&'static str; 7] {
    if monday_first {
        ["一", "二", "三", "四", "五", "六", "日"]
    } else {
        ["日", "一", "二", "三", "四", "五", "六"]
    }
}
