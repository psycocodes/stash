package dev.stash.app

import android.app.DownloadManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.media.AudioAttributes
import android.os.Bundle
import android.net.Uri
import android.os.Build
import android.provider.DocumentsContract
import androidx.annotation.RequiresApi
import org.json.JSONObject
import java.net.URI
import java.util.Locale
import kotlin.math.roundToInt

internal data class OngoingNotificationModel(
    val title: String,
    val text: String,
    val subText: String?,
    val chipText: String,
    val progress: Int,
    val max: Int,
    val indeterminate: Boolean,
    val doneSegments: Int,
    val failedSegments: Int,
    val pendingSegments: Int,
    val paused: Boolean,
    val liveRecording: Boolean,
)

internal data class ReadyNotificationModel(
    val title: String,
    val text: String,
    val subText: String?,
    val stashLabel: String,
    val chooseLabel: String,
)

/** With "Progress" off, the one unchanging notification a foreground service still has to show. */
internal val QUIET_ONGOING = OngoingNotificationModel(
    title = "stash is working", text = "", subText = null, chipText = "", progress = 0, max = 0, indeterminate = false,
    doneSegments = 0, failedSegments = 0, pendingSegments = 0, paused = false, liveRecording = false,
)

internal fun buildOngoingNotificationModel(
    itemTitle: String,
    site: String?,
    percent: Int?,
    doneCount: Int,
    failedCount: Int,
    totalCount: Int,
    paused: Boolean,
    liveRecording: Boolean,
    liveElapsedSec: Long?,
): OngoingNotificationModel {
    val cleanSite = site?.takeIf { it.isNotBlank() }
    if (liveRecording) {
        val clock = stashDuration(liveElapsedSec ?: 0L) ?: "0:00"
        return OngoingNotificationModel(
            title = "Recording · $clock",
            text = itemTitle,
            subText = cleanSite,
            chipText = clock,
            progress = 0,
            max = 0,
            indeterminate = true,
            doneSegments = 0,
            failedSegments = 0,
            pendingSegments = 0,
            paused = false,
            liveRecording = true,
        )
    }
    if (paused) {
        val detail = when {
            totalCount > 1 -> "$itemTitle · $doneCount of $totalCount"
            percent != null -> "$itemTitle · $percent%"
            else -> itemTitle
        }
        return OngoingNotificationModel(
            title = "Waiting for a connection",
            text = detail,
            subText = cleanSite,
            chipText = "Paused",
            progress = if (totalCount > 1) doneCount + failedCount else (percent ?: 0),
            max = if (totalCount > 1) totalCount else 100,
            indeterminate = totalCount <= 1 && percent == null,
            doneSegments = doneCount,
            failedSegments = failedCount,
            pendingSegments = (totalCount - doneCount - failedCount).coerceAtLeast(0),
            paused = true,
            liveRecording = false,
        )
    }
    if (totalCount > 1) {
        val pending = (totalCount - doneCount - failedCount).coerceAtLeast(0)
        val text = if (failedCount > 0) {
            "$itemTitle · $failedCount couldn't be saved"
        } else {
            itemTitle
        }
        return OngoingNotificationModel(
            title = "Stashing · $doneCount of $totalCount",
            text = text,
            subText = cleanSite,
            chipText = "$doneCount/$totalCount",
            progress = doneCount + failedCount,
            max = totalCount,
            indeterminate = false,
            doneSegments = doneCount,
            failedSegments = failedCount,
            pendingSegments = pending,
            paused = false,
            liveRecording = false,
        )
    }
    val title = if (percent != null) "Stashing · $percent%" else "Stashing"
    return OngoingNotificationModel(
        title = title,
        text = itemTitle,
        subText = cleanSite,
        chipText = percent?.let { "$it%" }.orEmpty(),
        progress = percent ?: 0,
        max = 100,
        indeterminate = percent == null,
        doneSegments = 0,
        failedSegments = 0,
        pendingSegments = 0,
        paused = false,
        liveRecording = false,
    )
}

/** A playlist's counts. */
internal data class Items(val total: Int, val saved: Int, val failed: Int)

