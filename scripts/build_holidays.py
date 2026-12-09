#!/usr/bin/env python3
"""Build data/holidays.json from the YangH9/ChinaCalendar ICS exports.

Each VEVENT carries the official 国务院办公厅 notice URL in DESCRIPTION, which
we keep as provenance. SUMMARY looks like 「春节 假期」 第3天/共8天 or
「春节 补班」 第1天/共2天.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCES = [ROOT / "data" / "source" / "holiday.ics"] + sorted(
    (ROOT / "data" / "source" / "history").glob("holiday_*.ics")
)


def parse(path: Path):
    text = path.read_text(encoding="utf-8", errors="ignore").replace("\r\n", "\n")
    events = []
    for block in text.split("BEGIN:VEVENT")[1:]:
        block = block.split("END:VEVENT")[0]
        date = re.search(r"DTSTART(?:;VALUE=DATE)?[;:](\d{8})", block)
        summary = re.search(r"SUMMARY:(.+)", block)
        description = re.search(r"DESCRIPTION:(.+(?:\n[ \t].+)*)", block)
        if not date or not summary:
            continue
        raw_summary = summary.group(1).strip()
        name_match = re.search(r"「\s*(.+?)\s*(假期|补班)\s*」", raw_summary)
        if not name_match:
            continue
        name = name_match.group(1).strip()
        off = name_match.group(2) == "假期"
        url = ""
        if description:
            desc = description.group(1)
            link = re.search(r"https://www\.gov\.cn/\S+", desc)
            if link:
                url = link.group(0)
        events.append(
            {
                "date": f"{date.group(1)[0:4]}-{date.group(1)[4:6]}-{date.group(1)[6:8]}",
                "name": name,
                "off": off,
                "_url": url,
                "_source": path.name,
            }
        )
    return events


def main():
    all_events = []
    for path in SOURCES:
        if path.exists():
            all_events.extend(parse(path))

    # Later files win (main calendar is the freshest), and a date is one entry.
    by_date = {}
    for event in all_events:
        by_date[event["date"]] = event

    ordered = [by_date[key] for key in sorted(by_date)]
    years = sorted({e["date"][:4] for e in ordered})
    sources = []
    seen = set()
    for event in ordered:
        if event["_url"] and event["_url"] not in seen:
            seen.add(event["_url"])
            sources.append({"url": event["_url"], "year": event["date"][:4]})

    entries = [
        {"date": e["date"], "name": e["name"], "off": e["off"]} for e in ordered
    ]
    payload = {
        "schema": 2,
        "source": "国务院办公厅节假日安排通知（经 YangH9/ChinaCalendar 整理，MIT 许可）",
        "generatedFrom": [p.name for p in SOURCES if p.exists()],
        "coverage": f"{years[0]}-{years[-1]}" if years else "",
        "officialNotices": sources,
        "entries": entries,
    }
    out = ROOT / "data" / "holidays.json"
    out.write_text(json.dumps(payload, ensure_ascii=False, indent=2), encoding="utf-8")

    off = sum(1 for e in entries if e["off"])
    print(f"entries={len(entries)} (off={off}, work={len(entries)-off})")
    print(f"years={years[0]}..{years[-1]}  notices={len(sources)}")
    per_year = {}
    for e in entries:
        per_year.setdefault(e["date"][:4], 0)
        per_year[e["date"][:4]] += 1
    print("per-year:", dict(sorted(per_year.items())))
    print(f"wrote {out}")


if __name__ == "__main__":
    sys.exit(main())
