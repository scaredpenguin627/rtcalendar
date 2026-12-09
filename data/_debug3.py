import re
samples = ['\u300c\u6625\u8282 \u8865\u73ed\u300d \u7b2c1\u5929/\u51712\u5929',
           '\u300c\u5143\u65e6 \u5047\u671f\u300d \u7b2c1\u5929/\u51713\u5929']
pat = re.compile(r'\u300c\s*(.+?)\s*(\u5047\u671f|\u8865\u73ed)\s*\u300d')
for s in samples:
    m = pat.search(s)
    print(repr(s), '->', m.groups() if m else None)
# also check raw bytes around a 补班 summary
import pathlib
t = pathlib.Path('data/source/history/holiday_2024.ics').read_text(encoding='utf-8')
i = t.find('\u8865\u73ed')
print('context repr:', repr(t[i-30:i+20]))
