p = 'app/src/main/java/com/macaron/calendar/widget/WidgetRender.kt'
s = open(p, encoding='utf-8').read()
s = s.replace(
'''    fun updateAll(context: Context, provider: Class<*>, build: (Context) -> RemoteViews) {
        val manager = AppWidgetManager.getInstance(context)
        val ids = runCatching { manager.getAppWidgetIds(ComponentName(context, provider)) }
            .getOrDefault(IntArray(0))
        if (ids.isNotEmpty()) {
            val views = build(context)
            ids.forEach { id -> manager.updateAppWidget(id, views) }
        }''',
'''    fun updateAll(context: Context, provider: Class<*>, build: (Int) -> RemoteViews) {
        val manager = AppWidgetManager.getInstance(context)
        val ids = runCatching { manager.getAppWidgetIds(ComponentName(context, provider)) }
            .getOrDefault(IntArray(0))
        ids.forEach { id ->
            runCatching { manager.updateAppWidget(id, build(id)) }
        }''',
)
open(p, 'w', encoding='utf-8').write(s)
print('updateAll patched')
