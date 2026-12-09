package com.macaron.calendar.widget

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.time.LocalDate
import java.time.YearMonth

/**
 * Read-only view of the JSON state the Rust core writes into
 * `filesDir/state/`:
 *
 * * `settings.json`   — display switches (`weekStartMonday`, `showLunar`,
 *                       `showHoliday`, `showDots`, `widgetStyle`, `widgetAlpha`)
 * * `events.json`     — the event table (only used for the degraded fallback)
 * * `calendar.json`   — `{"months":[{"year","month","days":[…]}]}` covering the
 *                       current month ±2; each day carries its own `epochDay`,
 *                       `weekday`, lunar names, solar term, festivals and an
 *                       optional `holiday{name,off}`
 * * `occurrences.json`— `{"days":{"epochDay":count}}`, same ±2 coverage
 *
 * `epochDay` is the authoritative key: today and the event dots are matched by
 * epoch day, never by re-deriving a date from the month grid.
 *
 * The two files the widgets *write* (`widget.json`, `alarms.json`) are private
 * to this package; the Rust payload is never touched.
 */
internal class WidgetState(context: Context) {

    private val dir: File = stateDir(context)

    val settings: WidgetSettings = readSettings()
    val events: List<WidgetEvent> = readEvents()

    private val months: List<WidgetMonth> = readCalendar()
    private val daysByEpochDay: Map<Long, WidgetDayInfo> =
        months.flatMap { it.days }.associateBy { it.epochDay }
    private val occurrences: Map<Long, Int>? = readOccurrences()
    private val fallbackDays: Map<Long, Int> = buildMap {
        events.filterNot { it.repeating }.forEach { event ->
            put(event.startEpochDay, (get(event.startEpochDay) ?: 0) + 1)
        }
    }

    /** Calendar document for [yearMonth], or null when Rust did not cover it. */
    fun month(yearMonth: YearMonth): WidgetMonth? =
        months.firstOrNull { it.year == yearMonth.year && it.month == yearMonth.monthValue }

    /** Day details by epoch day, across every month Rust sent. */
    fun day(epochDay: Long): WidgetDayInfo? = daysByEpochDay[epochDay]

    /**
     * Event instances on [epochDay]. When `occurrences.json` exists it is the
     * only source of truth; without it only non-repeating events can be seen.
     */
    fun occurrenceCount(epochDay: Long): Int =
        occurrences?.get(epochDay) ?: fallbackDays[epochDay] ?: 0

    fun hasEvents(epochDay: Long): Boolean = occurrenceCount(epochDay) > 0

    // ------------------------------------------------------------------ readers

    private fun readSettings(): WidgetSettings {
        val root = readObject(SETTINGS_FILE) ?: return WidgetSettings()
        return WidgetSettings(
            weekStartMonday = root.boolOr(true, "weekStartMonday", "week_start_monday"),
            showLunar = root.boolOr(true, "showLunar", "show_lunar"),
            showHoliday = root.boolOr(true, "showHoliday", "show_holiday"),
            showDots = root.boolOr(true, "showDots", "show_dots"),
            widgetStyle = root.stringOr(
                WidgetSettings.STYLE_MACARON,
                "widgetStyle",
                "widget_style",
            ),
            widgetAlpha = root.intOr(100, "widgetAlpha", "widget_alpha").coerceIn(0, 100),
        )
    }

    private fun readEvents(): List<WidgetEvent> {
        val root = readAny(EVENTS_FILE) ?: return emptyList()
        val array = when (root) {
            is JSONArray -> root
            is JSONObject -> root.optJSONArray("events")
                ?: root.optJSONArray("items")
                ?: return emptyList()

            else -> return emptyList()
        }
        val result = ArrayList<WidgetEvent>(array.length())
        for (index in 0 until array.length()) {
            val item = array.optJSONObject(index) ?: continue
            val epochDay = item.epochDayOr("startEpochDay", "start_epoch_day", "date")
                ?: continue
            val repeat = item.optJSONObject("repeat")
            val repeatType = repeat?.stringOr("NONE", "type")
                ?: item.stringOr("NONE", "repeatType", "repeat_type")
            result += WidgetEvent(
                id = item.longOr(0L, "id"),
                startEpochDay = epochDay,
                repeating = repeatType.isNotBlank() && !repeatType.equals("NONE", true),
            )
        }
        return result
    }

