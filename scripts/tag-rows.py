import re
p = r'app/src/main/res/layout/widget_month.xml'
src = open(p, encoding='utf-8').read()
lines = src.split('\n')
added = 0
for row in range(6):
    needle = f'@+id/cell_{row*7:02d}"'
    idx = next((i for i, l in enumerate(lines) if needle in l), None)
    if idx is None:
        print('missing row', row, needle)
        continue
    j = idx
    while j >= 0 and '<LinearLayout' not in lines[j]:
        j -= 1
    if j < 0 or 'week_row_' in lines[j]:
        continue
    lines[j] = lines[j].replace('<LinearLayout', f'<LinearLayout\n        android:id="@+id/week_row_{row}"', 1)
    added += 1
open(p, 'w', encoding='utf-8').write('\n'.join(lines))
print('rows tagged:', added)
