import re, io, os

# 1) base provider: per-widget-id views
p = 'app/src/main/java/com/macaron/calendar/widget/MacaronWidgetProvider.kt'
s = open(p, encoding='utf-8').read()
s = s.replace(
    '    protected abstract fun buildViews(context: Context): RemoteViews',
    '    protected abstract fun buildViews(context: Context, appWidgetId: Int): RemoteViews',
)
s = s.replace(
    '''        val views = buildViews(context)
        appWidgetIds.forEach { id -> appWidgetManager.updateAppWidget(id, views) }''',
    '''        appWidgetIds.forEach { id ->
            appWidgetManager.updateAppWidget(id, buildViews(context, id))
        }''',
)
s = s.replace(
    'WidgetRender.updateAll(context, javaClass) { buildViews(it) }',
    'WidgetRender.updateAll(context, javaClass) { id -> buildViews(context, id) }',
)
open(p, 'w', encoding='utf-8').write(s)

# 2) providers
p = 'app/src/main/java/com/macaron/calendar/widget/TodayWidget.kt'
s = open(p, encoding='utf-8').read()
s = s.replace('override fun buildViews(context: Context): RemoteViews = WidgetRender.todayViews(context)',
              'override fun buildViews(context: Context, appWidgetId: Int): RemoteViews =\n        WidgetRender.todayViews(context)')
open(p, 'w', encoding='utf-8').write(s)

# 3) MonthWidget: pick the compact grid on a small widget
p = 'app/src/main/java/com/macaron/calendar/widget/MonthWidget.kt'
s = open(p, encoding='utf-8').read()
s = s.replace('    override fun buildViews(context: Context): RemoteViews = WidgetRender.monthViews(context)',
'''    /**
     * One provider covers 2x2 to 4x4: the launcher reports how big the instance
     * is, so a small one gets the compact grid instead of a second widget entry.
     */
    override fun buildViews(context: Context, appWidgetId: Int): RemoteViews {
        val manager = android.appwidget.AppWidgetManager.getInstance(context)
        val options = runCatching { manager.getAppWidgetOptions(appWidgetId) }.getOrNull()
        val width = options?.getInt(android.appwidget.AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH) ?: 250
        return if (width in 1..169) {
            WidgetRender.miniViews(context)
        } else {
            WidgetRender.monthViews(context)
        }
    }''')
open(p, 'w', encoding='utf-8').write(s)

# 4) drop the separate 2x2 provider
os.remove('app/src/main/java/com/macaron/calendar/widget/MiniWidget.kt')
p = 'app/src/main/java/com/macaron/calendar/widget/WidgetRefresh.kt'
s = open(p, encoding='utf-8').read()
s = s.replace('        MiniWidget::class.java.name,\n', '')
open(p, 'w', encoding='utf-8').write(s)

# 5) manifest: remove the MiniWidget receiver block
p = 'app/src/main/AndroidManifest.xml'
s = open(p, encoding='utf-8').read()
s = re.sub(r'\n        <receiver\n            android:name="\.widget\.MiniWidget".*?</receiver>\n', '\n', s, flags=re.S)
open(p, 'w', encoding='utf-8').write(s)

# 6) month widget info: resizable down to 2x2
p = 'app/src/main/res/xml/widget_month_info.xml'
s = open(p, encoding='utf-8').read()
s = s.replace('android:minWidth="250dp"', 'android:minWidth="110dp"')
s = s.replace('android:minHeight="180dp"', 'android:minHeight="110dp"')
if 'minResizeWidth' not in s:
    s = s.replace('android:minWidth="110dp"', 'android:minWidth="110dp"\n    android:minResizeWidth="110dp"\n    android:minResizeHeight="110dp"')
open(p, 'w', encoding='utf-8').write(s)
print('providers reworked')
