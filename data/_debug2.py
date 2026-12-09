import sys, importlib.util, json
spec = importlib.util.spec_from_file_location('bh', 'scripts/build_holidays.py')
bh = importlib.util.module_from_spec(spec); spec.loader.exec_module(bh)
from pathlib import Path
ev = bh.parse(Path('data/source/history/holiday_2024.ics'))
off = sum(1 for e in ev if e['off']); work = sum(1 for e in ev if not e['off'])
print('2024 parsed:', len(ev), 'off', off, 'work', work)
print('sample work:', json.dumps([e for e in ev if not e['off']][:3], ensure_ascii=True))
