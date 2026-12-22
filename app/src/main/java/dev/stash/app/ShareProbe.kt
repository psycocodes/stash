package dev.stash.app

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.provider.OpenableColumns
import android.util.AtomicFile
import android.webkit.MimeTypeMap
import androidx.work.Constraints
import androidx.work.ExistingWorkPolicy
import androidx.work.OneTimeWorkRequest
import androidx.work.OutOfQuotaPolicy
import androidx.work.WorkManager
import androidx.work.workDataOf
import org.json.JSONArray
import org.json.JSONObject
import java.io.FileNotFoundException
import java.nio.charset.StandardCharsets.UTF_8
import java.util.Locale
import java.util.UUID
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executors

class ShareRequest internal constructor(
    internal val id: UUID,
    internal val text: String,
    internal val attachments: List<Uri> = emptyList(),
) {
    val hasAttachments: Boolean get() = attachments.isNotEmpty()
    internal var probe: CompletableFuture<Result<ShareSnapshot>>? = null
}

data class ShareReceipt(val jobId: Long?, val imported: Int = 0, val failed: Int = 0)

object ShareProbe {
    const val QUEUE = "dev.stash.app.QUEUE"
    internal const val READY = "dev.stash.app.STASH_READY"
    internal const val REQUEST_ID = "stashRequest"
    private const val RETENTION_MS = 7L * 24 * 60 * 60 * 1000
    private val coordinator = Executors.newFixedThreadPool(2)
    private val network = Executors.newFixedThreadPool(4)
    private val draftExecutor = Executors.newSingleThreadExecutor()
    private val deferred = ConcurrentHashMap<UUID, ShareRequest>()
    private val activeFlows = ConcurrentHashMap.newKeySet<String>()

    fun request(intent: Intent): ShareRequest {
        val clips = intent.clipData?.let { data -> (0 until data.itemCount).map(data::getItemAt) }.orEmpty()
        @Suppress("DEPRECATION")
        val extraStreams = runCatching {
            if (intent.action == Intent.ACTION_SEND_MULTIPLE) intent.getParcelableArrayListExtra<Uri>(Intent.EXTRA_STREAM).orEmpty()
            else listOfNotNull(intent.getParcelableExtra<Uri>(Intent.EXTRA_STREAM))
        }.getOrDefault(emptyList())
        val streams = (extraStreams + clips.mapNotNull { it.uri }).distinct()
        val attachments = streams.filter { it.scheme == "content" }
        val extraText = runCatching { intent.getCharSequenceExtra(Intent.EXTRA_TEXT) }.getOrNull()
        val multipleText = runCatching { intent.getCharSequenceArrayListExtra(Intent.EXTRA_TEXT) }.getOrNull().orEmpty()
        val text = (listOfNotNull(intent.getStringExtra(Intent.EXTRA_SUBJECT), extraText) + multipleText +
            clips.mapNotNull { it.text } + streams.filter { it.scheme == "http" || it.scheme == "https" })
            .distinct().joinToString("\n")
        return ShareRequest(UUID.randomUUID(), text, attachments)
    }

    fun ready(context: Context, intent: Intent): ShareSnapshot? {
        if (intent.action != READY) return null
        val id = intent.getStringExtra(REQUEST_ID)?.let { runCatching { UUID.fromString(it) }.getOrNull() }
            ?: throw CoreError("This stash preview is unavailable")
        val state = read(context, id) ?: throw CoreError("This stash preview has expired")
        if (state.optBoolean("stash")) throw CoreError("This stash preview is unavailable")
        state.str("error")?.let { throw CoreError(it) }
        return state.optJSONObject("snapshot")?.let(::ShareSnapshot)
            ?: throw CoreError("This stash preview is still getting ready")
    }

    fun start(context: Context, request: ShareRequest, callback: (Result<ShareSnapshot>) -> Unit) {
        val main = Handler(Looper.getMainLooper())
        future(context.applicationContext, request).thenAccept { result -> main.post { callback(result) } }
    }

