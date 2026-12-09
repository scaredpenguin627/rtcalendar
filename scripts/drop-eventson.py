p = 'app/src/main/java/com/macaron/calendar/widget/WidgetState.kt'
s = open(p, encoding='utf-8').read()
s = s.replace('''    /** Titles of the (non-repeating) events starting that day, for the 4x2 widget. */
    fun eventsOn(epochDay: Long): List<WidgetEvent> =
        readEvents()
            .filter { it.startEpochDay == epochDay }
            .sortedWith(compareBy({ if (it.allDay) 0 else 1 }, { it.startMinute }))

''', '')
open(p, 'w', encoding='utf-8').write(s)
print('eventsOn removed')
