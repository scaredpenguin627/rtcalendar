import pathlib
t = pathlib.Path('data/source/history/holiday_2024.ics').read_text(encoding='utf-8')
blocks = t.split('BEGIN:VEVENT')[1:]
for blk in blocks:
    if '\u8865\u73ed' in blk:
        print(repr(blk[:400]))
        break
