package dev.stash.app

import android.net.Uri
import org.json.JSONArray
import org.json.JSONObject
import java.util.Locale

enum class ShareKind { VIDEO, PLAYLIST, LINKS, FILE, LIVE }

enum class ShareMediaKind {
    VIDEO, PHOTO, AUDIO, GIF;

    companion object {
        fun fromProbe(value: String?, isGif: Boolean = false): ShareMediaKind = when {
            value?.equals("gif", ignoreCase = true) == true || isGif -> GIF
            value?.equals("photo", ignoreCase = true) == true -> PHOTO
            value?.equals("audio", ignoreCase = true) == true -> AUDIO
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
    val playlistFolder: Boolean = true,
    val start: Double? = null,
    val end: Double? = null,
    val stopAfter: Long? = null,
    val stopAt: Long? = null,
) {
    internal fun engineOptions(playlist: Boolean? = null, includeTiming: Boolean = false): JSONObject = JSONObject()
        .put("mode", mode).put("max_height", maxHeight ?: JSONObject.NULL).put("compat", compat)
        .put("subtitles", subtitles).put("playlist", playlist ?: JSONObject.NULL)
        .apply {
            if (includeTiming) {
                if (start != null && start > 0.0) put("start", start)
                if (end != null) put("end", end)
                if (stopAfter != null) put("stop_after", stopAfter)
                if (stopAt != null) put("stop_at", stopAt)
            }
        }

    internal fun validate() {
        if (mode != "video" && mode != "audio") throw CoreError("Choose a download format")
        if (maxHeight != null && maxHeight !in 144..4320) throw CoreError("Choose a valid video quality")
        val maxSec = 7L * 24 * 3600
        if (start != null && (start.isNaN() || start < 0.0 || start > maxSec)) {
            throw CoreError("Choose a valid start time")
        }
        if (end != null && (end.isNaN() || end < 0.0 || end > maxSec)) {
            throw CoreError("Choose a valid end time")
        }
        if (end != null && end - (start ?: 0.0) < 0.1) {
            throw CoreError("The end of a part must come after its start")
        }
        if (stopAfter != null && stopAfter !in 1..maxSec) {
            throw CoreError("Choose a valid stop time")
        }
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
    val isGif: Boolean = kind == ShareKind.VIDEO && (
        rows.firstOrNull()?.isGif == true ||
        (choices.isNotEmpty() && choices.all { it.ext.equals("gif", ignoreCase = true) })
    )
    val settings: ShareSettings = initialSettings(firstSettings)
    val items = rows.map { row ->
        ShareItem(row.title, row.data.str("thumbnail"), row.data.longOrNull("duration"),
            row.bytes(settings), row.available, row.data.str("error"), row.mediaKind)
    }

    internal fun playlistLabels(selected: Set<Int> = this.selected): PlaylistLabels =
        playlistLabels(rows.map { it.mediaKind }, selected.sorted().mapNotNull { rows.getOrNull(it)?.mediaKind })

    fun bytes(settings: ShareSettings, selected: Set<Int> = this.selected): Long? =
        totalSize(selected.map { rows.getOrNull(it)?.bytes(settings) })

    fun bytes(defaultSettings: ShareSettings, overrides: Map<Int, ShareSettings>, selected: Set<Int> = this.selected): Long? =
        totalSize(selected.map { idx -> rows.getOrNull(idx)?.bytes(overrides[idx] ?: defaultSettings) })

    fun hasDifferentSites(): Boolean = kind == ShareKind.LINKS &&
        hasDifferentHostNames(rows.map { it.data.str("host") })

    fun hasMixedMedia(selected: Set<Int> = this.selected): Boolean {
        val kinds = selected.mapNotNull { rows.getOrNull(it)?.mediaKind }.ifEmpty { rows.map { it.mediaKind } }
        return hasMixedMediaKinds(kinds)
    }

    fun canEmbedThumbnail(settings: ShareSettings): Boolean = kind == ShareKind.VIDEO &&
        thumbnail?.let(Uri::parse)?.let { it.scheme == "https" && it.host != null && it.userInfo == null } == true &&
        choices.firstOrNull { it.matches(settings) }?.ext in setOf("mp4", "m4a")

    private fun initialSettings(base: ShareSettings): ShareSettings {
        val options = if (choices.isEmpty() || choices.any { it.matches(base) }) base
            else (choices.firstOrNull { it.mode == base.mode && it.compat == base.compat } ?: choices.first()).applyTo(base)
        return options.copy(embedThumbnail = options.embedThumbnail && canEmbedThumbnail(options))
    }

    private fun compatibleChoices(rows: List<ShareRow>): List<ShareChoice> {
        if (hasDifferentSites()) return collectionChoices
        val known = rows.filter { it.choices.isNotEmpty() }
        val base = known.firstOrNull()?.choices ?: collectionChoices
        val common = base.filter { c -> known.all { row -> row.choices.any { it.matches(c.applyTo(firstSettings)) } } }
        return common.ifEmpty { collectionChoices }
    }
}

internal class ShareRow(val data: JSONObject) {
    val kind = ShareKind.valueOf(data.getString("kind"))
    val title = data.getString("title")
    val available = data.isNull("error")
    val fixed = kind == ShareKind.FILE || kind == ShareKind.LIVE
    val choices = data.optJSONArray("choices")?.objects()?.map(ShareChoice::read).orEmpty()
    val isGif: Boolean = isGifProbe(
        flag = data.optBoolean("gif"),
        mediaKind = data.str("mediaKind"),
        choiceExts = choices.map { it.ext },
    )
    val mediaKind: ShareMediaKind = ShareMediaKind.fromProbe(data.str("mediaKind"), isGif = isGif)
    val settings = ShareSettings.read(data.optJSONObject("options") ?: JSONObject(), data.optBoolean("remembered"))
    val url = data.str("url")
    val uri = data.str("uri")
    val siteKey = data.str("siteKey")

    fun bytes(options: ShareSettings): Long? = if (fixed) choices.firstOrNull()?.bytes ?: data.longOrNull("bytes")
        else choices.firstOrNull { it.matches(options) }?.bytes

    fun options(settings: ShareSettings, automatic: Boolean, allowClosest: Boolean = false): ShareSettings {
        if (fixed) {
            return if (kind == ShareKind.LIVE && !automatic) {
                ShareSettings(subtitles = false, stopAfter = settings.stopAfter, stopAt = settings.stopAt)
            } else {
                ShareSettings(subtitles = false)
            }
        }
        val requested = if (automatic) this.settings else settings
        if (choices.isEmpty() || choices.any { it.matches(requested) }) return requested
        if (automatic || allowClosest) {
            val sameKind = choices.filter { it.mode == requested.mode && it.compat == requested.compat }
                .ifEmpty { choices.filter { it.mode == requested.mode } }
                .ifEmpty { choices }
            val cap = requested.maxHeight
            val closest = if (cap != null) {
                sameKind.filter { (it.maxHeight ?: it.height ?: Int.MAX_VALUE) <= cap }
                    .maxByOrNull { it.maxHeight ?: it.height ?: 0 }
                    ?: sameKind.minByOrNull { it.maxHeight ?: it.height ?: Int.MAX_VALUE }
            } else {
                sameKind.maxByOrNull { it.maxHeight ?: it.height ?: Int.MAX_VALUE }
            }
            return (closest ?: choices.first()).applyTo(requested)
        }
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

enum class LoadingFormatPreset(val label: String) {
    DEFAULT("Default"),
    BEST("Best"),
    SMALLEST("Smallest"),
    AUDIO("Audio"),
}

internal data class LoadingButtonState(
    val singleLabel: String,
    val singleEnabled: Boolean,
    val split: Boolean,
    val leftLabel: String,
    val rightLabel: String,
)

internal fun shouldShowLoadingFormatRow(hasAttachments: Boolean, slowElapsed: Boolean): Boolean =
    !hasAttachments && slowElapsed

internal fun loadingButtonState(
    hasAttachments: Boolean,
    linkCount: Int,
    looksLikePlaylist: Boolean,
    slowElapsed: Boolean,
): LoadingButtonState = when {
    hasAttachments -> LoadingButtonState("stash", singleEnabled = false, split = false, leftLabel = "", rightLabel = "")
    linkCount > 1 -> LoadingButtonState("stash $linkCount links", singleEnabled = true, split = true, leftLabel = "Notify me", rightLabel = "stash $linkCount links")
    looksLikePlaylist -> LoadingButtonState("stash all", singleEnabled = true, split = slowElapsed, leftLabel = "Notify me", rightLabel = "stash all")
    else -> LoadingButtonState("stash", singleEnabled = false, split = slowElapsed, leftLabel = "Notify me", rightLabel = "stash anyway")
}

internal fun applyLoadingFormat(snapshot: ShareSnapshot, preset: LoadingFormatPreset): ShareSettings {
    val base = snapshot.settings
    if (preset == LoadingFormatPreset.DEFAULT || snapshot.choices.isEmpty()) return base
    val chosen = when (preset) {
        LoadingFormatPreset.DEFAULT -> null
        LoadingFormatPreset.BEST -> snapshot.choices
            .filter { it.mode == "video" }
            .sortedWith(compareBy<ShareChoice> { it.compat }.thenByDescending { it.maxHeight ?: Int.MAX_VALUE }.thenByDescending { it.height ?: Int.MAX_VALUE })
            .firstOrNull()
        LoadingFormatPreset.SMALLEST -> snapshot.choices
            .filter { it.mode == "video" }
            .sortedWith(compareBy<ShareChoice> { it.bytes ?: Long.MAX_VALUE }.thenBy { it.maxHeight ?: Int.MAX_VALUE }.thenBy { it.compat })
            .firstOrNull()
        LoadingFormatPreset.AUDIO -> snapshot.choices
            .filter { it.mode == "audio" }
            .sortedBy { it.compat != base.compat }
            .firstOrNull()
    } ?: return base
    val updated = chosen.applyTo(base)
    return if (updated.embedThumbnail && !snapshot.canEmbedThumbnail(updated)) updated.copy(embedThumbnail = false) else updated
}

private val urlPattern = Regex("""https?://[^\s<>"'\])]+""", RegexOption.IGNORE_CASE)

internal fun extractShareUrls(text: String): List<String> = urlPattern.findAll(text)
    .map { it.value.trimEnd('.', ',', ';', ':', '!', '?') }
    .distinct()
    .toList()

internal fun looksLikePlaylistUrl(url: String): Boolean {
    val lower = url.lowercase(Locale.ROOT)
    return "list=" in lower || "/playlist" in lower || "/sets/" in lower
}

internal fun stashActionLabel(
    kind: ShareKind,
    allKinds: List<ShareMediaKind>,
    selectedKinds: List<ShareMediaKind>,
    selectedCount: Int,
    hasAttachments: Boolean,
    isGif: Boolean = false,
): String = when {
    selectedCount == 0 -> "stash"
    kind == ShareKind.PLAYLIST -> playlistLabels(allKinds, selectedKinds).actionLabel
    kind == ShareKind.LINKS -> when {
        hasAttachments -> if (selectedCount == 1) "stash 1 file" else "stash $selectedCount files"
        else -> if (selectedCount == 1) "stash 1 link" else "stash $selectedCount links"
    }
    kind == ShareKind.FILE -> "stash file"
    kind == ShareKind.LIVE -> "Record live"
    isGif -> "stash GIF"
    else -> "stash video"
}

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
        ShareMediaKind.GIF -> if (n == 1) "GIF" else "GIFs"
        ShareMediaKind.VIDEO -> "Videos"
        else -> "Items"
    }
    val actionLabel = when {
        n == 0 -> "stash"
        distinctSelected.size > 1 -> "stash post"
        distinctSelected.singleOrNull() == ShareMediaKind.PHOTO -> if (n == 1) "stash 1 photo" else "stash $n photos"
        distinctSelected.singleOrNull() == ShareMediaKind.GIF -> if (n == 1) "stash GIF" else "stash $n GIFs"
        distinctSelected.singleOrNull() == ShareMediaKind.VIDEO -> if (n == 1) "stash 1 video" else "stash $n videos"
        else -> if (n == 1) "stash 1 item" else "stash $n items"
    }
    val chooserTitle = when (distinctAll.singleOrNull()) {
        ShareMediaKind.PHOTO -> "Choose photos"
        ShareMediaKind.GIF -> "Choose GIFs"
        ShareMediaKind.VIDEO -> "Choose videos"
        else -> "Choose items"
    }
    val hasMediaChoices = distinctSelected.singleOrNull() !in setOf(ShareMediaKind.PHOTO, ShareMediaKind.GIF)
    val metaLabel = if (distinctAll.singleOrNull() == ShareMediaKind.PHOTO || distinctAll.singleOrNull() == ShareMediaKind.GIF || distinctAll.size > 1) "post" else "playlist"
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

internal fun formatLabelText(mode: String, compat: Boolean): String = when {
    mode == "audio" && compat -> "Audio · M4A"
    mode == "audio" -> "Audio only"
    compat -> "Video · MP4"
    else -> "Video"
}

internal fun qualityLabelText(settings: ShareSettings): String =
    settings.maxHeight?.let { "${it}p" } ?: "Best"

internal fun computeAggregateFormatLabel(itemSettings: List<ShareSettings>): String {
    if (itemSettings.isEmpty()) return "Video"
    val kinds = itemSettings.map { it.mode to it.compat }.distinct()
    if (kinds.size > 1) return "Custom"
    val (mode, compat) = kinds.single()
    return formatLabelText(mode, compat)
}

internal fun computeAggregateQualityLabel(itemSettings: List<ShareSettings>): String {
    if (itemSettings.isEmpty()) return "Best"
    val videos = itemSettings.filter { it.mode == "video" }
    val source = videos.ifEmpty { itemSettings }
    val heights = source.map { it.maxHeight }.distinct()
    if (heights.size > 1) return "Custom"
    return heights.single()?.let { "${it}p" } ?: "Best"
}

internal fun computeAggregateSubtitlesLabel(itemSettings: List<ShareSettings>, supported: Boolean): String {
    if (!supported) return "Off"
    if (itemSettings.isEmpty()) return "Off"
    val subs = itemSettings.map { it.subtitles }.distinct()
    if (subs.size > 1) return "Custom"
    return if (subs.single()) "On" else "Off"
}

internal fun isItemCustomized(
    index: Int,
    defaultSettings: ShareSettings,
    overrides: Map<Int, ShareSettings>,
): Boolean {
    val custom = overrides[index] ?: return false
    return custom.mode != defaultSettings.mode ||
        custom.compat != defaultSettings.compat ||
        custom.maxHeight != defaultSettings.maxHeight ||
        custom.subtitles != defaultSettings.subtitles
}

internal fun updateAllOverrides(
    defaultSettings: ShareSettings,
    overrides: Map<Int, ShareSettings>,
    transform: (ShareSettings) -> ShareSettings,
): Pair<ShareSettings, Map<Int, ShareSettings>> {
    val newDefault = transform(defaultSettings)
    val newOverrides = mutableMapOf<Int, ShareSettings>()
    for ((idx, cur) in overrides) {
        val updated = transform(cur)
        if (updated != newDefault) newOverrides[idx] = updated
    }
    return newDefault to newOverrides
}

internal fun hasDifferentHostNames(hosts: Iterable<String?>): Boolean =
    hosts.mapNotNull { it?.trim()?.takeIf(String::isNotBlank)?.lowercase(Locale.ROOT) }.distinct().size > 1

internal fun hasMixedMediaKinds(kinds: Iterable<ShareMediaKind>): Boolean {
    val list = kinds.toList()
    return ShareMediaKind.PHOTO in list && list.any { it != ShareMediaKind.PHOTO }
}

internal fun isGifProbe(flag: Boolean, mediaKind: String?, choiceExts: List<String>): Boolean =
    flag || mediaKind?.equals("gif", ignoreCase = true) == true ||
        (choiceExts.isNotEmpty() && choiceExts.all { it.equals("gif", ignoreCase = true) })