    private fun readCalendar(): List<WidgetMonth> {
        val root = readObject(CALENDAR_FILE) ?: return emptyList()
        val monthsArray = root.optJSONArray("months")
        if (monthsArray == null) {
            // Also accept a single-month document without the wrapper.
            return listOfNotNull(parseMonth(root))
        }
        val result = ArrayList<WidgetMonth>(monthsArray.length())
        for (index in 0 until monthsArray.length()) {
            monthsArray.optJSONObject(index)?.let { document ->
                parseMonth(document)?.let { result += it }
            }
        }
        return result
    }

    private fun parseMonth(document: JSONObject): WidgetMonth? {
        val year = document.intOr(0, "year")
        val month = document.intOr(0, "month")
        if (year <= 0 || month !in 1..12) return null
        val daysArray = document.optJSONArray("days") ?: return null
        val days = ArrayList<WidgetDayInfo>(daysArray.length())
        for (index in 0 until daysArray.length()) {
            val item = daysArray.optJSONObject(index) ?: continue
            val day = item.intOr(0, "day")
            if (day <= 0) continue
            val calendarDate = runCatching { LocalDate.of(year, month, day) }.getOrNull()
            val epochDay = item.epochDayOr("epochDay", "epoch_day")
                ?: calendarDate?.toEpochDay()
                ?: continue
            val holiday = item.optJSONObject("holiday")?.let { entry ->
                val name = entry.stringOr("", "name")
                if (name.isBlank()) null else WidgetHoliday(name, entry.boolOr(true, "off"))
            }
            days += WidgetDayInfo(
                day = day,
                epochDay = epochDay,
                weekday = item.intOr(calendarDate?.dayOfWeek?.value ?: 1, "weekday"),
                lunarDayName = item.stringOr(
                    "",
                    "lunarDayName",
                    "lunar_day_name",
                    "lunarDay",
                    "lunar_day",
                ),
                lunarMonthName = item.stringOr(
                    "",
                    "lunarMonthName",
                    "lunar_month_name",
                    "lunarMonth",
                    "lunar_month",
                ),
                solarTerm = item.stringOrNull("solarTerm", "solar_term"),
                festivals = item.stringList("festivals", "festival"),
                holiday = holiday,
            )
        }
        return WidgetMonth(year, month, days)
    }

    /** Null when the file is missing or unreadable, empty when it lists nothing. */
    private fun readOccurrences(): Map<Long, Int>? {
        val root = readAny(OCCURRENCES_FILE) ?: return null
        val result = mutableMapOf<Long, Int>()
        when (root) {
            is JSONArray -> appendOccurrences(result, root)
            is JSONObject -> {
                val days = root.optJSONObject("days") ?: root.optJSONObject("counts")
                if (days != null) {
                    for (key in days.keys()) {
                        val epochDay = key.toLongOrNull() ?: continue
                        val raw: Any? = days.opt(key)
                        val count = (raw as? Number)?.toInt()
                            ?: (raw as? JSONObject)?.intOr(1, "count", "n")
                            ?: 1
                        result[epochDay] = count.coerceAtLeast(1)
                    }
                } else {
                    val array = root.optJSONArray("days") ?: root.optJSONArray("occurrences")
                        ?: return null
                    appendOccurrences(result, array)
                }
            }

            else -> return null
        }
        return result
    }

    private fun appendOccurrences(target: MutableMap<Long, Int>, array: JSONArray) {
        for (index in 0 until array.length()) {
            val epochDay = array.optLong(index, Long.MIN_VALUE)
            if (epochDay == Long.MIN_VALUE) continue
            target[epochDay] = 1
        }
    }

    // ------------------------------------------------------------ raw file I/O

