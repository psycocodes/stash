package dev.download.app

import android.net.Uri
import org.json.JSONArray
import org.json.JSONObject
import java.util.Locale

enum class ShareKind { VIDEO, PLAYLIST, LINKS, FILE, LIVE }

enum class ShareMediaKind {
    VIDEO, PHOTO, AUDIO;

    companion object {
        fun fromProbe(value: String?): ShareMediaKind = when (value?.lowercase(Locale.ROOT)) {
            "photo" -> PHOTO
            "audio" -> AUDIO
            else -> VIDEO
        }
    }
}

data class ShareSettings(
    val mode: String = "video",
    val maxHeight: Int? = null,
    val compat: Boolean = false,
    val subtitles: Boolean = true,
    val fileName: String? = null,
    val remember: Boolean = false,
    val embedThumbnail: Boolean = false,
) {
    internal fun engineOptions(playlist: Boolean? = null): JSONObject = JSONObject()
        .put("mode", mode).put("max_height", maxHeight ?: JSONObject.NULL).put("compat", compat)
        .put("subtitles", subtitles).put("playlist", playlist ?: JSONObject.NULL)

    internal fun validate() {
        if (mode != "video" && mode != "audio") throw CoreError("Choose a download format")
        if (maxHeight != null && maxHeight !in 144..4320) throw CoreError("Choose a valid video quality")
    }

    internal companion object {
        fun read(o: JSONObject, remember: Boolean = false) = ShareSettings(
            mode = o.optString("mode", "video"), maxHeight = o.intOrNull("max_height"),
            compat = o.optBoolean("compat"), subtitles = o.optBoolean("subtitles", true), remember = remember,
            embedThumbnail = o.optBoolean("embed_thumbnail"),
        )
    }
}

data class ShareChoice(
    val mode: String, val maxHeight: Int?, val compat: Boolean, val bytes: Long?, val ext: String, val height: Int? = null,
) {
    internal fun matches(settings: ShareSettings): Boolean = mode == settings.mode && compat == settings.compat &&
        (mode == "audio" || maxHeight == settings.maxHeight)

    internal fun applyTo(settings: ShareSettings) = settings.copy(mode = mode, maxHeight = maxHeight, compat = compat)

    internal companion object {
        fun read(o: JSONObject) = ShareChoice(o.getString("mode"), o.intOrNull("maxHeight"),
            o.getBoolean("compat"), o.longOrNull("bytes"), o.getString("ext"), o.intOrNull("height"))
    }
}

data class ShareItem(
    val title: String,
    val thumbnail: String?,
    val duration: Long?,
    val bytes: Long?,
    val available: Boolean,
    val error: String?,
    val kind: ShareMediaKind = ShareMediaKind.VIDEO,
)

/** A projected extractor result. The JSON is also the persisted notification snapshot. */
class ShareSnapshot internal constructor(internal val data: JSONObject) {
    val kind = ShareKind.valueOf(data.getString("kind"))
    val title = data.getString("title")
    val site = data.getString("siteLabel")
    val host = data.optString("host")
    val uploader = data.str("uploader")
    internal val rows = data.getJSONArray("rows").objects().map(::ShareRow)
    val thumbnail = pickThumbnail(data.str("thumbnail"), rows.map { it.data.str("thumbnail") })
    val duration = data.longOrNull("duration")
    val hasSubtitles = data.optBoolean("hasSubtitles")
    val isReel = data.optBoolean("reel")
    val liveFormat = if (kind == ShareKind.LIVE) rows.first().choices.firstOrNull()?.ext else null
    val remembered = rows.firstOrNull { it.available }?.settings?.remember == true
    val selected = rows.indices.filterTo(linkedSetOf()) { rows[it].available }

    private val configurable = rows.filter { it.available && !it.fixed }
    /** Choices a user can apply to every known selected input. Unknown playlist entries keep a cap. */
    private val firstSettings = (configurable.firstOrNull() ?: rows.firstOrNull { it.available })?.settings ?: ShareSettings()
    val choices: List<ShareChoice> = when (kind) {
        ShareKind.FILE, ShareKind.LIVE -> rows.first().choices
        else -> compatibleChoices(configurable).map { choice ->
            choice.copy(bytes = bytes(choice.applyTo(firstSettings)), ext = if (kind == ShareKind.VIDEO) choice.ext else "",
                height = choice.height.takeIf { kind == ShareKind.VIDEO })
        }
    }
    val settings: ShareSettings = initialSettings(firstSettings)
    val items = rows.map { row ->
        ShareItem(row.title, row.data.str("thumbnail"), row.data.longOrNull("duration"),
            row.bytes(settings), row.available, row.data.str("error"), row.mediaKind)
    }

    internal fun playlistLabels(selected: Set<Int> = this.selected): PlaylistLabels =
        playlistLabels(rows.map { it.mediaKind }, selected.sorted().mapNotNull { rows.getOrNull(it)?.mediaKind })

    fun bytes(settings: ShareSettings, selected: Set<Int> = this.selected): Long? =
        totalSize(selected.map { rows.getOrNull(it)?.bytes(settings) })

