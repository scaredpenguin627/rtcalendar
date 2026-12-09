HEAD = '''<?xml version="1.0" encoding="utf-8"?>
<!-- 4x2 today widget: big day number, lunar/holiday line and the current week.
     The background is a separate view so only it can be translucent. -->
<FrameLayout xmlns:android="http://schemas.android.com/apk/res/android"
    android:id="@+id/widget_root"
    android:layout_width="match_parent"
    android:layout_height="match_parent">

    <ImageView
        android:id="@+id/widget_bg"
        android:layout_width="match_parent"
        android:layout_height="match_parent"
        android:background="@drawable/widget_bg_today" />

    <LinearLayout
        android:layout_width="match_parent"
        android:layout_height="match_parent"
        android:gravity="center_vertical"
        android:orientation="vertical"
        android:padding="14dp">

        <LinearLayout
            android:layout_width="match_parent"
            android:layout_height="wrap_content"
            android:gravity="center_vertical"
            android:orientation="horizontal">

            <TextView
                android:id="@+id/today_day"
                android:layout_width="wrap_content"
                android:layout_height="wrap_content"
                android:fontFamily="sans-serif-medium"
                android:gravity="center"
                android:includeFontPadding="false"
                android:maxLines="1"
                android:textColor="#FFE86A93"
                android:textSize="{day}sp" />

            <LinearLayout
                android:layout_width="0dp"
                android:layout_height="wrap_content"
                android:layout_marginStart="10dp"
                android:layout_weight="1"
                android:orientation="vertical">

                <TextView
                    android:id="@+id/today_month_week"
                    android:layout_width="wrap_content"
                    android:layout_height="wrap_content"
                    android:fontFamily="sans-serif-medium"
                    android:includeFontPadding="false"
                    android:maxLines="1"
                    android:textColor="#FF201D24"
                    android:textSize="{mw}sp" />

                <TextView
                    android:id="@+id/today_lunar"
                    android:layout_width="wrap_content"
                    android:layout_height="wrap_content"
                    android:layout_marginTop="2dp"
                    android:includeFontPadding="false"
                    android:maxLines="1"
                    android:textColor="#FF5B5059"
                    android:textSize="{lunar}sp" />
            </LinearLayout>
        </LinearLayout>

        <LinearLayout
            android:id="@+id/today_week"
            android:layout_width="match_parent"
            android:layout_height="0dp"
            android:layout_marginTop="6dp"
            android:layout_weight="1"
            android:gravity="center_vertical"
            android:orientation="horizontal">
'''

CELL = '''            <FrameLayout
                android:layout_width="0dp"
                android:layout_height="match_parent"
                android:layout_weight="1">

                <TextView
                    android:id="@+id/today_wd_{i}"
                    android:layout_width="24dp"
                    android:layout_height="24dp"
                    android:layout_gravity="center"
                    android:fontFamily="sans-serif-medium"
                    android:gravity="center"
                    android:includeFontPadding="false"
                    android:textColor="#FF201D24"
                    android:textSize="{wd}sp" />
            </FrameLayout>
'''

TAIL = '''        </LinearLayout>
    </LinearLayout>
</FrameLayout>
'''

def build(day, mw, lunar, wd):
    body = HEAD.format(day=day, mw=mw, lunar=lunar)
    for i in range(7):
        body += CELL.format(i=i, wd=wd)
    return body + TAIL

open(r'app/src/main/res/layout/widget_today.xml', 'w', encoding='utf-8').write(build(34, 13, 10, 11))
open(r'app/src/main/res/layout/widget_today_large.xml', 'w', encoding='utf-8').write(build(52, 16, 12, 12))
print('layouts written')
