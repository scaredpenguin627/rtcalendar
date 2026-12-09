//! Gregorian civil-date arithmetic on *epoch days*.
//!
//! The whole crate speaks in epoch days — days since 1970-01-01 in the local
//! civil calendar, exactly what `java.time.LocalDate.toEpochDay()` returns.
//! That keeps the JNI contract timezone-free: Kotlin decides what "today" is,
//! Rust only does calendar maths.
//!
//! The conversions are Howard Hinnant's `days_from_civil` / `civil_from_days`
//! algorithms, which are proleptic-Gregorian, exact for every year in this
//! crate's supported range and free of both loops and floating point.

/// First Gregorian year served by [`crate::api`] (full coverage).
pub const MIN_YEAR: i32 = 1900;
/// Last Gregorian year served by [`crate::api`] (full coverage).
pub const MAX_YEAR: i32 = 2100;

/// True when a Gregorian date falls in the supported 1900–2100 window.
pub fn in_supported_range(year: i32, month: u32, day: u32) -> bool {
    (MIN_YEAR..=MAX_YEAR).contains(&year) && is_valid_date(year, month, day)
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

pub fn is_valid_date(year: i32, month: u32, day: u32) -> bool {
    (1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month)
}

/// Days since 1970-01-01 for a civil date.
///
/// The year is only restricted by `i32`; `1900..=2100` is what the public API
/// accepts, but the maths is exact for the whole proleptic Gregorian range.
pub fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year as i64 - 1 } else { year as i64 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400; // [0, 399]
    let m = month as i64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + day as i64 - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146_097 + doe - 719_468
}

/// Inverse of [`days_from_civil`].
pub fn civil_from_days(epoch_day: i64) -> (i32, u32, u32) {
    let z = epoch_day + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    (y as i32 + if m <= 2 { 1 } else { 0 }, m as u32, d as u32)
}

/// ISO weekday: 1 = Monday … 7 = Sunday. 1970-01-01 (epoch day 0) was a Thursday.
pub fn weekday(epoch_day: i64) -> u32 {
    (epoch_day + 3).rem_euclid(7) as u32 + 1
}

/// `YYYY-MM-DD`, used for the `date` field of the JSON contract.
pub fn format_date(year: i32, month: u32, day: u32) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_day_anchors() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(1969, 12, 31), -1);
        assert_eq!(days_from_civil(2000, 1, 1), 10957);
        assert_eq!(days_from_civil(2024, 2, 29), 19782);
        assert_eq!(days_from_civil(1900, 1, 31), -25537);
    }

    #[test]
    fn round_trip_every_supported_day() {
        let start = days_from_civil(1900, 1, 1);
        let end = days_from_civil(2100, 12, 31);
        let mut day = start;
        while day <= end {
            let (y, m, d) = civil_from_days(day);
            assert_eq!(days_from_civil(y, m, d), day);
            assert!(is_valid_date(y, m, d));
            day += 1;
        }
    }

    #[test]
    fn weekdays() {
        assert_eq!(weekday(0), 4); // 1970-01-01 Thursday
        assert_eq!(weekday(days_from_civil(2026, 12, 9)), 3); // Wednesday
        assert_eq!(weekday(days_from_civil(2023, 1, 22)), 7); // Sunday
        assert_eq!(weekday(days_from_civil(2026, 2, 17)), 2); // Tuesday
    }

    #[test]
    fn validity() {
        assert!(!is_valid_date(2023, 2, 29));
        assert!(is_valid_date(2024, 2, 29));
        assert!(!is_valid_date(1900, 2, 29));
        assert!(is_valid_date(2000, 2, 29));
        assert!(!is_valid_date(2023, 0, 1));
        assert!(!is_valid_date(2023, 13, 1));
        assert!(!is_valid_date(2023, 4, 31));
        assert!(is_valid_date(2023, 4, 30));
    }
}
