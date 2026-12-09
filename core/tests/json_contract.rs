//! Byte-level contract tests: the JSON consumed by Kotlin must use exactly the
//! field names of `docs/ARCHITECTURE.md` §4 — no more, no less.

use serde_json::Value;

fn keys(value: &Value) -> Vec<String> {
    value
        .as_object()
        .expect("object")
        .keys()
        .cloned()
        .collect()
}

fn sorted(mut keys: Vec<String>) -> Vec<String> {
    keys.sort();
    keys
}

#[test]
fn day_info_field_names_are_exact() {
    let text = rtcore::api::day_info_json(2026, 12, 9);
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        sorted(keys(&value)),
        vec![
            "almanac",
            "date",
            "epochDay",
            "festivals",
            "ganzhi",
            "lunar",
            "ok",
            "solarTerm",
            "weekday"
        ]
    );
    assert_eq!(
        sorted(keys(&value["lunar"])),
        vec![
            "day",
            "dayName",
            "full",
            "leap",
            "month",
            "monthName",
            "year",
            "yearName",
            "zodiac"
        ]
    );
    assert_eq!(
        sorted(keys(&value["ganzhi"])),
        vec!["day", "month", "year"]
    );
    let almanac = &value["almanac"];
    assert_eq!(
        sorted(keys(almanac)),
        vec![
            "chongSha",
            "ji",
            "jianChu",
            "luckyGods",
            "naYin",
            "pengZu",
            "taiShen",
            "unluckyGods",
            "xiu",
            "yi",
            "zhiShen"
        ]
    );
    assert_eq!(sorted(keys(&almanac["zhiShen"])), vec!["luck", "name"]);
    assert_eq!(sorted(keys(&almanac["xiu"])), vec!["luck", "name"]);

    // Types
    assert!(value["epochDay"].is_i64());
    assert!(value["weekday"].is_u64());
    assert!(value["date"].is_string());
    assert!(value["solarTerm"].is_null());
    assert!(value["festivals"].is_array());
    for item in value["festivals"].as_array().unwrap() {
        assert!(item.is_string());
    }
    assert_eq!(almanac["pengZu"].as_array().unwrap().len(), 2);
    assert!(almanac["yi"].as_array().unwrap().iter().all(Value::is_string));
    assert!(almanac["ji"].as_array().unwrap().iter().all(Value::is_string));
}

#[test]
fn month_info_field_names_are_exact() {
    let text = rtcore::api::month_info_json(2026, 12);
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(sorted(keys(&value)), vec!["days", "month", "ok", "year"]);
    let days = value["days"].as_array().unwrap();
    assert_eq!(days.len(), 31);
    assert_eq!(
        sorted(keys(&days[0])),
        vec![
            "day",
            "epochDay",
            "festivals",
            "lunarDayName",
            "lunarMonthName",
            "solarTerm",
            "weekday"
        ]
    );
    // 2026-12-22 is 冬至, so the term is a string there and null elsewhere.
    let term_days: Vec<&Value> = days
        .iter()
        .filter(|d| d["solarTerm"].is_string())
        .collect();
    assert_eq!(term_days.len(), 2); // 大雪 (12-07) + 冬至 (12-22)
    assert_eq!(days[6]["solarTerm"], "大雪");
    assert_eq!(days[21]["solarTerm"], "冬至");
}

#[test]
fn expand_occurrences_field_names_are_exact() {
    let text = rtcore::api::expand_occurrences_json(
        r#"{"type":"DAILY","interval":1,"startEpochDay":20796}"#,
        20796,
        3,
    );
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(sorted(keys(&value)), vec!["occurrences", "ok"]);
    assert_eq!(value["occurrences"], serde_json::json!([20796, 20797, 20798]));
}

#[test]
fn error_shape_is_stable() {
    for text in [
        rtcore::api::day_info_json(2026, 13, 1),
        rtcore::api::day_info_json(1899, 1, 1),
        rtcore::api::month_info_json(2026, 0),
        rtcore::api::expand_occurrences_json("{}", 0, 3),
    ] {
        let value: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(sorted(keys(&value)), vec!["error", "ok"]);
        assert_eq!(value["ok"], false);
        assert!(!value["error"].as_str().unwrap().is_empty());
    }
}

#[test]
fn version_field_names() {
    let value: Value = serde_json::from_str(&rtcore::api::version_json()).unwrap();
    assert_eq!(value["engine"], "rtcore");
    assert!(value["version"].is_string());
    assert_eq!(value["calendarData"], "1900-2100");
}

#[test]
fn typed_structs_serialize_to_the_same_json() {
    // The typed API and the JSON face must never drift.
    let typed = rtcore::api::day_info(2024, 2, 10);
    let from_typed = serde_json::to_string(&typed).unwrap();
    let from_json = rtcore::api::day_info_json(2024, 2, 10);
    assert_eq!(from_typed, from_json);
}
