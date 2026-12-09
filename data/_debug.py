import re, pathlib, json
p = pathlib.Path('data/source/history/holiday_2024.ics')
raw = p.read_bytes()
print('first bytes:', raw[:200])
text = raw.decode('utf-8', errors='replace')
blocks = text.split('BEGIN:VEVENT')[1:]
out = []
for blk in blocks[:8]:
    s = re.search(r'SUMMARY:(.+)', blk)
    out.append(s.group(1).strip() if s else None)
with open('data/_debug_summary.txt','w',encoding='utf-8') as f:
    f.write('\n'.join(repr(x) for x in out))
# count flags
flags = {'off':0,'work':0,'other':0}
for blk in blocks:
    s = re.search(r'SUMMARY:(.+)', blk)
    if not s: continue
    v = s.group(1)
    if '\u5047\u671f' in v: flags['off'] += 1
    elif '\u8865\u73ed' in v: flags['work'] += 1
    else: flags['other'] += 1
print('flags:', flags)
