//! Holiday file parsing — deliberately forgiving, because these files are
//! hand-edited. Mirrors the formats the old app advertised.

use crate::data::{parse_iso_date, HolidayEntry};

pub fn parse(text: &str) -> Result<Vec<HolidayEntry>, String> {
    let cleaned = text.trim_start_matches('\u{feff}').trim();
    if cleaned.is_empty() {
        return Err("文件是空的".to_owned());
    }
    if cleaned.starts_with('{') || cleaned.starts_with('[') {
        if let Ok(entries) = parse_json(cleaned) {
            return Ok(entries);
        }
    }
    Ok(parse_lines(cleaned))
}

fn parse_json(text: &str) -> Result<Vec<HolidayEntry>, String> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let array = if let Some(items) = value.get("entries") {
        items.clone()
    } else if let Some(items) = value.get("holidays") {
        items.clone()
    } else {
        value.clone()
    };
    let Some(items) = array.as_array() else {
        return Err("JSON 不是数组".to_owned());
    };
    let mut result = Vec::new();
    for item in items {
        let Some(date_text) = item.get("date").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(date) = parse_iso_date(date_text) else {
            continue;
        };
        let name = item
            .get("name")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("节假日")
            .to_owned();
        let off = match item.get("off") {
            Some(serde_json::Value::Bool(b)) => *b,
            Some(serde_json::Value::Number(n)) => n.as_i64().unwrap_or(1) != 0,
            Some(serde_json::Value::String(s)) => !matches!(s.as_str(), "班" | "work" | "false" | "0"),
            _ => match item.get("type").and_then(|v| v.as_str()) {
                Some(t) => t != "work",
                None => true,
            },
        };
        result.push(HolidayEntry {
            date: date.iso(),
            name,
            off,
        });
    }
    Ok(result)
}

fn parse_lines(text: &str) -> Vec<HolidayEntry> {
    let mut entries = Vec::new();
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let tokens: Vec<&str> = line
            .split(|c: char| c == ',' || c == '，' || c.is_whitespace())
            .filter(|s| !s.is_empty())
            .collect();
        let Some(first) = tokens.first() else { continue };
        let Some(date) = parse_flexible_date(first) else {
            continue;
        };
        let name = tokens
            .get(1)
            .map(|s| s.to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "节假日".to_owned());
        let off = match tokens.get(2) {
            Some(flag) => !matches!(*flag, "班" | "work" | "false" | "0" | "调休"),
            None => true,
        };
        entries.push(HolidayEntry {
            date: date.iso(),
            name,
            off,
        });
    }
    entries
}

fn parse_flexible_date(text: &str) -> Option<crate::civil::Date> {
    if let Some(date) = parse_iso_date(text) {
        return Some(date);
    }
    for sep in ['/', '.'] {
        if text.contains(sep) {
            let normalized = text.replace(sep, "-");
            if let Some(date) = parse_iso_date(&normalized) {
                return Some(date);
            }
        }
    }
    // 20270101
    if text.len() == 8 && text.chars().all(|c| c.is_ascii_digit()) {
        let y = text[0..4].parse::<i32>().ok()?;
        let m = text[4..6].parse::<u32>().ok()?;
        let d = text[6..8].parse::<u32>().ok()?;
        if (1..=12).contains(&m) && (1..=31).contains(&d) {
            return Some(crate::civil::Date::new(y, m, d));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_line_format() {
        let text = "\u{feff}# comment\r\n2027-01-01 元旦 休\r\n2027-02-06 春节 班\r\n2027/02/07,春节,休\r\n";
        let entries = parse(text).unwrap();
        assert_eq!(entries.len(), 3);
        assert!(entries[0].off);
        assert!(!entries[1].off);
        assert_eq!(entries[2].date, "2027-02-07");
    }

    #[test]
    fn parses_json_array() {
        let text = r#"[{"date":"2027-01-01","name":"元旦","off":true},{"date":"2027-02-06","name":"春节","off":false}]"#;
        let entries = parse(text).unwrap();
        assert_eq!(entries.len(), 2);
        assert!(entries[0].off);
        assert!(!entries[1].off);
    }

    #[test]
    fn parses_json_object() {
        let text = r#"{"entries":[{"date":"2027-10-01","name":"国庆节","off":true}]}"#;
        let entries = parse(text).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name, "国庆节");
    }
}