internal data class CoreJobSnapshot(
    val id: Long,
    val kind: String,
    val url: String?,
    val state: String,
    val title: String?,
    val site: String?,
    val parent: Long?,
    val progress: Double?,
    val bytes: Long,
    val liveRadio: Boolean,
    val items: Items? = null,
)

internal fun JSONObject.toCoreJobSnapshot(): CoreJobSnapshot = CoreJobSnapshot(
    id = getLong("id"),
    kind = optString("kind"),
    url = str("url"),
    state = optString("state"),
    title = str("title"),
    site = str("site"),
    parent = longOrNull("parent"),
    progress = if (isNull("progress")) null else optDouble("progress", Double.NaN).takeIf { !it.isNaN() },
    bytes = optLong("bytes", 0L),
    liveRadio = optBoolean("live_radio"),
    items = optJSONObject("items")?.let { Items(it.optInt("total"), it.optInt("saved"), it.optInt("failed")) },
)

internal fun extractJobPercent(progress: Double?): Int? {
    if (progress == null || progress.isNaN() || progress < 0.0) return null
    return (progress * 100.0).roundToInt().coerceIn(0, 100)
}

internal fun siteHostForUrlAndSite(url: String?, site: String?): String? {
    url?.let { raw ->
        val h = runCatching { URI(raw).host }.getOrNull()?.lowercase(Locale.ROOT)?.removePrefix("www.")
        if (!h.isNullOrBlank()) return h
    }
    return site?.takeIf { it.isNotBlank() }?.let { ShareProbe.siteLabel(it) }
}

internal fun siteHostForJob(job: JSONObject): String? = siteHostForUrlAndSite(job.str("url"), job.str("site"))

internal fun mapJobsToOngoingNotification(
    trackedJobs: List<CoreJobSnapshot>,
    defaultSite: String? = null,
    paused: Boolean = false,
    liveElapsedSec: Long? = null,
    fallbackTitle: String = "Download",
): OngoingNotificationModel? {
    if (trackedJobs.isEmpty()) return null
    val running = trackedJobs.firstOrNull { it.state == "running" }
    val active = trackedJobs.filter { it.state in setOf("queued", "running", "downloaded") }
    val current = running ?: active.firstOrNull() ?: trackedJobs.firstOrNull() ?: return null
    val isLive = current.liveRadio && current.bytes > 0L
    val playlist = trackedJobs.singleOrNull()?.items?.takeIf { it.total > 0 }
    val doneCount = playlist?.saved ?: trackedJobs.count { it.state == "done" }
    val failedCount = playlist?.failed ?: trackedJobs.count { it.state == "failed" }
    val pct = extractJobPercent(current.progress)
    return buildOngoingNotificationModel(
        itemTitle = current.title ?: current.url ?: fallbackTitle,
        site = siteHostForUrlAndSite(current.url, current.site) ?: defaultSite,
        percent = pct,
        doneCount = doneCount,
        failedCount = failedCount,
        totalCount = playlist?.total ?: trackedJobs.size,
        paused = paused,
        liveRecording = isLive,
        liveElapsedSec = liveElapsedSec,
    )
}

/** Tracks live job state incrementally via `Core.changes(since)` (falls back to full snapshot when requested). */
internal class CoreJobFeed {
    private var rev = 0L
    private val jobs = LinkedHashMap<Long, CoreJobSnapshot>()

    fun refresh(): List<CoreJobSnapshot> {
        val delta = Core.ok(Core.changes(rev))
        val nextRev = delta.optLong("rev", rev)
        val full = delta.optBoolean("full", true)
        val removed = buildList {
            delta.optJSONArray("removed")?.let { arr ->
                for (i in 0 until arr.length()) add(arr.getLong(i))
            }
        }
        val changed = delta.optJSONArray("jobs")?.objects()?.map { it.toCoreJobSnapshot() }.orEmpty()
        return applyDelta(nextRev, full, changed, removed)
    }

    internal fun applyDelta(
        nextRev: Long,
        full: Boolean,
        changed: List<CoreJobSnapshot>,
        removed: List<Long> = emptyList(),
    ): List<CoreJobSnapshot> {
        rev = nextRev
        if (full) {
            jobs.clear()
        } else {
            removed.forEach { jobs.remove(it) }
        }
        changed.forEach { jobs[it.id] = it }
        return jobs.values.toList()
    }
}