    private fun readText(name: String): String? {
        val file = File(dir, name)
        if (!file.isFile) return null
        return runCatching { file.readText(Charsets.UTF_8) }
            .getOrNull()
            ?.takeIf { it.isNotBlank() }
    }

    private fun readAny(name: String): Any? {
        val text = readText(name) ?: return null
        runCatching { JSONObject(text) }.getOrNull()?.let { return it }
        return runCatching { JSONArray(text) }.getOrNull()
    }

    private fun readObject(name: String): JSONObject? = readAny(name) as? JSONObject

    private companion object {
        const val SETTINGS_FILE = "settings.json"
        const val EVENTS_FILE = "events.json"
        const val CALENDAR_FILE = "calendar.json"
        const val OCCURRENCES_FILE = "occurrences.json"
    }
}

/** `filesDir/state` — the directory the Rust core writes into. */
internal fun stateDir(context: Context): File = File(context.filesDir, "state")

internal data class WidgetSettings(
    val weekStartMonday: Boolean = true,
    val showLunar: Boolean = true,
    val showHoliday: Boolean = true,
    val showDots: Boolean = true,
    val widgetStyle: String = STYLE_MACARON,
    val widgetAlpha: Int = 100,
) {
    val large: Boolean get() = widgetStyle.equals(STYLE_LARGE, ignoreCase = true)

    companion object {
        const val STYLE_MACARON = "MACARON"
        const val STYLE_LARGE = "LARGE"
    }
}

internal data class WidgetHoliday(val name: String, val off: Boolean)

internal enum class SubjectKind { NONE, TERM, CHINESE, FOREIGN }

/** Festivals from abroad; keep in sync with `calendar::FOREIGN_FESTIVALS`. */
/** The 24 solar terms; they can also arrive through `festivals`. */
internal val SOLAR_TERMS = setOf(
    "立春", "雨水", "惊蛰", "春分", "清明", "谷雨", "立夏", "小满", "芒种", "夏至",
    "小暑", "大暑", "立秋", "处暑", "白露", "秋分", "寒露", "霜降", "立冬", "小雪",
    "大雪", "冬至", "小寒", "大寒",
)

internal val FOREIGN_FESTIVALS = setOf(
    "情人节", "愚人节", "母亲节", "父亲节", "万圣节", "感恩节", "平安夜", "圣诞节", "复活节",
)

internal data class WidgetDayInfo(
    val day: Int,
    val epochDay: Long,
    val weekday: Int,
    val lunarDayName: String,
    val lunarMonthName: String,
    val solarTerm: String?,
    val festivals: List<String>,
    val holiday: WidgetHoliday?,
) {
    /** A festival or solar term makes the second line accent-coloured. */
    val special: Boolean get() = festivals.isNotEmpty() || !solarTerm.isNullOrBlank()

    /** Which colour the secondary line earns. */
    val subjectKind: SubjectKind
        get() = when {
            festivals.any { it in SOLAR_TERMS } || (!solarTerm.isNullOrBlank() && festivals.isEmpty()) ->
                SubjectKind.TERM
            festivals.any { it in FOREIGN_FESTIVALS } -> SubjectKind.FOREIGN
            festivals.isNotEmpty() -> SubjectKind.CHINESE
            !solarTerm.isNullOrBlank() -> SubjectKind.TERM
            else -> SubjectKind.NONE
        }

    /** Festival first, then solar term, else the lunar day number. */
    val subject: String
        get() = festivals.firstOrNull()?.take(4)
            ?: solarTerm?.take(4)
            ?: lunarDayName.take(3)

    /** "冬月初一" — used by the today widget. */
    val lunarFull: String get() = (lunarMonthName + lunarDayName).ifBlank { lunarDayName }
}

internal data class WidgetMonth(
    val year: Int,
    val month: Int,
    val days: List<WidgetDayInfo>,
) {
    val byDay: Map<Int, WidgetDayInfo> = days.associateBy { it.day }

    /** ISO weekday (1 = Monday … 7 = Sunday) of the 1st, as Rust reported it. */
    val firstWeekday: Int = byDay[1]?.weekday ?: 1
}

