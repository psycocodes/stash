package dev.download.app

import android.content.Context
import org.json.JSONObject

/**
 * Client settings shown in Settings and read by the queue: `{atOnce, wifiOnly, background, tabBar, onboarded}`.
 * Kept beside the base folder grant in the "settings" preferences.
 */
object AppSettings {
    const val DEFAULT_AT_ONCE = 3
    const val MAX_AT_ONCE = 8

    internal data class Values(
        val atOnce: Int = DEFAULT_AT_ONCE,
        val wifiOnly: Boolean = false,
        val background: Boolean = true,
        val tabBar: String = "island",
        val onboarded: Boolean = false,
    ) {
        fun json(): JSONObject = JSONObject()
            .put("atOnce", atOnce)
            .put("wifiOnly", wifiOnly)
            .put("background", background)
            .put("tabBar", tabBar)
            .put("onboarded", onboarded)

        /** Apply the keys present in `o`; unknown keys are ignored, bad values are refused. */
        fun merge(o: JSONObject): Values {
            var v = this
            if (o.has("atOnce")) {
                val n = o.opt("atOnce")
                val count = (n as? Number)?.toDouble() ?: (n as? String)?.toDoubleOrNull()
                    ?: throw CoreError("Downloads at once must be a number")
                if (count != Math.floor(count) || count < 1 || count > MAX_AT_ONCE) {
                    throw CoreError("Downloads at once must be between 1 and $MAX_AT_ONCE")
                }
                v = v.copy(atOnce = count.toInt())
            }
            if (o.has("wifiOnly")) v = v.copy(wifiOnly = bool(o, "wifiOnly"))
            if (o.has("background")) v = v.copy(background = bool(o, "background"))
            if (o.has("onboarded")) v = v.copy(onboarded = bool(o, "onboarded"))
            if (o.has("tabBar")) {
                val t = o.optString("tabBar")
                if (t != "island" && t != "flush") throw CoreError("Tab bar must be island or flush")
                v = v.copy(tabBar = t)
            }
            return v
        }

        private fun bool(o: JSONObject, key: String): Boolean = when (val x = o.opt(key)) {
            is Boolean -> x
            "true" -> true
            "false" -> false
            else -> throw CoreError("$key must be true or false")
        }
    }

    private fun prefs(ctx: Context) = ctx.getSharedPreferences("settings", Context.MODE_PRIVATE)

    internal fun read(ctx: Context): Values {
        val p = prefs(ctx)
        return Values(
            atOnce = p.getInt("atOnce", DEFAULT_AT_ONCE).coerceIn(1, MAX_AT_ONCE),
            wifiOnly = p.getBoolean("wifiOnly", false),
            background = p.getBoolean("background", true),
            tabBar = p.getString("tabBar", "island").takeIf { it == "flush" } ?: "island",
            // Installs from before onboarding existed already chose a folder: they count as set up.
            onboarded = p.getBoolean("onboarded", p.contains("tree")),
        )
    }

    internal fun write(ctx: Context, v: Values) {
        prefs(ctx).edit()
            .putInt("atOnce", v.atOnce)
            .putBoolean("wifiOnly", v.wifiOnly)
            .putBoolean("background", v.background)
            .putString("tabBar", v.tabBar)
            .putBoolean("onboarded", v.onboarded)
            .apply()
    }

    fun onboarded(ctx: Context): Boolean = read(ctx).onboarded
}
