import re
for name in ('widget_today.xml', 'widget_today_large.xml'):
    p = f'app/src/main/res/layout/{name}'
    s = open(p, encoding='utf-8').read()
    # week strip: no weight, natural height, sits under the date row
    s = s.replace('''            android:layout_height="0dp"
            android:layout_marginTop="6dp"
            android:layout_weight="1"
            android:gravity="center_vertical"''','''            android:layout_height="wrap_content"
            android:layout_marginTop="10dp"
            android:gravity="center_vertical"''')
    open(p, 'w', encoding='utf-8').write(s)
print('today layouts tightened')