    fun canEmbedThumbnail(settings: ShareSettings): Boolean = kind == ShareKind.VIDEO &&
        thumbnail?.let(Uri::parse)?.let { it.scheme == "https" && it.host != null && it.userInfo == null } == true &&
        choices.firstOrNull { it.matches(settings) }?.ext in setOf("mp4", "m4a")

    private fun initialSettings(base: ShareSettings): ShareSettings {
        val options = if (choices.isEmpty() || choices.any { it.matches(base) }) base
            else (choices.firstOrNull { it.mode == base.mode && it.compat == base.compat } ?: choices.first()).applyTo(base)
        return options.copy(embedThumbnail = options.embedThumbnail && canEmbedThumbnail(options))
    }

    private fun compatibleChoices(rows: List<ShareRow>): List<ShareChoice> {
        val known = rows.filter { it.choices.isNotEmpty() }
        val base = known.firstOrNull()?.choices ?: collectionChoices
        return base.filter { c -> known.all { row -> row.choices.any { it.matches(c.applyTo(firstSettings)) } } }
    }
}

internal class ShareRow(val data: JSONObject) {
    val kind = ShareKind.valueOf(data.getString("kind"))
    val mediaKind: ShareMediaKind = ShareMediaKind.fromProbe(data.str("mediaKind"))
    val title = data.getString("title")
    val available = data.isNull("error")
    val fixed = kind == ShareKind.FILE || kind == ShareKind.LIVE
    val choices = data.optJSONArray("choices")?.objects()?.map(ShareChoice::read).orEmpty()
    val settings = ShareSettings.read(data.optJSONObject("options") ?: JSONObject(), data.optBoolean("remembered"))
    val url = data.str("url")
    val uri = data.str("uri")
    val siteKey = data.str("siteKey")

    fun bytes(options: ShareSettings): Long? = if (fixed) choices.firstOrNull()?.bytes ?: data.longOrNull("bytes")
        else choices.firstOrNull { it.matches(options) }?.bytes

    fun options(settings: ShareSettings, automatic: Boolean): ShareSettings {
        if (fixed) return ShareSettings(subtitles = false)
        val requested = if (automatic) this.settings else settings
        if (choices.isEmpty() || choices.any { it.matches(requested) }) return requested
        if (automatic) return (choices.firstOrNull { it.mode == requested.mode && it.compat == requested.compat }
            ?: choices.first()).applyTo(requested)
        throw CoreError("$title isn't available in that format or quality")
    }
}

private val collectionChoices = listOf(null, 2160, 1440, 1080, 720, 480, 360)
    .flatMap { listOf(ShareChoice("video", it, false, null, ""), ShareChoice("video", it, true, null, "")) } +
    listOf(ShareChoice("audio", null, false, null, ""), ShareChoice("audio", null, true, null, ""))

internal fun JSONArray.objects() = (0 until length()).map { getJSONObject(it) }
internal fun JSONArray.strings() = (0 until length()).map { getString(it) }
internal fun JSONObject.longOrNull(key: String) = if (isNull(key)) null else getLong(key)
internal fun JSONObject.intOrNull(key: String) = if (isNull(key)) null else getInt(key)

internal data class PlaylistLabels(
    val cardLabel: String,
    val actionLabel: String,
    val chooserTitle: String,
    val hasMediaChoices: Boolean,
    val metaLabel: String,
)

internal fun playlistLabels(allKinds: List<ShareMediaKind>, selectedKinds: List<ShareMediaKind>): PlaylistLabels {
    val effective = selectedKinds.ifEmpty { allKinds }
    val distinctSelected = effective.distinct()
    val distinctAll = allKinds.distinct()
    val n = selectedKinds.size
    val cardLabel = when (distinctSelected.singleOrNull()) {
        ShareMediaKind.PHOTO -> "Photos"
        ShareMediaKind.VIDEO -> "Videos"
        else -> "Items"
    }
    val actionLabel = when {
        n == 0 -> "Stash"
        distinctSelected.singleOrNull() == ShareMediaKind.PHOTO -> if (n == 1) "Stash 1 photo" else "Stash $n photos"
        distinctSelected.singleOrNull() == ShareMediaKind.VIDEO -> if (n == 1) "Stash 1 video" else "Stash $n videos"
        else -> if (n == 1) "Stash 1 item" else "Stash $n items"
    }
    val chooserTitle = when (distinctAll.singleOrNull()) {
        ShareMediaKind.PHOTO -> "Choose photos"
        ShareMediaKind.VIDEO -> "Choose videos"
        else -> "Choose items"
    }
    val hasMediaChoices = distinctSelected.singleOrNull() != ShareMediaKind.PHOTO
    val metaLabel = if (distinctAll.singleOrNull() == ShareMediaKind.PHOTO || distinctAll.size > 1) "post" else "playlist"
    return PlaylistLabels(cardLabel, actionLabel, chooserTitle, hasMediaChoices, metaLabel)
}

internal fun pickThumbnail(top: String?, fallbacks: Iterable<String?>): String? =
    top?.takeIf(String::isNotBlank) ?: fallbacks.firstNotNullOfOrNull { it?.takeIf(String::isNotBlank) }

internal fun totalSize(sizes: List<Long?>): Long? {
    if (sizes.isEmpty()) return null
    var total = 0L
    for (size in sizes) {
        if (size == null || size < 0 || Long.MAX_VALUE - total < size) return null
        total += size
    }
    return total
}
