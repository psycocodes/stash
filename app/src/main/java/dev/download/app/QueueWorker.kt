package dev.download.app

import android.app.NotificationManager
import android.content.Context
import android.content.pm.ServiceInfo
import android.net.ConnectivityManager
import android.os.SystemClock
import android.util.Log
import androidx.work.ForegroundInfo
import androidx.work.Worker
import androidx.work.WorkerParameters

/**
 * A worker that drains the engine queue: [AppSettings] "At once" downloads at a time, the one ongoing
 * notification, and the result notifications when it is through. Callers hold [DownloadWorker.drain].
 */
abstract class QueueWorker(ctx: Context, params: WorkerParameters) : Worker(ctx, params) {
    /**
     * Runs until nothing more can be claimed. [also] are jobs to report even if they are already over
     * (imported files). False: stopped with work left, so WorkManager should run it again.
     */
    protected fun drainQueue(
        notifyId: Int,
        foreground: Boolean,
        workName: String? = null,
        defaultSite: String? = null,
        also: Set<Long> = emptySet(),
    ): Boolean {
        val ctx = applicationContext
        val nm = ctx.getSystemService(NotificationManager::class.java)
        val network = ctx.getSystemService(ConnectivityManager::class.java)
        val feed = CoreJobFeed()
        // Top-level downloads this run has seen waiting or running: a playlist is one of them.
        val tracked = also.toMutableSet()
        val liveStartMs = mutableMapOf<Long, Long>()
        var lastShown: OngoingNotificationModel? = null
        var lastNotifyAt = 0L
        var foregroundStarted = false
        val notifyLock = Any()

        fun topLevel(): List<CoreJobSnapshot> {
            val all = feed.refresh()
            Feedback.observe(ctx, all)
            val top = all.filter { it.parent == null }
            top.filter { it.kind != "import" && it.state in ACTIVE }.forEach { tracked += it.id }
            return top.filter { it.id in tracked }
        }

        fun notification(model: OngoingNotificationModel, ids: List<Long>, liveId: Long?) =
            StashNotifications.buildOngoing(ctx, model, ids.toLongArray(), liveId, notifyId, workName)

        fun startForeground(model: OngoingNotificationModel, ids: List<Long>, liveId: Long?) {
            // A late foreground start can be declined once the sharing app leaves the screen: fall back to notify().
            val info = ForegroundInfo(notifyId, notification(model, ids, liveId), ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
            foregroundStarted = runCatching { setForegroundAsync(info).get() }.isSuccess
            if (!foregroundStarted) runCatching { nm.notify(notifyId, info.notification) }
        }

        fun publish(force: Boolean = false) {
            synchronized(notifyLock) {
                val mine = runCatching { topLevel() }.getOrNull() ?: return
                val current = mine.firstOrNull { it.state == "running" } ?: mine.firstOrNull { it.state in ACTIVE } ?: return
                val progress = AppSettings.read(ctx).nprog
                // Progress off: nothing to show unless a foreground service needs its one quiet notification.
                if (!progress && !foreground) return
                val liveId = current.id.takeIf { current.liveRadio && current.bytes > 0 }
                val elapsed = liveId?.let {
                    ((SystemClock.elapsedRealtime() - liveStartMs.getOrPut(it) { SystemClock.elapsedRealtime() }) / 1000L).coerceAtLeast(1L)
                }
                val model = if (progress) {
                    mapJobsToOngoingNotification(mine, defaultSite, paused = false, liveElapsedSec = elapsed) ?: return
                } else QUIET_ONGOING
                if (model == lastShown) return
                if (!force && lastNotifyAt > 0L && SystemClock.elapsedRealtime() - lastNotifyAt < 950L) return
                val ids = mine.map { it.id }
                if (foreground && !foregroundStarted) startForeground(model, ids, liveId)
                else runCatching { nm.notify(notifyId, notification(model, ids, liveId)) }
                lastShown = model
                lastNotifyAt = SystemClock.elapsedRealtime()
            }
        }

        publish(force = true)
        if (foreground && !foregroundStarted) startForeground(QUIET_ONGOING, emptyList(), null)

        var slots = AppSettings.read(ctx).atOnce
        Core.ok(Core.slots(slots))
        val ticker = Thread {
            try {
                while (true) {
                    Thread.sleep(1000)
                    val atOnce = AppSettings.read(ctx).atOnce
                    if (atOnce != slots) {
                        slots = atOnce
                        runCatching { Core.ok(Core.slots(atOnce)) }
                    }
                    publish()
                }
            } catch (_: InterruptedException) {
            }
        }.apply { isDaemon = true; start() }

        // "Wi-Fi only", switched on while downloads run: finish what runs, start nothing on mobile data.
        fun held() = AppSettings.read(ctx).wifiOnly && network.isActiveNetworkMetered

        // Each worker claims queued jobs (the engine gives each a different one). Settings may change
        // while they run, so the most there can be are started and the extra ones wait. An idle worker
        // stays while others run, since a playlist may still queue items.
        val workers = (0 until AppSettings.MAX_AT_ONCE).map { n ->
            Thread {
                while (!isStopped) {
                    val mayClaim = n < AppSettings.read(ctx).atOnce
                    if (mayClaim) {
                        Finalizer.runAll(ctx)
                        publish()
                        val ran = if (held() || runCatching { Finalizer.waitingForFolder(ctx) }.getOrDefault(false)) null else runCatching { Core.ok(Core.runNext()).let { if (it.isNull("ran")) null else it.getLong("ran") } }
                            .onFailure { Log.w("QueueWorker", "worker $n", it) }.getOrNull()
                        if (ran != null) continue
                    }
                    // Queued jobs nobody can claim end the loop; so does a queue with nothing running.
                    if (!anyRunning()) break
                    try {
                        Thread.sleep(if (mayClaim) 300 else 1000)
                    } catch (_: InterruptedException) {
                        break
                    }
                }
            }.apply { name = "stash-download-$n"; start() }
        }
        try {
            workers.forEach { it.join() }
            Finalizer.runAll(ctx)
            publish() // the last items finish here
        } finally {
            ticker.interrupt()
        }

        val after = topLevel()
        val progress = AppSettings.read(ctx).nprog
        val active = after.filter { it.state in ACTIVE }
        val paused = after.filter { it.state == "paused" }
        fun showPaused(jobs: List<CoreJobSnapshot>, waiting: Boolean) {
            val model = mapJobsToOngoingNotification(after, defaultSite, paused = waiting) ?: return
            if (progress) runCatching { nm.notify(notifyId, notification(model, jobs.map { it.id }, null)) }
        }
        if (isStopped) {
            val left = active + paused
            if (left.isNotEmpty()) showPaused(left, waiting = network.activeNetwork == null || left.first().state == "paused")
            return false
        }
        if (active.isEmpty() && paused.isNotEmpty()) showPaused(paused, waiting = true) else runCatching { nm.cancel(notifyId) }
        StashNotifications.postResults(ctx, after.filter { it.state == "done" || it.state == "failed" }.map { it.id })
        // Held back for Wi-Fi: a new run waits for it.
        if (held() && active.isNotEmpty()) DownloadWorker.kick(ctx)
        return true
    }

    private fun anyRunning() = runCatching {
        Core.ok(Core.jobs()).getJSONArray("jobs").objects().any { it.optString("kind") != "playlist" && it.optString("state") == "running" }
    }.getOrDefault(false)

    private companion object {
        val ACTIVE = setOf("queued", "running", "downloaded")
    }
}
