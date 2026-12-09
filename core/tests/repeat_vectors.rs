//! Recurrence expansion tests against fixed vectors.
//!
//! The date vectors are chosen so a wrong convention (week start, clamp rule,
//! lunar 30th fallback) fails loudly instead of silently drifting.

use rtcore::api::{self, RepeatSpec};
use rtcore::solar;

fn day(y: i32, m: u32, d: u32) -> i64 {
    solar::days_from_civil(y, m, d)
}

fn spec(kind: &str, interval: i32, start: i64) -> RepeatSpec {
    RepeatSpec {
        kind: kind.to_string(),
        interval,
        start_epoch_day: start,
        count: None,
        until_epoch_day: None,
        weekdays: Vec::new(),
        lunar_month: None,
        lunar_day: None,
        leap: false,
    }
}

fn dates(stamps: &[i64]) -> Vec<String> {
    stamps
        .iter()
        .map(|&e| {
            let (y, m, d) = solar::civil_from_days(e);
            format!("{y:04}-{m:02}-{d:02}")
        })
        .collect()
}

#[test]
fn none_returns_the_start_day_only() {
    let start = day(2026, 12, 9);
    assert_eq!(api::expand(&spec("NONE", 1, start), start, 10), vec![start]);
    assert!(api::expand(&spec("NONE", 1, start), start + 1, 10).is_empty());
    assert!(api::expand(&spec("NONE", 1, start), start, 0).is_empty());
}

#[test]
fn daily_and_every_other_day() {
    let start = day(2026, 12, 9);
    assert_eq!(
        dates(&api::expand(&spec("DAILY", 1, start), start, 3)),
        vec!["2026-12-09", "2026-12-10", "2026-12-11"]
    );
    assert_eq!(
        dates(&api::expand(&spec("DAILY", 2, start), start, 4)),
        vec!["2026-12-09", "2026-12-11", "2026-12-13", "2026-12-15"]
    );
    // fromEpochDay trims the head but count is measured on the whole series.
    let mut counted = spec("DAILY", 2, start);
    counted.count = Some(3);
    assert_eq!(
        dates(&api::expand(&counted, start + 3, 10)),
        vec!["2026-12-13"]
    );
}

#[test]
fn weekly_multi_select_and_interval() {
    let start = day(2026, 12, 9); // Wednesday
    let mut weekly = spec("WEEKLY", 1, start);
    weekly.weekdays = vec![1, 3, 5];
    assert_eq!(
        dates(&api::expand(&weekly, start, 6)),
        vec![
            "2026-12-09",
            "2026-12-11",
            "2026-12-14",
            "2026-12-16",
            "2026-12-18",
            "2026-12-21"
        ]
    );
    // Every other week: the week containing the start, then skip one.
    let mut biweekly = spec("WEEKLY", 2, start);
    biweekly.weekdays = vec![1, 5];
    assert_eq!(
        dates(&api::expand(&biweekly, start, 4)),
        vec!["2026-12-11", "2026-12-21", "2026-12-25", "2027-01-04"]
    );
    // Empty weekdays inherits the start weekday.
    assert_eq!(
        dates(&api::expand(&spec("WEEKLY", 1, start), start, 2)),
        vec!["2026-12-09", "2026-12-16"]
    );
}

#[test]
fn monthly_31st_crosses_february_and_april() {
    let start = day(2026, 1, 31);
    assert_eq!(
        dates(&api::expand(&spec("MONTHLY", 1, start), start, 6)),
        vec![
            "2026-01-31",
            "2026-02-28",
            "2026-03-31",
            "2026-04-30",
            "2026-05-31",
            "2026-06-30"
        ]
    );
    // Leap year February.
    let start = day(2024, 1, 31);
    let got = dates(&api::expand(&spec("MONTHLY", 1, start), start, 2));
    assert_eq!(got, vec!["2024-01-31", "2024-02-29"]);
    // Every 2 months.
    let start = day(2026, 1, 31);
    assert_eq!(
        dates(&api::expand(&spec("MONTHLY", 2, start), start, 3)),
        vec!["2026-01-31", "2026-03-31", "2026-05-31"]
    );
}

#[test]
fn yearly_february_29_clamps() {
    let start = day(2024, 2, 29);
    assert_eq!(
        dates(&api::expand(&spec("YEARLY", 1, start), start, 5)),
        vec![
            "2024-02-29",
            "2025-02-28",
            "2026-02-28",
            "2027-02-28",
            "2028-02-29"
        ]
    );
    // Every 4 years stays on the leap day.
    let start = day(2024, 2, 29);
    assert_eq!(
        dates(&api::expand(&spec("YEARLY", 4, start), start, 3)),
        vec!["2024-02-29", "2028-02-29", "2032-02-29"]
    );
}

