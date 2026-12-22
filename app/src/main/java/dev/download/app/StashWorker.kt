package dev.download.app

import android.app.Notification
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.Uri
import android.os.SystemClock
import androidx.work.ForegroundInfo
import androidx.work.Worker
import androidx.work.WorkerParameters
import org.json.JSONArray
import org.json.JSONObject
import java.util.Locale
import java.util.UUID

/** Continues a share probe after its sheet closes and, when requested, drains its download batch. */
class StashWorker(ctx: Context, params: WorkerParameters) : Worker(ctx, params) {
    private val ctx = applicationContext
    private val requestId = UUID.fromString(inputData.getString(ShareProbe.REQUEST_ID))
    private val workName = "stash:$requestId"
    private val foregroundId = (requestId.hashCode() and 0x1fffffff) + 2
    private val resultId = foregroundId + 0x40000000
    private val liveStartMs = mutableMapOf<Long, Long>()
    @Volatile private var foregroundActive = false

    override fun getForegroundInfo(): ForegroundInfo {
        val host = runCatching { ShareProbe.read(ctx, requestId)?.str("text")?.let(::firstHost) }.getOrNull()
        return ForegroundInfo(
            foregroundId,
            StashNotifications.buildGettingReady(ctx, host, workName, foregroundId),
            ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC,
        )
    }

    override fun doWork(): Result {
        val state = runCatching { ShareProbe.read(ctx, requestId) }.getOrNull() ?: return Result.failure()
        if (state.optBoolean("finished")) return Result.success()
        val stash = state.optBoolean("stash")
        val openReady = Intent(ctx, ShareActivity::class.java).setAction(ShareProbe.READY)
            .putExtra(ShareProbe.REQUEST_ID, requestId.toString())
        val firstHost = state.str("text")?.let(::firstHost)
        var jobId: Long? = null
        var snapshotSite: String? = null
        try {
            Core.ensure(ctx)
            showForeground(
                ForegroundInfo(
                    foregroundId,
                    StashNotifications.buildGettingReady(ctx, firstHost, workName, foregroundId),
                    ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC,
                ),
            )
            val snapshot = state.optJSONObject("snapshot")?.let(::ShareSnapshot)
                ?: ShareProbe.await(ctx, requestId, state.getString("text"))
            if (isStopped) return Result.retry()
            snapshotSite = snapshot.host.takeIf { it.isNotBlank() } ?: snapshot.site.takeIf { it.isNotBlank() }
            state.put("snapshot", snapshot.data)
            state.remove("text")
            ShareProbe.write(ctx, requestId, state)
            if (stash) {
                DownloadWorker.drain.lockInterruptibly()
                try {
                    if (isStopped) return Result.retry()
                    val preset = state.str("formatPreset")?.let { runCatching { LoadingFormatPreset.valueOf(it) }.getOrNull() }
                        ?: LoadingFormatPreset.DEFAULT
                    val settings = applyLoadingFormat(snapshot, preset)
                    val automatic = preset == LoadingFormatPreset.DEFAULT
                    val ids = submit(state, snapshot, settings, automatic)
                    jobId = ids.firstOrNull()
                    val done = runBatch(ids, snapshotSite) ?: return Result.retry()
                    runCatching { ctx.getSystemService(NotificationManager::class.java).cancel(foregroundId) }
                    val liveElapsed = done.singleOrNull()?.let { j ->
                        liveStartMs[j.getLong("id")]?.let { ((SystemClock.elapsedRealtime() - it) / 1000L).coerceAtLeast(1L) }
                    }
                    StashNotifications.postCompletion(
                        ctx = ctx,
                        done = done,
                        fallbackTitle = snapshot.title,
                        site = snapshotSite,
                        notifyId = resultId,
                        liveElapsedSec = liveElapsed,
                    )
                } finally {
                    DownloadWorker.drain.unlock()
                }
            } else {
                val nm = ctx.getSystemService(NotificationManager::class.java)
                runCatching { nm.cancel(foregroundId) }
                runCatching {
                    nm.notify(
                        resultId,
                        StashNotifications.buildReadyToStash(ctx, snapshot, requestId.toString(), openReady, resultId),
                    )
                }
            }
        } catch (e: InterruptedException) {
            Thread.currentThread().interrupt()
            return Result.retry()
        } catch (e: Exception) {
            if (isStopped) return Result.retry()
            val message = e.message ?: "Couldn't open the shared link"
            state.put("error", message)
            runCatching { ShareProbe.write(ctx, requestId, state) }
            postErrorNotification(message, snapshotSite ?: firstHost, if (stash) ShareProbe.queueIntent(ctx, jobId) else openReady)
        }
        if (stash) state.remove("snapshot")
        state.remove("text")
        state.put("finished", true)
        return if (runCatching { ShareProbe.write(ctx, requestId, state) }.isSuccess) Result.success() else Result.retry()
    }

    private fun submit(state: JSONObject, snapshot: ShareSnapshot, settings: ShareSettings, automatic: Boolean): Set<Long> {
        state.optJSONArray("ids")?.let { values -> return (0 until values.length()).map(values::getLong).toSet() }
        // A process kill during native submission may leave jobs without a receipt. The worker
        // can recover those through the queue without silently submitting a duplicate batch.
        if (state.optBoolean("submitting")) {
            DownloadWorker.kick(ctx)
            throw CoreError("Adding items was interrupted. Check the queue before trying again.")
        }
        state.put("submitting", true)
        ShareProbe.write(ctx, requestId, state)
        val ids = ShareProbe.submit(ctx, snapshot, settings, snapshot.selected,
            ShareOutput.read(state.getJSONObject("output")), automatic = automatic)
        state.put("ids", JSONArray(ids)).remove("submitting")
        ShareProbe.write(ctx, requestId, state)
        return ids.toSet()
    }