    fun defer(
        context: Context,
        request: ShareRequest,
        stash: Boolean,
        loadingFormat: LoadingFormatPreset = LoadingFormatPreset.DEFAULT,
    ) {
        if (request.hasAttachments) throw CoreError("Keep the sheet open to save shared files")
        val ctx = context.applicationContext
        val output = if (stash) Store.shareOutput(ctx) else null
        val file = stateFile(ctx, request.id).baseFile
        // Ready snapshots contain shared links and preview metadata. Prune old, finished handoffs.
        file.parentFile?.listFiles()?.filter { it.name.endsWith(".json") && it.lastModified() < System.currentTimeMillis() - RETENTION_MS }
            ?.forEach { expired ->
                if (runCatching { JSONObject(expired.readText()).optBoolean("finished") }.getOrDefault(false)) expired.delete()
            }
        if (file.exists()) return
        val state = JSONObject().put("text", request.text).put("stash", stash)
            .put("formatPreset", loadingFormat.name)
        if (output != null) state.put("output", output.json())
        write(ctx, request.id, state)
        deferred[request.id] = request
        val work = OneTimeWorkRequest.Builder(StashWorker::class.java)
            .setInputData(workDataOf(REQUEST_ID to request.id.toString()))
            .setConstraints(Constraints.Builder().setRequiredNetworkType(DownloadWorker.network(ctx)).build())
            .setExpedited(OutOfQuotaPolicy.RUN_AS_NON_EXPEDITED_WORK_REQUEST).build()
        WorkManager.getInstance(ctx).enqueueUniqueWork("stash:${request.id}", ExistingWorkPolicy.KEEP, work)
    }