#[test]
fn lunar_yearly_follows_the_lunar_calendar() {
    // 2024-02-10 正月初一 → replay every 春节.
    let start = day(2024, 2, 10);
    let mut lunar = spec("LUNAR_YEARLY", 1, start);
    lunar.lunar_month = Some(1);
    lunar.lunar_day = Some(1);
    assert_eq!(
        dates(&api::expand(&lunar, start, 5)),
        vec![
            "2024-02-10",
            "2025-01-29",
            "2026-02-17",
            "2027-02-06",
            "2028-01-26"
        ]
    );

    // 中秋 八月十五 for the next few years.
    let mut mid_autumn = spec("LUNAR_YEARLY", 1, day(2026, 9, 25));
    mid_autumn.lunar_month = Some(8);
    mid_autumn.lunar_day = Some(15);
    assert_eq!(
        dates(&api::expand(&mid_autumn, day(2026, 9, 25), 3)),
        vec!["2026-09-25", "2027-09-15", "2028-10-03"]
    );

    // A 30th day in a 29-day month falls back to the month's last day.
    let mut eve = spec("LUNAR_YEARLY", 1, day(2024, 1, 1));
    eve.lunar_month = Some(12);
    eve.lunar_day = Some(30);
    let got = api::expand(&eve, day(2024, 1, 1), 3);
    let lunar_dates: Vec<(i32, u32, u32)> = got
        .iter()
        .map(|&e| {
            let info = api::day_info(
                solar::civil_from_days(e).0,
                solar::civil_from_days(e).1,
                solar::civil_from_days(e).2,
            );
            (info.lunar.year, info.lunar.month, info.lunar.day)
        })
        .collect();
    for (_, month, day) in lunar_dates {
        assert_eq!(month, 12);
        assert!(day == 29 || day == 30);
    }

    // Leap-month series skips years without that leap month (闰二月: 2023, 2042).
    let mut leap = spec("LUNAR_YEARLY", 1, day(2023, 1, 1));
    leap.lunar_month = Some(2);
    leap.lunar_day = Some(1);
    leap.leap = true;
    let got = api::expand(&leap, day(2023, 1, 1), 2);
    assert_eq!(dates(&got), vec!["2023-03-22", "2042-03-22"]);
}

#[test]
fn until_count_and_limit() {
    let start = day(2026, 12, 9);

    let mut until = spec("DAILY", 1, start);
    until.until_epoch_day = Some(start + 2);
    assert_eq!(
        dates(&api::expand(&until, start, 100)),
        vec!["2026-12-09", "2026-12-10", "2026-12-11"]
    );

    let mut count = spec("DAILY", 1, start);
    count.count = Some(3);
    assert_eq!(
        dates(&api::expand(&count, start, 100)),
        vec!["2026-12-09", "2026-12-10", "2026-12-11"]
    );
    assert_eq!(api::expand(&count, start, 2).len(), 2);

    // limit = 0 is an empty page, not permanent.
    assert!(api::expand(&spec("DAILY", 1, start), start, 0).is_empty());

    // until earlier than start: empty, no hang.
    let mut impossible = spec("DAILY", 1, start);
    impossible.until_epoch_day = Some(start - 1);
    assert!(api::expand(&impossible, start, 10).is_empty());

    // count = 0: empty.
    let mut zero = spec("DAILY", 1, start);
    zero.count = Some(0);
    assert!(api::expand(&zero, start, 10).is_empty());
}

#[test]
fn impossible_and_pathological_rules_terminate() {
    // Daily from 1900, page at 2100: bounded work, one result.
    let start = day(1900, 1, 31);
    let got = api::expand(&spec("DAILY", 1, start), day(2100, 12, 31), 1);
    assert_eq!(dates(&got), vec!["2100-12-31"]);
    // interval larger than the representable range.
    assert_eq!(
        dates(&api::expand(&spec("YEARLY", 100000, start), start, 5)),
        vec!["1900-01-31"]
    );
    // zero interval is clamped to 1 rather than looping forever.
    assert_eq!(api::expand(&spec("DAILY", 0, start), start, 3).len(), 3);
    // unknown type → empty
    assert!(api::expand(&spec("FORTNIGHTLY", 1, start), start, 3).is_empty());
    // invalid weekdays → empty (no panic)
    let mut bad_weekday = spec("WEEKLY", 1, start);
    bad_weekday.weekdays = vec![0, 8];
    assert!(api::expand(&bad_weekday, start, 3).is_empty());
    // invalid lunar month → empty
    let mut bad_lunar = spec("LUNAR_YEARLY", 1, day(2024, 2, 10));
    bad_lunar.lunar_month = Some(13);
    assert!(api::expand(&bad_lunar, day(2024, 2, 10), 3).is_empty());
}

#[test]
fn json_face_round_trips_the_typed_rule() {
    let start = day(2026, 12, 9);
    let text = r#"{"type":"WEEKLY","interval":1,"startEpochDay":20796,
        "count":null,"untilEpochDay":null,"weekdays":[1,3,5],
        "lunarMonth":null,"lunarDay":null,"leap":false}"#;
    let json = api::expand_occurrences_json(text, start, 3);
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["ok"], true);
    assert_eq!(value["occurrences"].as_array().unwrap().len(), 3);
    let typed = RepeatSpec {
        kind: "WEEKLY".into(),
        interval: 1,
        start_epoch_day: start,
        count: None,
        until_epoch_day: None,
        weekdays: vec![1, 3, 5],
        lunar_month: None,
        lunar_day: None,
        leap: false,
    };
    let expected: Vec<i64> = api::expand(&typed, start, 3);
    let from_json: Vec<i64> = value["occurrences"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_i64().unwrap())
        .collect();
    assert_eq!(from_json, expected);

    // Malformed JSON is an ok:false answer, never a panic.
    let value: serde_json::Value = serde_json::from_str(&api::expand_occurrences_json(
        "{\"type\":\"WEEKLY\"",
        start,
        3,
    ))
    .unwrap();
    assert_eq!(value["ok"], false);
    assert!(value["error"].is_string());
}
