package dev.download.app

import android.app.NotificationManager
import android.content.Context
import android.content.pm.ServiceInfo
import android.net.ConnectivityManager
import android.os.SystemClock
import android.util.Log
import androidx.work.Constraints
import androidx.work.ExistingWorkPolicy
import androidx.work.ForegroundInfo
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequest
import androidx.work.OutOfQuotaPolicy
import androidx.work.WorkManager
import androidx.work.Worker
import androidx.work.WorkerParameters
import org.json.JSONObject
import java.util.concurrent.locks.ReentrantLock

/**
 * Runs the engine queue. WorkManager persists the request, so queued downloads resume after
 * process death or a reboot (not after a user force-stop, which Android forbids).
 */
class DownloadWorker(ctx: Context, params: WorkerParameters) : Worker(ctx, params) {
    companion object {
        internal const val CHANNEL = StashNotifications.ONGOING_CHANNEL
        private const val NOTIFY_ID = StashNotifications.DOWNLOAD_NOTIFY_ID
        internal val drain = ReentrantLock(true)

        /** The network downloads wait for: any connection, or Wi-Fi (unmetered) only when Settings says so. */
        fun network(ctx: Context): NetworkType =
            if (AppSettings.read(ctx).wifiOnly) NetworkType.UNMETERED else NetworkType.CONNECTED

        fun kick(ctx: Context) {
            val settings = AppSettings.read(ctx)
            val builder = OneTimeWorkRequest.Builder(DownloadWorker::class.java)
                .setConstraints(Constraints.Builder().setRequiredNetworkType(network(ctx)).build())
            // If a worker already owns the queue, schedule a regular follow-up without the
            // compatibility foreground notification that expedited work can show before it runs.
            // With background downloads off, the queue runs as ordinary work, without a foreground service.
            if (!drain.isLocked && settings.background) builder.setExpedited(OutOfQuotaPolicy.RUN_AS_NON_EXPEDITED_WORK_REQUEST)
            val req = builder.build()
            WorkManager.getInstance(ctx).enqueueUniqueWork("queue", ExistingWorkPolicy.APPEND_OR_REPLACE, req)
        }

        fun channel(ctx: Context) = StashNotifications.ensureChannels(ctx)
    }

    private fun info(
        model: OngoingNotificationModel,
        jobIds: LongArray,
        liveJobId: Long?,
    ): ForegroundInfo = ForegroundInfo(
        NOTIFY_ID,
        StashNotifications.buildOngoing(applicationContext, model, jobIds, liveJobId, NOTIFY_ID),
        ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC,
    )

    override fun getForegroundInfo(): ForegroundInfo {
        val model = buildOngoingNotificationModel(
            itemTitle = "Getting ready",
            site = null,
            percent = null,
            doneCount = 0,
            failedCount = 0,
            totalCount = 1,
            paused = false,
            liveRecording = false,
            liveElapsedSec = null,
        )
        return info(model, LongArray(0), null)
    }

    override fun doWork(): Result {
        try {
            drain.lockInterruptibly()
        } catch (_: InterruptedException) {
            Thread.currentThread().interrupt()
            return Result.retry()
        }
        try {
            return if (isStopped) Result.retry() else runQueue()
        } finally {
            drain.unlock()
        }
    }

