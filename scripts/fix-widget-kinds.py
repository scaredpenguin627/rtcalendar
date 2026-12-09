p = 'app/src/main/java/com/macaron/calendar/widget/WidgetState.kt'
s = open(p, encoding='utf-8').read()
s = s.replace('''internal val FOREIGN_FESTIVALS = setOf(''', '''/** The 24 solar terms; they can also arrive through `festivals`. */
internal val SOLAR_TERMS = setOf(
    "立春", "雨水", "惊蛰", "春分", "清明", "谷雨", "立夏", "小满", "芒种", "夏至",
    "小暑", "大暑", "立秋", "处暑", "白露", "秋分", "寒露", "霜降", "立冬", "小雪",
    "大雪", "冬至", "小寒", "大寒",
)

internal val FOREIGN_FESTIVALS = setOf(''')
s = s.replace('''            festivals.any { it in FOREIGN_FESTIVALS } -> SubjectKind.FOREIGN
            festivals.isNotEmpty() -> SubjectKind.CHINESE
            !solarTerm.isNullOrBlank() -> SubjectKind.TERM''', '''            festivals.any { it in SOLAR_TERMS } || (!solarTerm.isNullOrBlank() && festivals.isEmpty()) ->
                SubjectKind.TERM
            festivals.any { it in FOREIGN_FESTIVALS } -> SubjectKind.FOREIGN
            festivals.isNotEmpty() -> SubjectKind.CHINESE
            !solarTerm.isNullOrBlank() -> SubjectKind.TERM''')
open(p, 'w', encoding='utf-8').write(s)
print('widget kinds patched')