/** A top-level download that has ended, as the result notifications see it. */
internal data class Finished(
    val id: Long,
    val title: String,
    /** The folder the file went to, by name. */
    val folder: String,
    val items: Items?,
    val failed: Boolean,
    val errorCode: String?,
    /** A GIF post whose video this phone could not decode: the MP4 was saved. */
    val mp4Only: Boolean = false,
) {
    /** Needs the person: it failed, or some of a playlist's items did. */
    val stuck get() = failed || (items?.failed ?: 0) > 0

    val retryable get() = (items?.failed ?: 0) > 0 || errorCode in setOf(null, "refused", "bot_check", "network", "disk_full", "internal")
}

internal data class ResultMessage(val title: String, val text: String)

/** docs/UX-GUIDE.md 2, "Messages". */
internal fun finishedMessage(saved: List<Finished>): ResultMessage {
    val first = saved.first()
    val note = if (saved.any { it.mp4Only }) ". No GIF on this phone, kept the MP4" else ""
    if (saved.size > 1) return ResultMessage("${saved.size} saved", "${first.title} and ${saved.size - 1} more$note")
    val items = first.items
    val text = if (items != null) "${items.saved} saved to ${first.folder}" else "Saved to ${first.folder}"
    return ResultMessage(first.title, text + note)
}

internal fun needsMessage(stuck: List<Finished>): ResultMessage {
    val first = stuck.first()
    if (stuck.size > 1) return ResultMessage("${stuck.size} need you", "")
    val items = first.items
    return ResultMessage(first.title, when {
        items == null || items.total == 0 -> errorLine(first.errorCode)
        items.saved == 0 -> "None of the ${items.total} could be saved"
        else -> "${items.saved} of ${items.total} saved, ${items.failed} failed"
    })
}

/** The Queue's row line for an `error_code` (docs/UX-GUIDE.md 7). */
internal fun errorLine(code: String?): String = when (code) {
    "refused" -> "The site refused it"
    "bot_check" -> "YouTube wants a sign-in check"
    "removed" -> "No longer on the site"
    "sign_in" -> "Needs an account"
    "region" -> "Not available in your country"
    "network" -> "No connection"
    "disk_full" -> "Not enough space"
    "folder_lost" -> "Can't open the folder"
    "unsupported" -> "Not supported"
    "empty" -> "Nothing to save in this playlist"
    else -> "Something went wrong"
}

internal fun buildReadyNotificationModel(snapshot: ShareSnapshot): ReadyNotificationModel {
    val dur = stashDuration(snapshot.duration)
    val text = listOfNotNull(snapshot.title.takeIf { it.isNotBlank() }, dur).joinToString(" · ")
    val label = stashActionLabel(
        kind = snapshot.kind,
        allKinds = snapshot.rows.map { it.mediaKind },
        selectedKinds = snapshot.selected.sorted().mapNotNull { snapshot.rows.getOrNull(it)?.mediaKind },
        selectedCount = snapshot.selected.size,
        hasAttachments = false,
        isGif = snapshot.isGif,
    )
    return ReadyNotificationModel(
        title = "Ready to stash",
        text = text,
        subText = snapshot.host.takeIf { it.isNotBlank() } ?: snapshot.site.takeIf { it.isNotBlank() },
        stashLabel = label,
        chooseLabel = "Choose",
    )
}

internal data class SegmentSpec(val length: Int, val color: Int)

internal fun buildPlaylistSegmentSpecs(done: Int, failed: Int, pending: Int): List<SegmentSpec> {
    val accent = 0xFFF2F2F0.toInt()
    val error = 0xFFF2766B.toInt()
    val track = 0xFF3A3A3C.toInt()
    val total = done + failed + pending
    if (total <= 0) return emptyList()
    if (total <= 40) {
        return buildList {
            repeat(done) { add(SegmentSpec(1, accent)) }
            repeat(failed) { add(SegmentSpec(1, error)) }
            repeat(pending) { add(SegmentSpec(1, track)) }
        }
    }
    return buildList {
        if (done > 0) add(SegmentSpec(done, accent))
        if (failed > 0) add(SegmentSpec(failed, error))
        if (pending > 0) add(SegmentSpec(pending, track))
    }
}

