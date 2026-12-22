package dev.stash.app

import android.animation.ValueAnimator
import android.content.Context
import org.json.JSONObject

/**
 * Client settings shown in Settings (web/app/HOST.md, "Settings keys") and read by the queue, the
 * notifications and the native sheets. Kept beside the base folder grant in the "settings" preferences.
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
        val sounds: Boolean = true,
        val haptics: Boolean = true,
        val less: Boolean = false,
        val nprog: Boolean = true,
        val ndone: Boolean = true,
        val nfail: Boolean = true,
        /** JSON object of the keys only the page reads (`saves`, `coffeeNo`, newer ones), kept as sent. */
        val extra: String = "{}",
    ) {
        fun json(): JSONObject = JSONObject(extra)
            .put("atOnce", atOnce)
            .put("wifiOnly", wifiOnly)
            .put("background", background)
            .put("tabBar", tabBar)
            .put("onboarded", onboarded)
            .put("sounds", sounds)
            .put("haptics", haptics)
            .put("less", less)
            .put("nprog", nprog)
            .put("ndone", ndone)
            .put("nfail", nfail)
            .put("maxAtOnce", MAX_AT_ONCE) // read only: where the page's stepper stops

        /** Apply the keys present in `o`; unknown keys are kept, bad values are refused. */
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
            if (o.has("sounds")) v = v.copy(sounds = bool(o, "sounds"))
            if (o.has("haptics")) v = v.copy(haptics = bool(o, "haptics"))
            if (o.has("less")) v = v.copy(less = bool(o, "less"))
            if (o.has("nprog")) v = v.copy(nprog = bool(o, "nprog"))
            if (o.has("ndone")) v = v.copy(ndone = bool(o, "ndone"))
            if (o.has("nfail")) v = v.copy(nfail = bool(o, "nfail"))
            if (o.has("tabBar")) {
                val t = o.optString("tabBar")
                if (t != "island" && t != "flush") throw CoreError("Tab bar must be island or flush")
                v = v.copy(tabBar = t)
            }
            val kept = JSONObject(v.extra)
            for (k in o.keys()) if (k !in KNOWN) kept.put(k, o.get(k))
            return v.copy(extra = kept.toString())
        }

        private fun bool(o: JSONObject, key: String): Boolean = when (val x = o.opt(key)) {
            is Boolean -> x
            "true" -> true
            "false" -> false
            else -> throw CoreError("$key must be true or false")
        }
    }

    private val KNOWN = Values().json().keys().asSequence().toSet()

    /** Fades instead of slides: the system's reduced motion or the "Less motion" switch. */
    fun reducedMotion(ctx: Context): Boolean = !ValueAnimator.areAnimatorsEnabled() || read(ctx).less

    private fun prefs(ctx: Context) = ctx.getSharedPreferences("settings", Context.MODE_PRIVATE)

    internal fun read(ctx: Context): Values {
        val p = prefs(ctx)
        return Values(
            atOnce = p.getInt("atOnce", DEFAULT_AT_ONCE).coerceIn(1, MAX_AT_ONCE),
            wifiOnly = p.getBoolean("wifiOnly", false),
            // Stored under a new key, so an "off" from before it became the default is forgotten once.
            background = p.getBoolean("keepGoing", true),
            tabBar = p.getString("tabBar", "island").takeIf { it == "flush" } ?: "island",
            // Installs from before onboarding existed already chose a folder: they count as set up.
            onboarded = p.getBoolean("onboarded", p.contains("tree")),
            sounds = p.getBoolean("sounds", true),
            haptics = p.getBoolean("haptics", true),
            less = p.getBoolean("less", false),
            nprog = p.getBoolean("nprog", true),
            ndone = p.getBoolean("ndone", true),
            nfail = p.getBoolean("nfail", true),
            extra = p.getString("extra", null) ?: "{}",
        )
    }

    internal fun write(ctx: Context, v: Values) {
        prefs(ctx).edit()
            .putInt("atOnce", v.atOnce)
            .putBoolean("wifiOnly", v.wifiOnly)
            .putBoolean("keepGoing", v.background)
            .putString("tabBar", v.tabBar)
            .putBoolean("onboarded", v.onboarded)
            .putBoolean("sounds", v.sounds)
            .putBoolean("haptics", v.haptics)
            .putBoolean("less", v.less)
            .putBoolean("nprog", v.nprog)
            .putBoolean("ndone", v.ndone)
            .putBoolean("nfail", v.nfail)
            .putString("extra", v.extra)
            .apply()
    }

    fun onboarded(ctx: Context): Boolean = read(ctx).onboarded
}
