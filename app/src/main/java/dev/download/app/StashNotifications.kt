package dev.download.app

import android.app.DownloadManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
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

internal data class CompletionNotificationModel(
    val title: String,
    val text: String,
    val subText: String?,
    val failedCount: Int,
    val savedCount: Int,
    val totalCount: Int,
    val isFailure: Boolean,
    val primaryAction: String,
    val secondaryAction: String?,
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
    val doneCount = trackedJobs.count { it.state == "done" }
    val failedCount = trackedJobs.count { it.state == "failed" }
    val pct = extractJobPercent(current.progress)
    return buildOngoingNotificationModel(
        itemTitle = current.title ?: current.url ?: fallbackTitle,
        site = siteHostForUrlAndSite(current.url, current.site) ?: defaultSite,
        percent = pct,
        doneCount = doneCount,
        failedCount = failedCount,
        totalCount = trackedJobs.size,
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

internal fun buildCompletionNotificationModel(
    savedCount: Int,
    failedCount: Int,
    totalCount: Int,
    displayTitle: String,
    errorReason: String?,
    site: String?,
    liveElapsedSec: Long? = null,
): CompletionNotificationModel {
    val cleanSite = site?.takeIf { it.isNotBlank() }
    if (savedCount == 0) {
        return CompletionNotificationModel(
            title = "Couldn't stash",
            text = errorReason?.takeIf { it.isNotBlank() } ?: "Download failed",
            subText = cleanSite,
            failedCount = failedCount.coerceAtLeast(1),
            savedCount = 0,
            totalCount = totalCount.coerceAtLeast(1),
            isFailure = true,
            primaryAction = "Retry",
            secondaryAction = null,
        )
    }
    if (failedCount > 0 && totalCount > 1) {
        return CompletionNotificationModel(
            title = "Stashed $savedCount of $totalCount",
            text = "$failedCount couldn't be saved",
            subText = cleanSite,
            failedCount = failedCount,
            savedCount = savedCount,
            totalCount = totalCount,
            isFailure = false,
            primaryAction = "Retry $failedCount",
            secondaryAction = "Open",
        )
    }
    val title = if (liveElapsedSec != null) {
        "Saved · ${liveElapsedSec.coerceAtLeast(1L)} s"
    } else {
        "Stashed"
    }
    return CompletionNotificationModel(
        title = title,
        text = displayTitle,
        subText = cleanSite,
        failedCount = 0,
        savedCount = savedCount,
        totalCount = totalCount.coerceAtLeast(1),
        isFailure = false,
        primaryAction = "Open",
        secondaryAction = "Show in folder",
    )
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
    const val ALERT_CHANNEL = "download_alerts"
    const val DOWNLOAD_NOTIFY_ID = 1
    const val DOWNLOAD_RESULT_ID = 101

    fun ensureChannels(ctx: Context) {
        val nm = ctx.getSystemService(NotificationManager::class.java)
        nm.createNotificationChannel(
            NotificationChannel(ONGOING_CHANNEL, "Stashing", NotificationManager.IMPORTANCE_LOW).apply {
                setShowBadge(false)
            },
        )
        nm.createNotificationChannel(
            NotificationChannel(ALERT_CHANNEL, "Finished & ready", NotificationManager.IMPORTANCE_HIGH),
        )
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
        return Notification.Builder(ctx, ALERT_CHANNEL)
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

    fun postCompletion(
        ctx: Context,
        done: List<JSONObject>,
        fallbackTitle: String,
        site: String?,
        notifyId: Int = DOWNLOAD_RESULT_ID,
        liveElapsedSec: Long? = null,
    ) {
        if (done.isEmpty()) return
        ensureChannels(ctx)
        val saved = done.filter { it.optString("state") == "done" }
        val failed = done.filter { it.optString("state") == "failed" }
        val canceled = done.filter { it.optString("state") == "canceled" }
        if (saved.isEmpty() && failed.isEmpty() && canceled.isNotEmpty()) return
        val settings = AppSettings.read(ctx)
        if (if (failed.isEmpty()) !settings.ndone else !settings.nfail) return

        val firstSavedUri = saved.singleOrNull()?.optJSONArray("results")?.optString(0)?.takeIf { it.isNotBlank() }?.let(Uri::parse)
        val displayTitle = firstSavedUri?.let { runCatching { Saf.name(ctx.contentResolver, it) }.getOrNull() }
            ?: saved.firstOrNull()?.str("title")
            ?: done.firstOrNull()?.str("title")
            ?: fallbackTitle
        val error = failed.firstNotNullOfOrNull { it.str("error") }
        val model = buildCompletionNotificationModel(
            savedCount = saved.size,
            failedCount = failed.size,
            totalCount = done.size,
            displayTitle = displayTitle,
            errorReason = error,
            site = site,
            liveElapsedSec = liveElapsedSec.takeIf { saved.size == 1 && done.singleOrNull()?.optBoolean("live_radio") == true },
        )

        val focusId = (saved.firstOrNull() ?: failed.firstOrNull() ?: done.first()).optLong("id", -1L).takeIf { it > 0 }
        val openIntent = openResultIntent(ctx, firstSavedUri, focusId)
        val openPi = PendingIntent.getActivity(
            ctx, notifyId * 10 + 1, openIntent,
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )

        val builder = Notification.Builder(ctx, ALERT_CHANNEL)
            .setSmallIcon(R.drawable.ic_notify)
            .setContentTitle(model.title)
            .setContentText(model.text)
            .apply { model.subText?.let(::setSubText) }
            .setContentIntent(openPi)
            .setAutoCancel(true)
            .setColorized(false)

        if (model.isFailure) {
            val failedIds = failed.map { it.getLong("id") }.toLongArray()
            val retryIntent = Intent(ctx, StashNotificationReceiver::class.java)
                .setAction(StashNotificationReceiver.ACTION_RETRY)
                .putExtra(StashNotificationReceiver.EXTRA_JOB_IDS, failedIds)
                .putExtra(StashNotificationReceiver.EXTRA_NOTIFY_ID, notifyId)
            val retryPi = PendingIntent.getBroadcast(
                ctx, notifyId * 10 + 2, retryIntent,
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
            builder.addAction(Notification.Action.Builder(null, model.primaryAction, retryPi).build())
        } else if (model.failedCount > 0) {
            val failedIds = failed.map { it.getLong("id") }.toLongArray()
            val retryIntent = Intent(ctx, StashNotificationReceiver::class.java)
                .setAction(StashNotificationReceiver.ACTION_RETRY)
                .putExtra(StashNotificationReceiver.EXTRA_JOB_IDS, failedIds)
                .putExtra(StashNotificationReceiver.EXTRA_NOTIFY_ID, notifyId)
            val retryPi = PendingIntent.getBroadcast(
                ctx, notifyId * 10 + 2, retryIntent,
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
            builder.addAction(Notification.Action.Builder(null, model.primaryAction, retryPi).build())
            builder.addAction(Notification.Action.Builder(null, model.secondaryAction ?: "Open", openPi).build())
        } else {
            val folderIntent = showInFolderIntent(ctx, Store.folder(ctx))
            val folderPi = PendingIntent.getActivity(
                ctx, notifyId * 10 + 3, folderIntent,
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
            builder.addAction(Notification.Action.Builder(null, model.primaryAction, openPi).build())
            builder.addAction(Notification.Action.Builder(null, model.secondaryAction ?: "Show in folder", folderPi).build())
        }

        runCatching {
            ctx.getSystemService(NotificationManager::class.java).notify(notifyId, builder.build())
        }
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
