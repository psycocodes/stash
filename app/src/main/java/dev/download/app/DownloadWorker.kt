package dev.download.app

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.pm.ServiceInfo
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
        internal const val CHANNEL = "downloads"
        private const val NOTIFY_ID = 1
        internal val drain = ReentrantLock(true)

        fun kick(ctx: Context) {
            val builder = OneTimeWorkRequest.Builder(DownloadWorker::class.java)
                .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
            // If a worker already owns the queue, schedule a regular follow-up without the
            // compatibility foreground notification that expedited work can show before it runs.
            if (!drain.isLocked) builder.setExpedited(OutOfQuotaPolicy.RUN_AS_NON_EXPEDITED_WORK_REQUEST)
            val req = builder.build()
            WorkManager.getInstance(ctx).enqueueUniqueWork("queue", ExistingWorkPolicy.APPEND_OR_REPLACE, req)
        }

        fun channel(ctx: Context) {
            val nm = ctx.getSystemService(NotificationManager::class.java)
            nm.createNotificationChannel(NotificationChannel(CHANNEL, "Downloads", NotificationManager.IMPORTANCE_LOW))
        }
    }

    private fun notification(text: String, progress: Int?): Notification {
        channel(applicationContext)
        val open = PendingIntent.getActivity(
            applicationContext, 0, ShareProbe.queueIntent(applicationContext),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        return Notification.Builder(applicationContext, CHANNEL)
            .setSmallIcon(R.drawable.ic_notify)
            .setContentTitle("Downloading")
            .setContentText(text)
            .setContentIntent(open)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .apply { if (progress != null) setProgress(100, progress, false) else setProgress(0, 0, true) }
            .build()
    }

    private fun info(text: String, progress: Int?) =
        ForegroundInfo(NOTIFY_ID, notification(text, progress), ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)

    override fun getForegroundInfo(): ForegroundInfo = info("Preparing", null)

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
        Core.ensure(applicationContext)
        if (!Core.ok(Core.hasWork()).getBoolean("work") && Core.ok(Core.ready()).getJSONArray("jobs").length() == 0) {
            return Result.success()
        }
        // Background starts can be refused (Android 12+); the work still runs, just without the notification.
        runCatching { setForegroundAsync(info("Preparing", null)).get() }
        val ticker = Thread {
            // At most one update a second, and only when the text or percentage changed: every
            // notification update wakes the system UI.
            var shown: Pair<String, Int?>? = null
            try {
                while (true) {
                    Thread.sleep(1000)
                    val now = runCatching { status() }.getOrNull() // an exception on this bare thread would kill the app
                    if (now != null && now != shown) {
                        runCatching { setForegroundAsync(info(now.first, now.second)) }
                        shown = now
                    }
                }
            } catch (_: InterruptedException) {
            }
        }.apply { isDaemon = true; start() }
        try {
            while (!isStopped) {
                Finalizer.runAll(applicationContext)
                if (Core.ok(Core.runNext()).isNull("ran")) break
            }
            Finalizer.runAll(applicationContext)
        } finally {
            ticker.interrupt()
        }
        return if (isStopped) Result.retry() else Result.success()
    }

    private fun status(): Pair<String, Int?>? {
        val jobs = Core.ok(Core.jobs()).getJSONArray("jobs")
        val all = (0 until jobs.length()).map { jobs.getJSONObject(it) }
        val running = all.firstOrNull { it.optString("state") == "running" } ?: return null
        val waiting = all.count { it.optString("state") == "queued" }
        val title = running.str("title") ?: running.str("url") ?: "Download"
        val p = if (running.isNull("progress")) null else (running.getDouble("progress") * 100).toInt()
        return (if (waiting > 0) "$title · $waiting waiting" else title) to p
    }
}

/** Small JSON helpers shared by the UI. */
fun JSONObject.str(key: String): String? = if (isNull(key)) null else optString(key).ifEmpty { null }
