//! Small civil-date helpers. The domain core owns lunar/astronomical maths;
//! this is only the Gregorian arithmetic the UI needs (grid layout, stepping).

pub const DAY_MS: i64 = 86_400_000;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Date {
    pub fn new(year: i32, month: u32, day: u32) -> Self {
        Date { year, month, day }
    }

    /// Days since 1970-01-01 (Howard Hinnant's civil_from_days).
    pub fn to_epoch_day(self) -> i64 {
        let y = self.year as i64 - if self.month <= 2 { 1 } else { 0 };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = (self.month as i64 + 9) % 12;
        let doy = (153 * mp + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    pub fn from_epoch_day(days: i64) -> Self {
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = (y + if month <= 2 { 1 } else { 0 }) as i32;
        Date { year, month, day }
    }

    pub fn today() -> Self {
        let ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        // The device timezone is applied by the platform when it sets the clock;
        // epoch days are civil dates, so use local offset from the OS.
        Self::from_epoch_day(local_days_since_epoch(ms))
    }

    pub fn weekday(&self) -> u32 {
        // 1970-01-01 was a Thursday (4).
        // 1970-01-01 was a Thursday (4). 1=Mon .. 7=Sun.
        let d = self.to_epoch_day();
        (((d + 3).rem_euclid(7)) + 1) as u32
    }

    pub fn is_weekend(&self) -> bool {
        self.weekday() >= 6
    }

    pub fn add_days(self, days: i64) -> Self {
        Self::from_epoch_day(self.to_epoch_day() + days)
    }

    pub fn add_months(self, months: i32) -> Self {
        let total = (self.year * 12 + self.month as i32 - 1) + months;
        let year = total.div_euclid(12);
        let month = (total.rem_euclid(12) + 1) as u32;
        Date::new(year, month, self.day.min(days_in_month(year, month)))
    }

    pub fn first_of_month(self) -> Self {
        Date::new(self.year, self.month, 1)
    }

    pub fn days_in_month(&self) -> u32 {
        days_in_month(self.year, self.month)
    }

    pub fn month_label(&self) -> String {
        format!("{}月", self.month)
    }

    pub fn weekday_label(&self) -> &'static str {
        match self.weekday() {
            1 => "周一",
            2 => "周二",
            3 => "周三",
            4 => "周四",
            5 => "周五",
            6 => "周六",
            _ => "周日",
        }
    }

    pub fn iso(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 30,
    }
}

/// Local wall-clock days since the epoch. The platform gives us the timezone
/// offset through the environment at startup; if it is unavailable we fall back
/// to UTC (the calendar still works, only "today" may be off near midnight).
fn local_days_since_epoch(ms: i64) -> i64 {
    let offset_minutes = std::env::var("TZ_OFFSET_MINUTES")
        .ok()
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0);
    (ms + offset_minutes * 60_000).div_euclid(DAY_MS)
}

pub fn format_ymd(date: Date) -> String {
    format!("{}年{}月{}日", date.year, date.month, date.day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for days in [-40_000i64, -1, 0, 1, 20_796, 47_000] {
            let d = Date::from_epoch_day(days);
            assert_eq!(d.to_epoch_day(), days, "{d:?}");
        }
    }

    #[test]
    fn known_dates() {
        assert_eq!(Date::new(1970, 1, 1).to_epoch_day(), 0);
        assert_eq!(Date::new(2026, 12, 9).to_epoch_day(), 20_796);
        assert_eq!(Date::new(2026, 12, 9).weekday(), 3);
        assert_eq!(Date::new(1970, 1, 1).weekday(), 4);
        assert_eq!(Date::new(2026, 12, 13).weekday(), 7);
        assert_eq!(Date::new(2024, 2, 29).to_epoch_day(), 19_782);
        assert_eq!(Date::new(2024, 1, 31).add_months(1), Date::new(2024, 2, 29));
        assert_eq!(Date::new(2023, 12, 15).add_months(1), Date::new(2024, 1, 15));
        assert_eq!(Date::new(2026, 1, 1).add_months(-1), Date::new(2025, 12, 1));
    }
}
