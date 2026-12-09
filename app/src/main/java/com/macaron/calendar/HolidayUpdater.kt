package com.macaron.calendar

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Fetches the holiday calendar from ChinaCalendar (YangH9) about once a month
 * and writes it next to the other state files, in the same JSON shape the Rust
 * side already understands.
 *
 * The app used to ship holidays compiled in; this keeps a phone up to date
 * without reinstalling it, at the cost of one HTTPS request a month to a single
 * public URL (the only network access the app makes).
 */
object HolidayUpdater {

    private const val URL_HOLIDAY = "https://yangh9.github.io/ChinaCalendar/cal_holiday.ics"
    private const val STATE_DIR = "state"
    private const val REMOTE_FILE = "remote-holidays.json"
    private const val META_FILE = "remote-meta.json"
    private const val MONTH_SECONDS = 30L * 24 * 60 * 60

    private val running = AtomicBoolean(false)

    @JvmStatic
    fun maybeUpdate(context: Context, force: Boolean) {
        if (!running.compareAndSet(false, true)) return
        Thread {
            try {
                run(context, force)
            } catch (t: Throwable) {
                // Offline, DNS failure, bad payload: keep the current data.
            } finally {
                running.set(false)
            }
        }.apply { isDaemon = true }.start()
    }

    private fun run(context: Context, force: Boolean) {
        val stateDir = File(context.filesDir, STATE_DIR).apply { mkdirs() }
        val intervalMonths = updateIntervalMonths(stateDir)
        if (!force && intervalMonths <= 0) return
        val last = readLastUpdate(stateDir)
        val now = System.currentTimeMillis() / 1000
        if (!force && now - last < intervalMonths * MONTH_SECONDS) return

        val body = httpGet(URL_HOLIDAY) ?: return
        val entries = parse(body)
        if (entries.isEmpty()) return

        val payload = JSONObject().apply {
            put("schema", 2)
            put("source", "ChinaCalendar 自动更新 " + localDate(now))
            put("entries", JSONArray().also { array -> entries.forEach { array.put(it) } })
        }
        File(stateDir, REMOTE_FILE).writeText(payload.toString(), Charsets.UTF_8)
        File(stateDir, META_FILE).writeText(
            JSONObject().apply {
                put("lastUpdate", now)
                put("count", entries.size)
                put("url", URL_HOLIDAY)
            }.toString(),
            Charsets.UTF_8,
        )
    }

    /** 0 = never, otherwise 1/3/6/12 months (older builds only had a boolean). */
    private fun updateIntervalMonths(stateDir: File): Int {
        val settings = runCatching {
            JSONObject(File(stateDir, "settings.json").readText(Charsets.UTF_8))
        }.getOrNull() ?: return 1
        if (settings.has("holidayUpdateMonths")) {
            return settings.optInt("holidayUpdateMonths", 1).coerceIn(0, 12)
        }
        return if (settings.optBoolean("autoUpdateHolidays", true)) 1 else 0
    }

    private fun readLastUpdate(stateDir: File): Long {
        val meta = runCatching {
            JSONObject(File(stateDir, META_FILE).readText(Charsets.UTF_8))
        }.getOrNull() ?: return 0L
        return meta.optLong("lastUpdate", 0L)
    }

    private fun httpGet(url: String): String? {
        val connection = (URL(url).openConnection() as HttpURLConnection).apply {
            connectTimeout = 8000
            readTimeout = 15000
            requestMethod = "GET"
            setRequestProperty("User-Agent", "MacaronCalendar/2.0")
        }
        return try {
            if (connection.responseCode != HttpURLConnection.HTTP_OK) return null
            connection.inputStream.bufferedReader(Charsets.UTF_8).use { it.readText() }
        } finally {
            connection.disconnect()
        }
    }

    private fun localDate(seconds: Long): String =
        SimpleDateFormat("yyyy-MM-dd", Locale.CHINA).format(Date(seconds * 1000))

    /** VEVENTs carry 「春节 假期」/「春节 补班」 plus the official notice link. */
    private fun parse(ics: String): List<JSONObject> {
        val entries = mutableListOf<JSONObject>()
        val blocks = ics.replace("\r\n", "\n").split("BEGIN:VEVENT").drop(1)
        for (block in blocks) {
            val body = block.substringBefore("END:VEVENT")
            val date = Regex("DTSTART(?:;VALUE=DATE)?[;:](\\d{8})").find(body)?.groupValues?.get(1)
                ?: continue
            val summary = Regex("SUMMARY:(.+)").find(body)?.groupValues?.get(1)?.trim() ?: continue
            val match = Regex("「\\s*(.+?)\\s*(假期|补班)\\s*」").find(summary) ?: continue
            val name = match.groupValues[1]
            val off = match.groupValues[2] == "假期"
            val iso = "${date.substring(0, 4)}-${date.substring(4, 6)}-${date.substring(6, 8)}"
            entries.add(
                JSONObject().apply {
                    put("date", iso)
                    put("name", name)
                    put("off", off)
                },
            )
        }
        // One entry per day, last wins.
        return entries.distinctBy { it.optString("date") }
    }
}