    fun queueIntent(context: Context, jobId: Long? = null): Intent = Intent(context, HostActivity::class.java)
        .setAction(QUEUE).addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP).apply {
            if (jobId != null) putExtra("jobId", jobId)
        }

    /** Called off the main thread. Imports consume the sender's URI grant before the sheet closes. */
    fun stash(context: Context, snapshot: ShareSnapshot, settings: ShareSettings, selected: Set<Int> = snapshot.selected): ShareReceipt {
        val output = Store.shareOutput(context)
        if (snapshot.rows.any { it.uri != null }) return importFiles(context, snapshot, settings, selected, output)
        val ids = submit(context, snapshot, settings, selected, output, automatic = false)
        if (ids.isNotEmpty()) DownloadWorker.kick(context)
        return ShareReceipt(ids.firstOrNull())
    }

    internal data class DraftKey(
        val settings: ShareSettings,
        val selected: Set<Int>,
        val folder: String?,
        val perItemSettings: Map<Int, ShareSettings> = emptyMap(),
    )

    internal class DraftSession(val requestId: UUID) {
        @Volatile var desiredKey: DraftKey? = null
        var syncedKey: DraftKey? = null
        var jobIds: List<Long> = emptyList()
        var discarded = false
        var committed = false
    }

    internal fun markFlowActive(requestId: UUID) {
        activeFlows += requestId.toString()
    }

    internal fun markFlowInactive(requestId: UUID) {
        activeFlows -= requestId.toString()
    }

    internal fun cleanupOrphanedDrafts(context: Context) {
        val ctx = context.applicationContext
        draftExecutor.execute {
            val orphans = Store.takeOrphanedDraftJobs(ctx, activeFlows)
            if (orphans.isNotEmpty()) {
                runCatching {
                    Core.ensure(ctx)
                    removeJobs(ctx, orphans)
                }
            }
        }
    }

    internal fun syncDraft(
        context: Context,
        session: DraftSession,
        snapshot: ShareSnapshot,
        key: DraftKey,
    ) {
        val ctx = context.applicationContext
        session.desiredKey = key
        if (snapshot.rows.any { it.uri != null }) return
        draftExecutor.execute {
            if (session.discarded || session.committed) return@execute
            if (session.desiredKey != key) return@execute
            if (session.syncedKey == key && session.jobIds.isNotEmpty()) return@execute
            runCatching {
                Core.ensure(ctx)
                removeDraftSessionJobs(ctx, session)
                if (key.selected.isEmpty() || Store.needsShareFolder(ctx)) return@execute
                val output = Store.shareOutput(ctx)
                val ids = synchronized(Store.shareSubmission) {
                    val submitted = submit(
                        ctx, snapshot, key.settings, key.selected, output,
                        automatic = false, remember = false, perItemSettings = key.perItemSettings,
                    )
                    submitted.forEach { id -> runCatching { Core.ok(Core.control(id, "pause")) } }
                    submitted
                }
                session.jobIds = ids
                session.syncedKey = key
                Store.recordDraftJobs(ctx, session.requestId.toString(), ids)
            }
        }
    }

    internal fun commitDraftOrSubmit(
        context: Context,
        session: DraftSession,
        snapshot: ShareSnapshot,
        key: DraftKey,
    ): ShareReceipt {
        val ctx = context.applicationContext
        session.desiredKey = key
        val output = Store.shareOutput(ctx)
        if (snapshot.rows.any { it.uri != null }) {
            return importFiles(ctx, snapshot, key.settings, key.selected, output)
        }
        return draftExecutor.submit<ShareReceipt> {
            Core.ensure(ctx)
            val existingIds = if (session.syncedKey == key && session.jobIds.isNotEmpty()) {
                val activeJobs = Core.ok(Core.jobs()).getJSONArray("jobs").objects().associateBy { it.getLong("id") }
                val allPausedOrQueued = session.jobIds.all { id ->
                    activeJobs[id]?.optString("state") in setOf("paused", "queued")
                }
                if (allPausedOrQueued) session.jobIds else emptyList()
            } else emptyList()

            val ids = if (existingIds.isNotEmpty()) {
                val chosen = selectedRows(snapshot, key.settings, key.selected)
                val single = chosen.singleOrNull()?.let { row ->
                    val idx = key.selected.single()
                    row.options(key.perItemSettings[idx] ?: key.settings, automatic = false)
                }
                if (single?.embedThumbnail == true && !snapshot.canEmbedThumbnail(single)) {
                    throw CoreError("Choose MP4 or M4A to embed this thumbnail")
                }
                namedOutput(ctx, output, chosen, key.settings)
                existingIds.forEach { id ->
                    val st = runCatching {
                        Core.ok(Core.jobs()).getJSONArray("jobs").objects().firstOrNull { it.getLong("id") == id }?.optString("state")
                    }.getOrNull()
                    if (st == "paused") Core.ok(Core.control(id, "resume"))
                }
                snapshot.rows.firstOrNull { it.available && !it.fixed }?.siteKey?.let {
                    Store.rememberShare(ctx, it, key.settings)
                }
                existingIds
            } else {
                removeDraftSessionJobs(ctx, session)
                submit(
                    ctx, snapshot, key.settings, key.selected, output,
                    automatic = false, remember = true, perItemSettings = key.perItemSettings,
                )
            }
            session.committed = true
            session.jobIds = emptyList()
            session.syncedKey = null
            Store.recordDraftJobs(ctx, session.requestId.toString(), emptyList())
            if (ids.isNotEmpty()) DownloadWorker.kick(ctx)
            ShareReceipt(ids.firstOrNull())
        }.get()
    }

    internal fun discardDraft(context: Context, session: DraftSession) {
        val ctx = context.applicationContext
        session.discarded = true
        draftExecutor.execute {
            runCatching {
                Core.ensure(ctx)
                removeDraftSessionJobs(ctx, session)
            }
        }
    }

    private fun removeDraftSessionJobs(ctx: Context, session: DraftSession) {
        if (session.jobIds.isNotEmpty()) {
            removeJobs(ctx, session.jobIds)
            session.jobIds = emptyList()
        }
        session.syncedKey = null
        Store.recordDraftJobs(ctx, session.requestId.toString(), emptyList())
    }

    private fun removeJobs(ctx: Context, ids: List<Long>) {
        ids.forEach { id ->
            runCatching {
                val res = Core.control(id, "remove")
                if (JSONObject(res).has("error")) {
                    Core.control(id, "pause")
                    Core.control(id, "remove")
                }
            }
            Store.forgetShareOutput(ctx, id)
        }
    }

    internal fun await(context: Context, id: UUID, text: String): ShareSnapshot {
        val request = deferred.remove(id) ?: ShareRequest(id, text)
        return future(context.applicationContext, request).get().getOrThrow()
    }

    internal fun read(context: Context, id: UUID): JSONObject? {
        return try {
            JSONObject(stateFile(context, id).readFully().toString(UTF_8))
        } catch (_: FileNotFoundException) {
            null
        }
    }

    internal fun write(context: Context, id: UUID, state: JSONObject) {
        val file = stateFile(context, id)
        val out = file.startWrite()
        try {
            out.write(state.toString().toByteArray(UTF_8))
            file.finishWrite(out)
        } catch (e: Exception) {
            file.failWrite(out)
            throw e
        }
    }

    private fun stateFile(context: Context, id: UUID) = AtomicFile(context.filesDir.resolve("stash/$id.json"))

    private fun future(ctx: Context, request: ShareRequest): CompletableFuture<Result<ShareSnapshot>> = synchronized(request) {
        request.probe ?: CompletableFuture.supplyAsync({ runCatching { probe(ctx, request) } }, coordinator)
            .also { request.probe = it }
    }

    private fun probe(ctx: Context, request: ShareRequest): ShareSnapshot {
        if (request.hasAttachments) {
            val files = request.attachments.map { fileRow(ctx, it) }
            return snapshot(files, links = files.size > 1)
        }
        Core.ensure(ctx)
        val preview = Core.ok(Core.preview(request.text, ""))
        val command = preview.getJSONObject("command")
        val urls = command.getJSONArray("urls").strings()
        if (urls.isEmpty()) throw CoreError("No link found in the shared text")
        val sites = preview.getJSONArray("sites")
        val rows = urls.mapIndexed { index, url ->
            CompletableFuture.supplyAsync({
                val host = host(url)
                val site = if (sites.isNull(index)) "generic" else sites.getString(index)
                val key = if (site == "generic") "web:$host" else site
                val remembered = Store.sharePreferences(ctx, key)
                val opts = if (remembered == null) command.getJSONObject("options") else Core.ok(Core.preview(
                    request.text, remembered.engineOptions().toString(),
                )).getJSONObject("command").getJSONObject("options")
                if (remembered?.embedThumbnail == true) opts.put("embed_thumbnail", true)
                val meta = runCatching { Core.ok(Core.probeShare(url, opts.toString())) }.getOrElse { error ->
                    JSONObject().put("kind", "VIDEO").put("title", url).put("site", site)
                        .put("error", error.message ?: "Could not read this link")
                }
                meta.put("url", url).put("host", host).put("siteKey", key).put("options", opts)
                    .put("remembered", remembered != null)
            }, network)
        }.map { it.get() }
        return snapshot(rows, links = rows.size > 1)
    }

    private fun snapshot(rows: List<JSONObject>, links: Boolean): ShareSnapshot {
        val first = rows.first()
        if (!links) first.str("error")?.let { throw CoreError(it) }
        val kind = if (links) ShareKind.LINKS else ShareKind.valueOf(first.getString("kind"))
        val title = if (links) "${first.getString("title")} + ${rows.size - 1} more" else first.getString("title")
        val site = first.optString("site")
        val items = if (kind == ShareKind.PLAYLIST) {
            first.getJSONArray("entries").objects().map { entry ->
                val url = entry.str("url")
                val entryKind = entry.str("kind")?.lowercase(Locale.ROOT)
                val unavailable = when (entryKind) {
                    "photo" -> "Unavailable photo"
                    "audio" -> "Unavailable audio"
                    else -> "Unavailable video"
                }
                JSONObject().put("kind", "VIDEO").put("title", entry.str("title") ?: url ?: unavailable)
                    .put("url", url ?: JSONObject.NULL).put("options", first.getJSONObject("options"))
                    .put("siteKey", first.getString("siteKey")).put("remembered", first.optBoolean("remembered"))
                    .apply {
                        entryKind?.let { put("mediaKind", it) }
                        if (entry.optBoolean("gif")) put("gif", true)
                        entry.str("thumbnail")?.let { put("thumbnail", it) }
                        entry.longOrNull("duration")?.takeIf { it >= 0 }?.let { put("duration", it) }
                        if (url == null) put("error", unavailable)
                    }
            }
        } else rows
        val thumbnail = pickThumbnail(first.str("thumbnail"), items.map { it.str("thumbnail") })
        return ShareSnapshot(JSONObject().put("kind", kind.name).put("title", title)
            .put("siteLabel", siteLabel(site, first.optString("host"))).put("host", first.optString("host"))
            .put("reel", site == "instagram" && Uri.parse(first.optString("url")).path?.let {
                it.startsWith("/reel/") || it.startsWith("/reels/")
            } == true)
            .put("thumbnail", thumbnail ?: JSONObject.NULL).put("uploader", first.opt("uploader"))
            .put("duration", first.opt("duration")).put("hasSubtitles", rows.any { it.optBoolean("hasSubtitles") })
            .put("url", if (links) JSONObject.NULL else first.opt("url"))
            .put("rows", JSONArray(items)))
    }

    private fun fileRow(ctx: Context, uri: Uri): JSONObject {
        val mime = runCatching { ctx.contentResolver.getType(uri) }.getOrNull() ?: "application/octet-stream"
        val extension = MimeTypeMap.getSingleton().getExtensionFromMimeType(mime)
        var name = listOfNotNull("Shared file", extension).joinToString(".")
        var size: Long? = null
        val error = runCatching {
            ctx.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)
                ?.use { cursor ->
                    if (cursor.moveToFirst()) {
                        cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME).takeIf { it >= 0 && !cursor.isNull(it) }
                            ?.let { name = cursor.getString(it).ifBlank { name } }
                        cursor.getColumnIndex(OpenableColumns.SIZE).takeIf { it >= 0 && !cursor.isNull(it) }
                            ?.let { size = cursor.getLong(it).takeIf { bytes -> bytes >= 0 } }
                    }
                }
        }.exceptionOrNull()
        return JSONObject().put("kind", "FILE").put("site", "file").put("title", name)
            .put("mime", mime).put("bytes", size ?: JSONObject.NULL).put("uri", uri.toString()).apply {
                if (error is SecurityException) put("error", "The sharing app did not give access to this file")
            }
    }

    internal fun submit(
        ctx: Context,
        snapshot: ShareSnapshot,
        settings: ShareSettings,
        selected: Set<Int>,
        output: ShareOutput,
        automatic: Boolean,
        remember: Boolean = !automatic,
        perItemSettings: Map<Int, ShareSettings> = emptyMap(),
    ): List<Long> {
        val chosen = selectedRows(snapshot, settings, selected)
        val chosenIndexes = selected.sorted()
        val single = chosen.singleOrNull()?.let { row ->
            val idx = chosenIndexes.single()
            row.options(perItemSettings[idx] ?: settings, automatic)
        }
        val wantsCover = single?.embedThumbnail == true
        val canEmbed = single != null && snapshot.canEmbedThumbnail(single)
        if (!automatic && wantsCover && !canEmbed) throw CoreError("Choose MP4 or M4A to embed this thumbnail")
        val playlistSubfolder = if (snapshot.kind == ShareKind.PLAYLIST && settings.playlistFolder) {
            Core.ensure(ctx)
            Core.safeName(snapshot.title).takeIf { it.isNotBlank() }
        } else null
        val destination = namedOutput(ctx, output, chosen, settings).copy(
            coverUrl = snapshot.thumbnail.takeIf { wantsCover && canEmbed },
            subfolder = playlistSubfolder,
        )
        val multiSites = snapshot.hasDifferentSites()
        // A whole playlist goes in as its own link, so it is one row and one notification.
        // shortcut: a part of a playlist still goes in as separate downloads; the engine takes no choice of items.
        val wholeList = snapshot.data.str("url")?.takeIf {
            snapshot.kind == ShareKind.PLAYLIST && selected == snapshot.selected && perItemSettings.isEmpty() &&
                settings.playlistFolder && settings.fileName.isNullOrBlank()
        }
        val urls = if (wholeList != null) {
            listOf(wholeList to chosen.first().options(settings, automatic).engineOptions(true).toString())
        } else chosenIndexes.zip(chosen).map { (idx, row) ->
            val url = row.url ?: throw CoreError("An item has no download link")
            val itemSettings = perItemSettings[idx] ?: settings
            val allowClosest = multiSites && idx !in perItemSettings
            val opts = row.options(itemSettings, automatic, allowClosest).engineOptions(
                if (row.kind == ShareKind.PLAYLIST) true else if (snapshot.kind == ShareKind.PLAYLIST) false
                else row.data.optJSONObject("options")?.let { if (it.isNull("playlist")) null else it.getBoolean("playlist") },
                includeTiming = snapshot.kind != ShareKind.PLAYLIST && row.kind != ShareKind.PLAYLIST,
            )
            url to opts.toString()
        }
        val ids = synchronized(Store.shareSubmission) {
            urls.groupBy({ it.second }, { it.first }).flatMap { (opts, links) ->
                // Engine::submit validates URLs and the typed options again before it writes jobs.
                val ids = Core.ok(Core.submit(links.joinToString("\n"), opts)).getJSONArray("jobs")
                    .objects().map { it.getLong("id") }
                Store.recordShareOutput(ctx, ids, destination)
                ids
            }
        }
        if (remember) snapshot.rows.firstOrNull { it.available && !it.fixed }?.siteKey?.let {
            Store.rememberShare(ctx, it, settings)
        }
        return ids
    }

    private fun selectedRows(snapshot: ShareSnapshot, settings: ShareSettings, selected: Set<Int>): List<ShareRow> {
        settings.validate()
        if (selected.isEmpty()) throw CoreError("Choose at least one item to stash")
        return selected.sorted().map { index ->
            snapshot.rows.getOrNull(index)?.takeIf { it.available } ?: throw CoreError("An item is no longer available")
        }
    }

    private fun namedOutput(ctx: Context, output: ShareOutput, chosen: List<ShareRow>, settings: ShareSettings): ShareOutput {
        Core.ensure(ctx)
        val name = settings.fileName?.trim()?.takeIf { it.isNotEmpty() }?.let(Core::safeName)
        if (name != null && (chosen.size != 1 || chosen[0].kind == ShareKind.PLAYLIST)) throw CoreError("Choose one item to name its file")
        return output.copy(fileName = name)
    }

    private fun importFiles(ctx: Context, snapshot: ShareSnapshot, settings: ShareSettings, selected: Set<Int>, output: ShareOutput): ShareReceipt {
        val chosen = selectedRows(snapshot, settings, selected)
        val destination = namedOutput(ctx, output, chosen, settings)
        val jobs = chosen.map { import(ctx, it, destination) }
        val saved = jobs.filter { it.optString("state") == "done" }
        return ShareReceipt((saved.firstOrNull() ?: jobs.firstOrNull())?.getLong("id"), saved.size, jobs.size - saved.size)
    }

    private fun import(ctx: Context, row: ShareRow, destination: ShareOutput): JSONObject {
        val uri = Uri.parse(row.uri!!)
        val result = JSONObject().put("title", row.title)
        try {
            val dot = row.title.lastIndexOf('.')
            val mime = row.data.getString("mime")
            val ext = row.title.substring(dot + 1).takeIf {
                dot > 0 && it.length in 1..12 && it.all(Char::isLetterOrDigit)
            } ?: ""
            val original = if (ext.isEmpty()) row.title else row.title.substring(0, dot)
            val stem = destination.stem(Core.safeName(original), ext)
            val out = (ctx.contentResolver.openInputStream(uri) ?: throw CoreError("Cannot read the shared file")).use {
                destination.write(ctx, null, stem, ext, mime, it)
            }
            result.put("files", JSONArray().put(out.toString()))
        } catch (e: SecurityException) {
            result.put("error", "The sharing app did not give access to this file. Share it again from that app.")
        } catch (e: Exception) {
            result.put("error", e.message ?: "Could not save the shared file")
        }
        return Core.ok(Core.recordImport(result.toString())).getJSONObject("job")
    }

    private fun host(url: String) = Uri.parse(url).host?.lowercase(Locale.ROOT)?.removePrefix("www.").orEmpty()

    internal fun siteLabel(site: String?, host: String = ""): String = when (site) {
        "file" -> "Shared file"
        "generic", null, "", "null" -> host.ifEmpty { "Web" }
        "youtube" -> "YouTube"
        "x" -> "X"
        "soundcloud" -> "SoundCloud"
        "tiktok" -> "TikTok"
        "radiogarden" -> "Radio Garden"
        "tunein" -> "TuneIn"
        "dailymotion" -> "Dailymotion"
        "bandcamp" -> "Bandcamp"
        else -> site.replaceFirstChar { it.titlecase(Locale.ROOT) }
    }
}
