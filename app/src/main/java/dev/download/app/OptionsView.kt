package dev.download.app

import android.content.Context
import android.widget.LinearLayout
import android.widget.PopupMenu
import android.widget.TextView
import org.json.JSONObject

/** Compact download options; every change is reported as an engine `Options` JSON object. */
class OptionsView(ctx: Context, initial: JSONObject, private val onChange: (JSONObject) -> Unit) : LinearLayout(ctx) {
    private val opts = JSONObject(initial.toString())
    private val heights = listOf(0, 2160, 1440, 1080, 720, 480, 360)

    private val video = Ui.chip(ctx, "Video") { setMode("video") }
    private val audio = Ui.chip(ctx, "Audio only") { setMode("audio") }
    private val quality = Ui.chip(ctx, "") { pickQuality(it) }
    private val subs = Ui.chip(ctx, "Subtitles") { opts.put("subtitles", !it.isSelected); changed() }
    private val compat = Ui.chip(ctx, "MP4 compatible") { opts.put("compat", !it.isSelected); changed() }
    val playlist: TextView = Ui.chip(ctx, "Whole playlist") {
        if (it.isSelected) opts.put("playlist", JSONObject.NULL) else opts.put("playlist", true)
        changed()
    }

    init {
        orientation = VERTICAL
        addView(Ui.row(ctx, video, audio, quality))
        addView(Ui.row(ctx, subs, compat, playlist), LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT).apply { topMargin = Ui.dp(ctx, 8) })
        playlist.visibility = GONE
        render()
    }

    fun options(): JSONObject = JSONObject(opts.toString())

    private fun setMode(m: String) {
        opts.put("mode", m)
        changed()
    }

    private fun pickQuality(anchor: TextView) {
        val menu = PopupMenu(context, anchor)
        heights.forEachIndexed { i, h -> menu.menu.add(0, i, i, if (h == 0) "Best available" else "Up to ${h}p") }
        menu.setOnMenuItemClickListener { item ->
            val h = heights[item.itemId]
            opts.put("max_height", if (h == 0) JSONObject.NULL else h)
            changed()
            true
        }
        menu.show()
    }

    private fun changed() {
        render()
        onChange(options())
    }

    private fun render() {
        val isAudio = opts.optString("mode") == "audio"
        video.isSelected = !isAudio
        audio.isSelected = isAudio
        val h = if (opts.isNull("max_height")) 0 else opts.optInt("max_height")
        quality.text = if (h == 0) "Best quality" else "≤ ${h}p"
        quality.isSelected = h != 0
        quality.isEnabled = !isAudio
        quality.alpha = if (isAudio) 0.4f else 1f
        subs.isSelected = opts.optBoolean("subtitles", true)
        subs.isEnabled = !isAudio
        subs.alpha = if (isAudio) 0.4f else 1f
        compat.isSelected = opts.optBoolean("compat")
        playlist.isSelected = !opts.isNull("playlist") && opts.optBoolean("playlist")
        listOf(video, audio, quality, subs, compat, playlist).forEach { Ui.refreshChip(it) }
    }
}
