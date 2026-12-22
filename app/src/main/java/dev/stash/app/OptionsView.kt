package dev.download.app

import android.content.Context
import android.view.View
import android.widget.LinearLayout
import android.widget.TextView
import org.json.JSONObject

/** Compact controls for the download options saved in the engine. */
internal class OptionsView(
    ctx: Context,
    initial: JSONObject,
    menus: StashMenus,
    private val onChange: (JSONObject) -> Unit,
) : LinearLayout(ctx) {
    private val opts = JSONObject(initial.toString())
    private val heights = listOf(0, 2160, 1440, 1080, 720, 480, 360)
    private val strip = StashStrip(ctx, menus)
    private val compat = Ui.chip(ctx, "MP4 compatible") { opts.put("compat", !it.isSelected); changed() }
    private val playlist: TextView = Ui.chip(ctx, "Whole playlist") {
        opts.put("playlist", if (it.isSelected) JSONObject.NULL else true)
        changed()
    }

    init {
        orientation = VERTICAL
        addView(strip, LayoutParams(LayoutParams.MATCH_PARENT, Ui.dp(ctx, 60)))
        addView(LinearLayout(ctx).apply {
            val gap = Ui.dp(ctx, 6)
            addView(compat, LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT))
            addView(playlist, LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f).apply { marginStart = gap })
            listOf(compat, playlist).forEach { it.maxLines = 2 }
        }, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT).apply { topMargin = Ui.dp(ctx, 8) })
        showPlaylist(false)
        render()
    }

    fun options(): JSONObject = JSONObject(opts.toString())

    fun showPlaylist(show: Boolean) {
        val visibility = if (show) View.VISIBLE else View.GONE
        if (playlist.visibility == visibility) return
        playlist.visibility = visibility
        compat.layoutParams = (compat.layoutParams as LayoutParams).apply {
            width = if (show) 0 else LayoutParams.WRAP_CONTENT
            weight = if (show) 1f else 0f
        }
    }

    private fun changed() {
        render()
        onChange(options())
    }

    private fun render() {
        val audio = opts.optString("mode") == "audio"
        val height = opts.optInt("max_height")
        val subtitles = opts.optBoolean("subtitles", true)
        fun choice(label: String, selected: Boolean, action: () -> Unit) =
            StashChoice(label, null, selected) { action(); changed() }

        strip.setSettings(listOf(
            StashSetting("Format", if (audio) "Audio" else "Video", listOf(
                choice("Video", !audio) { opts.put("mode", "video") },
                choice("Audio only", audio) { opts.put("mode", "audio") },
            )),
            StashSetting("Quality", if (height == 0) "Best" else "≤ ${height}p", if (audio) emptyList() else heights.map { h ->
                choice(if (h == 0) "Best available" else "Up to ${h}p", h == height) {
                    opts.put("max_height", if (h == 0) JSONObject.NULL else h)
                }
            }),
            StashSetting("Subtitles", if (subtitles) "On" else "Off", if (audio) emptyList() else listOf(
                choice("On", subtitles) { opts.put("subtitles", true) },
                choice("Off", !subtitles) { opts.put("subtitles", false) },
            )),
        ))
        compat.isSelected = opts.optBoolean("compat")
        playlist.isSelected = opts.optBoolean("playlist")
        listOf(compat, playlist).forEach(Ui::refreshChip)
    }
}
