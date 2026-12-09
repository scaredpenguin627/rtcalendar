import json
d = json.load(open('data/holidays.json', encoding='utf-8'))
entries = d['entries']
work = [e for e in entries if not e['off']]
print('entries', len(entries), 'off', len(entries)-len(work), 'work', len(work))
print('coverage', d['coverage'], 'notices', len(d['officialNotices']))
print('work per year:', {y: sum(1 for e in work if e['date'].startswith(y)) for y in sorted({e['date'][:4] for e in entries})})
print('2027-02 sample:', [ (e['date'], e['name'], e['off']) for e in entries if e['date'].startswith('2027-02')][:12])