internal data class WidgetEvent(
    val id: Long,
    val startEpochDay: Long,
    val repeating: Boolean,
)

/**
 * The paging offset of the 4x4 month widget. It is widget state, not app
 * state, so it lives next to (but not inside) the Rust payload.
 */
internal object WidgetOffsetStore {

    const val MIN_OFFSET = -120
    const val MAX_OFFSET = 120

    private const val FILE = "widget.json"
    private const val KEY = "monthOffset"

    fun read(context: Context): Int {
        val file = File(stateDir(context), FILE)
        if (!file.isFile) return 0
        val text = runCatching { file.readText(Charsets.UTF_8) }
            .getOrNull()
            ?.trim()
            .orEmpty()
        if (text.isEmpty()) return 0
        val fromJson = runCatching { JSONObject(text) }.getOrNull()
            ?.intOr(0, KEY, "month_offset", "offset")
        val offset = fromJson ?: text.toIntOrNull() ?: 0
        return offset.coerceIn(MIN_OFFSET, MAX_OFFSET)
    }

    fun write(context: Context, offset: Int) {
        val clamped = offset.coerceIn(MIN_OFFSET, MAX_OFFSET)
        runCatching {
            val file = File(stateDir(context), FILE)
            file.parentFile?.mkdirs()
            val root = JSONObject()
                .put(KEY, clamped)
                .put("updatedAt", System.currentTimeMillis())
            file.writeText(root.toString(), Charsets.UTF_8)
        }
    }
}

// --------------------------------------------------------------- JSON helpers

private fun JSONObject.firstValue(vararg keys: String): Any? {
    for (key in keys) {
        if (!has(key) || isNull(key)) continue
        return get(key)
    }
    return null
}

private fun JSONObject.boolOr(default: Boolean, vararg keys: String): Boolean {
    val value = firstValue(*keys) ?: return default
    return when (value) {
        is Boolean -> value
        is Number -> value.toInt() != 0
        is String -> value.equals("true", true) || value == "1" || value.equals("yes", true)
        else -> default
    }
}

private fun JSONObject.intOr(default: Int, vararg keys: String): Int {
    val value = firstValue(*keys) ?: return default
    return when (value) {
        is Number -> value.toInt()
        is String -> value.trim().toIntOrNull() ?: default
        else -> default
    }
}

private fun JSONObject.longOr(default: Long, vararg keys: String): Long {
    val value = firstValue(*keys) ?: return default
    return when (value) {
        is Number -> value.toLong()
        is String -> value.trim().toLongOrNull() ?: default
        else -> default
    }
}

private fun JSONObject.stringOr(default: String, vararg keys: String): String {
    val value = firstValue(*keys) ?: return default
    return when (value) {
        is String -> value
        is Number -> value.toString()
        is Boolean -> value.toString()
        else -> default
    }
}

private fun JSONObject.stringOrNull(vararg keys: String): String? =
    stringOr("", *keys).takeIf { it.isNotBlank() }

private fun JSONObject.stringList(vararg keys: String): List<String> {
    val value = firstValue(*keys) ?: return emptyList()
    return when (value) {
        is JSONArray -> buildList {
            for (index in 0 until value.length()) {
                val text = value.optString(index)
                if (text.isNotBlank()) add(text)
            }
        }

        is String -> if (value.isBlank()) emptyList() else listOf(value)
        else -> emptyList()
    }
}

/** Epoch day from a number or from an ISO `yyyy-MM-dd` string. */
private fun JSONObject.epochDayOr(vararg keys: String): Long? {
    val value = firstValue(*keys) ?: return null
    return when (value) {
        is Number -> value.toLong()
        is String -> {
            val trimmed = value.trim()
            trimmed.toLongOrNull()
                ?: runCatching { LocalDate.parse(trimmed.take(10)).toEpochDay() }.getOrNull()
        }

        else -> null
    }
}