internal object StashNotifications {
    const val ONGOING_CHANNEL = "downloads"
    const val FINISHED_CHANNEL = "finished"
    const val NEEDS_CHANNEL = "needs_you"
    const val DOWNLOAD_NOTIFY_ID = 1
    const val FINISHED_ID = 101
    const val NEEDS_ID = 102
    /** The job ids a result notification stands for, so the next one can add to it. */
    private const val EXTRA_SHOWN = "stash.ids"

    fun ensureChannels(ctx: Context) {
        val nm = ctx.getSystemService(NotificationManager::class.java)
        nm.createNotificationChannel(
            NotificationChannel(ONGOING_CHANNEL, "Stashing", NotificationManager.IMPORTANCE_LOW).apply {
                setShowBadge(false)
            },
        )
        // A channel's sound cannot change once made, hence new ids when the sounds arrived.
        nm.deleteNotificationChannel("download_alerts")
        for ((id, name, sound) in listOf(Triple(FINISHED_CHANNEL, "Finished", "done"), Triple(NEEDS_CHANNEL, "Needs you", "fail"))) {
            nm.createNotificationChannel(
                NotificationChannel(id, name, NotificationManager.IMPORTANCE_DEFAULT).apply {
                    setSound(
                        Uri.parse("android.resource://${ctx.packageName}/raw/$sound"),
                        AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_NOTIFICATION)
                            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build(),
                    )
                },
            )
        }
    }

    /** No sound while a stash screen is in front, which plays its own, or with Sounds off. */
    fun quiet(ctx: Context): Boolean = Feedback.onScreen || !AppSettings.read(ctx).sounds

    /** Silences one notification: a group that only its (never posted) summary may sound for. */
    fun Notification.Builder.quietIf(quiet: Boolean, group: String): Notification.Builder = apply {
        if (quiet) setGroup("quiet-$group").setGroupAlertBehavior(Notification.GROUP_ALERT_SUMMARY)
    }

    fun buildGettingReady(ctx: Context, host: String?, workName: String, notifyId: Int): Notification {
        ensureChannels(ctx)
        val cancelIntent = Intent(ctx, StashNotificationReceiver::class.java)
            .setAction(StashNotificationReceiver.ACTION_CANCEL)
            .putExtra(StashNotificationReceiver.EXTRA_WORK_NAME, workName)
            .putExtra(StashNotificationReceiver.EXTRA_NOTIFY_ID, notifyId)
        val cancelPi = PendingIntent.getBroadcast(
            ctx, notifyId * 10 + 1, cancelIntent,
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val openPi = PendingIntent.getActivity(
            ctx, notifyId * 10, ShareProbe.queueIntent(ctx),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val text = if (!host.isNullOrBlank()) "$host · reading the link" else "Reading the link"
        return Notification.Builder(ctx, ONGOING_CHANNEL)
            .setSmallIcon(R.drawable.ic_notify)
            .setContentTitle("Getting it ready")
            .setContentText(text)
            .apply { if (!host.isNullOrBlank()) setSubText(host) }
            .setContentIntent(openPi)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setColorized(false)
            .setProgress(0, 0, true)
            .addAction(Notification.Action.Builder(null, "Cancel", cancelPi).build())
            .apply {
                if (Build.VERSION.SDK_INT >= 31) setForegroundServiceBehavior(Notification.FOREGROUND_SERVICE_IMMEDIATE)
            }
            .build()
    }

    fun buildReadyToStash(
        ctx: Context,
        snapshot: ShareSnapshot,
        requestId: String,
        openReadyIntent: Intent,
        notifyId: Int,
    ): Notification {
        ensureChannels(ctx)
        val model = buildReadyNotificationModel(snapshot)
        val choosePi = PendingIntent.getActivity(
            ctx, notifyId * 10 + 2, openReadyIntent,
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val stashPi = if (Store.needsShareFolder(ctx)) {
            choosePi
        } else {
            val stashIntent = Intent(ctx, StashNotificationReceiver::class.java)
                .setAction(StashNotificationReceiver.ACTION_STASH_READY)
                .putExtra(ShareProbe.REQUEST_ID, requestId)
                .putExtra(StashNotificationReceiver.EXTRA_NOTIFY_ID, notifyId)
            PendingIntent.getBroadcast(
                ctx, notifyId * 10 + 3, stashIntent,
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
        }
        return Notification.Builder(ctx, FINISHED_CHANNEL)
            .quietIf(true, "ready") // only finished and stuck downloads make a sound
            .setSmallIcon(R.drawable.ic_notify)
            .setContentTitle(model.title)
            .setContentText(model.text)
            .apply { model.subText?.let(::setSubText) }
            .setContentIntent(choosePi)
            .setAutoCancel(true)
            .setColorized(false)
            .addAction(Notification.Action.Builder(null, model.stashLabel, stashPi).build())
            .addAction(Notification.Action.Builder(null, model.chooseLabel, choosePi).build())
            .build()
    }

    fun buildOngoing(
        ctx: Context,
        model: OngoingNotificationModel,
        jobIds: LongArray,
        liveJobId: Long?,
        notifyId: Int,
        workName: String? = null,
    ): Notification {
        ensureChannels(ctx)
        val quiet = !AppSettings.read(ctx).nprog
        val openPi = PendingIntent.getActivity(
            ctx, notifyId * 10, ShareProbe.queueIntent(ctx, jobIds.firstOrNull().takeUnless { quiet }),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        if (quiet) {
            return Notification.Builder(ctx, ONGOING_CHANNEL)
                .setSmallIcon(R.drawable.ic_notify)
                .setContentTitle(QUIET_ONGOING.title)
                .setContentIntent(openPi)
                .setOngoing(true)
                .setOnlyAlertOnce(true)
                .build()
        }
        val builder = Notification.Builder(ctx, ONGOING_CHANNEL)
            .setSmallIcon(R.drawable.ic_notify)
            .setContentTitle(model.title)
            .setContentText(model.text)
            .apply { model.subText?.let(::setSubText) }
            .setContentIntent(openPi)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setColorized(false)
            .apply { if (!model.liveRecording) setCategory(Notification.CATEGORY_PROGRESS) }

        if (model.liveRecording && liveJobId != null) {
            val stopIntent = Intent(ctx, StashNotificationReceiver::class.java)
                .setAction(StashNotificationReceiver.ACTION_STOP_LIVE)
                .putExtra(StashNotificationReceiver.EXTRA_JOB_ID, liveJobId)
                .putExtra(StashNotificationReceiver.EXTRA_NOTIFY_ID, notifyId)
            val stopPi = PendingIntent.getBroadcast(
                ctx, notifyId * 10 + 4, stopIntent,
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
            builder.addAction(Notification.Action.Builder(null, "Stop and save", stopPi).build())
        } else {
            val toggleAction = if (model.paused) StashNotificationReceiver.ACTION_RESUME else StashNotificationReceiver.ACTION_PAUSE
            val toggleLabel = if (model.paused) "Resume" else "Pause"
            val toggleIntent = Intent(ctx, StashNotificationReceiver::class.java)
                .setAction(toggleAction)
                .putExtra(StashNotificationReceiver.EXTRA_JOB_IDS, jobIds)
                .putExtra(StashNotificationReceiver.EXTRA_NOTIFY_ID, notifyId)
            val togglePi = PendingIntent.getBroadcast(
                ctx, notifyId * 10 + 5, toggleIntent,
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
            val cancelIntent = Intent(ctx, StashNotificationReceiver::class.java)
                .setAction(StashNotificationReceiver.ACTION_CANCEL)
                .putExtra(StashNotificationReceiver.EXTRA_JOB_IDS, jobIds)
                .putExtra(StashNotificationReceiver.EXTRA_NOTIFY_ID, notifyId)
                .apply { if (workName != null) putExtra(StashNotificationReceiver.EXTRA_WORK_NAME, workName) }
            val cancelPi = PendingIntent.getBroadcast(
                ctx, notifyId * 10 + 6, cancelIntent,
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
            builder.addAction(Notification.Action.Builder(null, toggleLabel, togglePi).build())
            builder.addAction(Notification.Action.Builder(null, "Cancel", cancelPi).build())
        }

        if (Build.VERSION.SDK_INT >= 36) {
            applyApi36LiveUpdate(builder, model)
        } else if (!model.liveRecording) {
            builder.setProgress(model.max, model.progress, model.indeterminate)
        }
        if (Build.VERSION.SDK_INT >= 31) {
            builder.setForegroundServiceBehavior(Notification.FOREGROUND_SERVICE_IMMEDIATE)
        }
        return builder.build()
    }

    @RequiresApi(36)
    private fun applyApi36LiveUpdate(builder: Notification.Builder, model: OngoingNotificationModel) {
        builder.setRequestPromotedOngoing(true)
        if (model.chipText.isNotEmpty()) builder.setShortCriticalText(model.chipText)
        val segTotal = model.doneSegments + model.failedSegments + model.pendingSegments
        if (segTotal > 1) {
            val specs = buildPlaylistSegmentSpecs(model.doneSegments, model.failedSegments, model.pendingSegments)
            val style = Notification.ProgressStyle()
                .setStyledByProgress(false)
                .setProgress(model.doneSegments + model.failedSegments)
                .setProgressSegments(specs.map { Notification.ProgressStyle.Segment(it.length).setColor(it.color) })
            builder.setStyle(style)
        } else if (!model.liveRecording) {
            builder.setProgress(model.max, model.progress, model.indeterminate)
        }
    }

    /**
     * Tell about the top-level downloads in [ids] that have just ended: one notification for what was
     * saved and one for what needs the person, each adding to what it already shows.
     */
    fun postResults(ctx: Context, ids: Collection<Long>) {
        if (ids.isEmpty()) return
        ensureChannels(ctx)
        val settings = AppSettings.read(ctx)
        val nm = ctx.getSystemService(NotificationManager::class.java)
        val jobs = Core.ok(Core.jobs()).getJSONArray("jobs").objects()
        val byId = jobs.associateBy { it.getLong("id") }
        val fresh = ids.mapNotNull { byId[it]?.let { job -> ended(ctx, job, jobs) } }
        val silent = quiet(ctx)
        for (needs in listOf(false, true)) {
            val notifyId = if (needs) NEEDS_ID else FINISHED_ID
            if (!(if (needs) settings.nfail else settings.ndone)) continue
            val shown = nm.activeNotifications.firstOrNull { it.id == notifyId }?.notification?.extras?.getLongArray(EXTRA_SHOWN)
            val added = fresh.filter { it.first.stuck == needs }
            val kept = shown?.toList().orEmpty()
                .filter { id -> added.none { it.first.id == id } }
                .mapNotNull { byId[it]?.let { job -> ended(ctx, job, jobs) } }
                .filter { it.first.stuck == needs }
            // Nothing new of this kind: only drop what no longer belongs (a retry that then saved).
            if (added.isEmpty() && (shown == null || kept.size == shown.size)) continue
            val all = kept + added
            if (all.isEmpty()) {
                nm.cancel(notifyId)
                continue
            }
            // One event, one sound: what needs the person wins over what was saved.
            val alert = !silent && added.any { !Feedback.wasHeard(it.first.id) } &&
                (needs || !settings.nfail || fresh.none { it.first.stuck })
            runCatching { nm.notify(notifyId, buildResult(ctx, needs, all, notifyId, alert)) }
        }
    }

    private fun ended(ctx: Context, job: JSONObject, jobs: List<JSONObject>): Pair<Finished, Uri?>? {
        val state = job.optString("state")
        if (state != "done" && state != "failed") return null
        val id = job.getLong("id")
        val items = job.optJSONObject("items")?.let { Items(it.optInt("total"), it.optInt("saved"), it.optInt("failed")) }
        val saved = if (items == null) job else jobs.firstOrNull { it.longOrNull("parent") == id && it.optString("state") == "done" }
        val uri = saved?.optJSONArray("results")?.optString(0)?.takeIf { it.isNotBlank() }?.let(Uri::parse)
        val rel = uri?.let { runCatching { Vault.relOf(ctx, it.toString()) }.getOrNull() }
        val folder = (rel?.substringBeforeLast('/', "") ?: job.str("folder").orEmpty()).substringAfterLast('/')
            .ifEmpty { Store.folderName(ctx) ?: Vault.activeFolder(ctx) }
        val title = job.str("title")
            ?: uri?.let { runCatching { Saf.name(ctx.contentResolver, it) }.getOrNull() }
            ?: job.str("url") ?: "Download"
        val mp4Only = Store.keptMp4(ctx, id) || jobs.any { it.longOrNull("parent") == id && Store.keptMp4(ctx, it.getLong("id")) }
        return Finished(id, title, folder, items, state == "failed", job.str("error_code"), mp4Only) to uri
    }

    private fun buildResult(ctx: Context, needs: Boolean, all: List<Pair<Finished, Uri?>>, notifyId: Int, alert: Boolean): Notification {
        val list = all.map { it.first }
        val (first, uri) = all.first()
        val message = if (needs) needsMessage(list) else finishedMessage(list)
        fun activity(code: Int, intent: Intent) = PendingIntent.getActivity(
            ctx, notifyId * 10 + code, intent, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        // A file opens itself; a playlist its page; several failures the Queue at Needs you.
        val body = when {
            needs && list.size > 1 -> ShareProbe.queueIntent(ctx).putExtra(HostActivity.EXTRA_SECTION, "needs")
            needs || first.items != null -> ShareProbe.queueIntent(ctx, first.id)
            else -> openResultIntent(ctx, uri, first.id)
        }
        val builder = Notification.Builder(ctx, if (needs) NEEDS_CHANNEL else FINISHED_CHANNEL)
            .quietIf(!alert, if (needs) "needs" else "done")
            .setSmallIcon(R.drawable.ic_notify)
            .setContentTitle(message.title)
            .setContentText(message.text.ifEmpty { null })
            .setContentIntent(activity(1, body))
            .setAutoCancel(true)
            .setColorized(false)
            .addExtras(Bundle().apply { putLongArray(EXTRA_SHOWN, list.map { it.id }.toLongArray()) })

        fun action(label: String, intent: PendingIntent) = builder.addAction(Notification.Action.Builder(null, label, intent).build())
        if (needs) {
            val retry = list.filter { it.retryable }.map { it.id }.toLongArray()
            if (retry.isNotEmpty()) {
                val intent = Intent(ctx, StashNotificationReceiver::class.java)
                    .setAction(StashNotificationReceiver.ACTION_RETRY)
                    .putExtra(StashNotificationReceiver.EXTRA_JOB_IDS, retry)
                    .putExtra(StashNotificationReceiver.EXTRA_NOTIFY_ID, notifyId)
                action("Retry", PendingIntent.getBroadcast(
                    ctx, notifyId * 10 + 2, intent, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
                ))
            } else if (list.size == 1 && first.errorCode == "folder_lost") {
                action("Choose folder", activity(1, body))
            }
        } else if (list.size == 1 && first.items == null && uri != null) {
            action("Open", activity(1, body))
            action("Show in folder", activity(3, showInFolderIntent(ctx, Store.folder(ctx))))
        }
        return builder.build()
    }

    fun siteHost(job: JSONObject): String? = siteHostForJob(job)

    private fun openResultIntent(ctx: Context, uri: Uri?, jobId: Long?): Intent {
        if (uri != null) {
            val mime = runCatching { ctx.contentResolver.getType(uri) }.getOrNull()
            val name = Viewers.name(ctx, uri)
            if (Viewers.kind(mime, name) != null) {
                return Intent(ctx, ViewerActivity::class.java)
                    .setDataAndType(uri, mime)
                    .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            return Intent(Intent.ACTION_VIEW)
                .setDataAndType(uri, mime ?: "*/*")
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        return ShareProbe.queueIntent(ctx, jobId)
    }

    private fun showInFolderIntent(ctx: Context, tree: Uri?): Intent {
        if (tree != null) {
            val dirIntent = Intent(Intent.ACTION_VIEW)
                .setDataAndType(Saf.root(tree), DocumentsContract.Document.MIME_TYPE_DIR)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            if (dirIntent.resolveActivity(ctx.packageManager) != null) return dirIntent
        }
        val downloads = Intent(DownloadManager.ACTION_VIEW_DOWNLOADS)
        if (downloads.resolveActivity(ctx.packageManager) != null) return downloads
        return ShareProbe.queueIntent(ctx)
    }
}