    private fun runBatch(ids: Set<Long>, defaultSite: String?): List<JSONObject>? {
        val nm = ctx.getSystemService(NotificationManager::class.java)
        val feed = CoreJobFeed()
        var lastStatus: OngoingNotificationModel? = null
        var lastNotifyAt = 0L
        val notifyLock = Any()
        fun status(force: Boolean = false) {
            synchronized(notifyLock) {
                val all = feed.refresh()
                Feedback.observe(ctx, all)
                val jobs = batchJobSnapshots(ids, all)
                if (jobs.none { it.isActive() }) return
                val current = jobs.firstOrNull { it.state == "running" } ?: jobs.firstOrNull { it.isActive() } ?: return
                val currentId = current.id
                val isLive = current.liveRadio && current.bytes > 0
                val liveElapsedSec = if (isLive) {
                    val start = liveStartMs.getOrPut(currentId) { SystemClock.elapsedRealtime() }
                    ((SystemClock.elapsedRealtime() - start) / 1000L).coerceAtLeast(1L)
                } else null
                val model = mapJobsToOngoingNotification(
                    trackedJobs = jobs,
                    defaultSite = defaultSite,
                    paused = false,
                    liveElapsedSec = liveElapsedSec,
                ) ?: return
                val shown = if (AppSettings.read(ctx).nprog) model else QUIET_ONGOING
                if (shown == lastStatus) return
                val nowMs = SystemClock.elapsedRealtime()
                if (!force && lastNotifyAt > 0L && nowMs - lastNotifyAt < 950L) return
                val notif = StashNotifications.buildOngoing(
                    ctx = ctx,
                    model = model,
                    jobIds = jobs.map { it.id }.toLongArray(),
                    liveJobId = currentId.takeIf { isLive },
                    notifyId = foregroundId,
                    workName = workName,
                )
                if (!foregroundActive) {
                    showForeground(ForegroundInfo(foregroundId, notif, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC))
                } else {
                    runCatching { nm.notify(foregroundId, notif) }
                }
                lastStatus = shown
                lastNotifyAt = nowMs
            }
        }
        status(force = true)
        val ticker = Thread {
            try {
                while (!isStopped) {
                    Thread.sleep(1000)
                    if (!Thread.currentThread().isInterrupted) runCatching { status(force = false) }
                }
            } catch (_: InterruptedException) {
            }
        }.apply { isDaemon = true; start() }
        Core.ok(Core.slots(1))
        try {
            while (!isStopped) {
                Finalizer.runAll(ctx)
                status(force = false)
                val jobs = batchJobs(ids)
                if (jobs.none { it.active() }) return jobs
                if (Core.ok(Core.runNext()).isNull("ran")) Thread.sleep(500)
            }
            return null
        } finally {
            ticker.interrupt()
        }
    }

    private fun batchJobSnapshots(ids: Set<Long>, jobs: List<CoreJobSnapshot>): List<CoreJobSnapshot> {
        val children = jobs.groupBy { it.parent }
        fun expand(job: CoreJobSnapshot): List<CoreJobSnapshot> = if (job.kind == "playlist") {
            children[job.id]?.flatMap(::expand).orEmpty()
        } else listOf(job)
        return jobs.filter { it.id in ids }.flatMap(::expand)
    }

    private fun batchJobs(ids: Set<Long>): List<JSONObject> {
        val jobs = Core.ok(Core.jobs()).getJSONArray("jobs").objects()
        val children = jobs.groupBy { it.longOrNull("parent") }
        fun expand(job: JSONObject): List<JSONObject> = if (job.optString("kind") == "playlist") {
            children[job.getLong("id")]?.flatMap(::expand).orEmpty()
        } else listOf(job)
        return jobs.filter { it.getLong("id") in ids }.flatMap(::expand)
    }

    private fun CoreJobSnapshot.isActive() = state in setOf("queued", "running", "downloaded")
    private fun JSONObject.active() = optString("state") in setOf("queued", "running", "downloaded")

    private fun showForeground(info: ForegroundInfo) {
        // A late foreground start can be declined after the sharing app leaves the screen; fall back to notify().
        val started = runCatching { setForegroundAsync(info).get() }.isSuccess
        if (started) {
            foregroundActive = true
        } else {
            runCatching { ctx.getSystemService(NotificationManager::class.java).notify(info.notificationId, info.notification) }
        }
    }

    private fun postErrorNotification(message: String, site: String?, intent: Intent) {
        if (!AppSettings.read(ctx).nfail) return
        StashNotifications.ensureChannels(ctx)
        val open = PendingIntent.getActivity(
            ctx, resultId, intent,
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val notif = Notification.Builder(ctx, StashNotifications.ALERT_CHANNEL)
            .setSmallIcon(R.drawable.ic_notify)
            .setContentTitle("Couldn't stash")
            .setContentText(message)
            .apply { if (!site.isNullOrBlank()) setSubText(site) }
            .setContentIntent(open)
            .setAutoCancel(true)
            .setColorized(false)
            .build()
        runCatching { ctx.getSystemService(NotificationManager::class.java).notify(resultId, notif) }
    }

    private fun firstHost(text: String): String? = extractShareUrls(text).firstOrNull()?.let { url ->
        Uri.parse(url).host?.lowercase(Locale.ROOT)?.removePrefix("www.")?.takeIf(String::isNotBlank)
    }
}