    private fun runQueue(): Result {
        val ctx = applicationContext
        Core.ensure(ctx)
        if (!Core.ok(Core.hasWork()).getBoolean("work") && Core.ok(Core.ready()).getJSONArray("jobs").length() == 0) {
            return Result.success()
        }
        val nm = ctx.getSystemService(NotificationManager::class.java)
        val settings = AppSettings.read(ctx)
        val feed = CoreJobFeed()
        val initialActiveIds = activeLeafJobs().map { it.getLong("id") }.toMutableSet()
        val liveStartMs = mutableMapOf<Long, Long>()
        var lastShown: OngoingNotificationModel? = null
        var lastNotifyAt = 0L
        var foregroundStarted = false
        val notifyLock = Any()

        fun snapshotStatus(): Pair<OngoingNotificationModel, Pair<LongArray, Long?>>? {
            val all = feed.refresh()
            Feedback.observe(ctx, all)
            all.filter { it.kind != "import" && it.state in setOf("queued", "running", "downloaded") }
                .forEach { initialActiveIds += it.id }
            val tracked = all.filter { it.id in initialActiveIds && it.kind != "playlist" }
            if (tracked.isEmpty()) return null
            val running = tracked.firstOrNull { it.state == "running" }
            val active = tracked.filter { it.state in setOf("queued", "running", "downloaded") }
            val current = running ?: active.firstOrNull() ?: return null
            val currentId = current.id
            val isLive = current.liveRadio && current.bytes > 0
            val liveElapsedSec = if (isLive) {
                val start = liveStartMs.getOrPut(currentId) { SystemClock.elapsedRealtime() }
                ((SystemClock.elapsedRealtime() - start) / 1000L).coerceAtLeast(1L)
            } else null
            val model = mapJobsToOngoingNotification(tracked, paused = false, liveElapsedSec = liveElapsedSec) ?: return null
            val ids = tracked.map { it.id }.toLongArray()
            return model to (ids to currentId.takeIf { isLive })
        }

        fun publishStatus(force: Boolean = false) {
            synchronized(notifyLock) {
                val now = runCatching { snapshotStatus() }.getOrNull() ?: return
                val progress = AppSettings.read(ctx).nprog
                // Progress off: nothing to show unless a foreground service needs its one quiet notification.
                if (!progress && !settings.background) return
                val shown = if (progress) now.first else QUIET_ONGOING
                if (shown == lastShown) return
                val elapsed = SystemClock.elapsedRealtime() - lastNotifyAt
                if (!force && lastNotifyAt > 0L && elapsed < 950L) return
                val notif = StashNotifications.buildOngoing(
                    ctx, now.first, now.second.first, now.second.second, NOTIFY_ID,
                )
                if (!foregroundStarted && settings.background) {
                    foregroundStarted = runCatching {
                        setForegroundAsync(ForegroundInfo(NOTIFY_ID, notif, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)).get()
                    }.isSuccess
                    if (!foregroundStarted) {
                        runCatching { nm.notify(NOTIFY_ID, notif) }
                    }
                } else {
                    runCatching { nm.notify(NOTIFY_ID, notif) }
                }
                lastShown = shown
                lastNotifyAt = SystemClock.elapsedRealtime()
            }
        }

        val initial = runCatching { snapshotStatus() }.getOrNull()
        if (initial != null) {
            publishStatus(force = true)
        } else {
            if (settings.background) foregroundStarted = runCatching { setForegroundAsync(getForegroundInfo()).get() }.isSuccess
        }
        val ticker = Thread {
            try {
                while (true) {
                    Thread.sleep(1000)
                    publishStatus(force = false)
                }
            } catch (_: InterruptedException) {
            }
        }.apply { isDaemon = true; start() }

        // Settings > Downloads at once: that many workers claim queued jobs (the engine gives each a
        // different one). An idle worker waits while others run, since a playlist may still queue items.
        Core.ok(Core.slots(settings.atOnce))
        val workers = (0 until settings.atOnce).map { n ->
            Thread {
                while (!isStopped) {
                    Finalizer.runAll(ctx)
                    publishStatus(force = false)
                    val ran = runCatching { Core.ok(Core.runNext()).let { if (it.isNull("ran")) null else it.getLong("ran") } }
                        .onFailure { Log.w("DownloadWorker", "worker $n", it) }.getOrNull()
                    if (ran != null) continue
                    // Wait only while another worker still runs a job; queued jobs nobody can claim end the loop.
                    val busy = runCatching {
                        Core.ok(Core.jobs()).getJSONArray("jobs").objects().any { it.optString("kind") != "playlist" && it.optString("state") == "running" }
                    }.getOrDefault(false)
                    if (!busy) break
                    try {
                        Thread.sleep(300)
                    } catch (_: InterruptedException) {
                        break
                    }
                }
            }.apply { name = "stash-download-$n"; start() }
        }
        try {
            workers.forEach { it.join() }
            Finalizer.runAll(ctx)
            publishStatus(force = false) // the last items finish here
        } finally {
            ticker.interrupt()
        }

        val allAfter = Core.ok(Core.jobs()).getJSONArray("jobs").objects()
        val trackedAfter = allAfter.filter { it.getLong("id") in initialActiveIds && it.optString("kind") != "playlist" }
        val trackedAfterSnapshots = trackedAfter.map { it.toCoreJobSnapshot() }
        val cm = ctx.getSystemService(ConnectivityManager::class.java)
        val offline = cm?.activeNetwork == null
        val progress = AppSettings.read(ctx).nprog

        if (isStopped) {
            val remaining = trackedAfter.filter { it.optString("state") in setOf("queued", "running", "paused") }
            if (remaining.isNotEmpty()) {
                val first = remaining.first()
                val pausedModel = mapJobsToOngoingNotification(
                    trackedAfterSnapshots,
                    paused = offline || first.optString("state") == "paused",
                )
                if (pausedModel != null && progress) {
                    runCatching {
                        nm.notify(
                            NOTIFY_ID,
                            StashNotifications.buildOngoing(ctx, pausedModel, remaining.map { it.getLong("id") }.toLongArray(), null, NOTIFY_ID),
                        )
                    }
                }
            }
            return Result.retry()
        }

        val stillActive = trackedAfter.filter { it.optString("state") in setOf("queued", "running", "downloaded") }
        val pausedOnly = trackedAfter.filter { it.optString("state") == "paused" }
        if (stillActive.isEmpty() && pausedOnly.isNotEmpty()) {
            val pausedModel = mapJobsToOngoingNotification(trackedAfterSnapshots, paused = true)
            if (pausedModel != null && progress) {
                runCatching {
                    nm.notify(
                        NOTIFY_ID,
                        StashNotifications.buildOngoing(ctx, pausedModel, pausedOnly.map { it.getLong("id") }.toLongArray(), null, NOTIFY_ID),
                    )
                }
            }
        } else if (trackedAfter.isNotEmpty()) {
            runCatching { nm.cancel(NOTIFY_ID) }
            val finished = trackedAfter.filter { it.optString("state") in setOf("done", "failed", "canceled") }
            if (finished.isNotEmpty()) {
                val first = finished.first()
                val elapsed = liveStartMs[first.getLong("id")]?.let { ((SystemClock.elapsedRealtime() - it) / 1000L).coerceAtLeast(1L) }
                StashNotifications.postCompletion(
                    ctx = ctx,
                    done = finished,
                    fallbackTitle = first.str("title") ?: first.str("url") ?: "Download",
                    site = StashNotifications.siteHost(first),
                    liveElapsedSec = elapsed,
                )
            }
        }
        return Result.success()
    }

    private fun activeLeafJobs(): List<JSONObject> = Core.ok(Core.jobs()).getJSONArray("jobs").objects()
        .filter { it.optString("kind") != "import" && it.optString("kind") != "playlist" && it.optString("state") in setOf("queued", "running", "downloaded") }
}

/** Small JSON helpers shared by the UI. */
fun JSONObject.str(key: String): String? = if (isNull(key)) null else optString(key).ifEmpty { null }
