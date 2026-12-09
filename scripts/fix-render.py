p = r'app/src/main/java/com/macaron/calendar/widget/WidgetRender.kt'
src = open(p, encoding='utf-8').read()
block = """
        val weeks = ((startColumn + daysInMonth) + 6) / 7
        WidgetIds.monthRows.forEachIndexed { row, id ->
            views.setViewVisibility(id, if (row < weeks) View.VISIBLE else View.GONE)
        }
"""
# keep only the first occurrence
first = src.find(block)
rest = src[first + len(block):]
rest = rest.replace(block, "")
src = src[:first + len(block)] + rest
helper = """    private fun subjectColor(info: WidgetDayInfo?): Int = when (info?.subjectKind) {
        SubjectKind.TERM -> WidgetPalette.TERM_TEXT
        SubjectKind.CHINESE -> WidgetPalette.CN_FESTIVAL
        SubjectKind.FOREIGN -> WidgetPalette.FOREIGN_FESTIVAL
        else -> WidgetPalette.TEXT_SECONDARY
    }

"""
anchor = "    final" if False else None
idx = src.find("    // ---")
# insert helper before the mini section comment (first '// ---' after monthViews ends)
mini = src.find("mini month widget")
if mini > 0 and "private fun subjectColor" not in src:
    line_start = src.rfind("\n", 0, mini)
    # step back to the comment line block start
    block_start = src.rfind("    // ---", 0, line_start)
    src = src[:block_start] + helper + src[block_start:]
open(p, "w", encoding="utf-8").write(src)
print("cleaned; helper present:", "private fun subjectColor" in src)
