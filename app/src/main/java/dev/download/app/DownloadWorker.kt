package dev.download.app

import android.content.Context
import android.content.pm.ServiceInfo
import androidx.work.Constraints
import androidx.work.ExistingWorkPolicy
import androidx.work.ForegroundInfo
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequest
import androidx.work.OutOfQuotaPolicy
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import org.json.JSONObject
import java.util.concurrent.locks.ReentrantLock

/**
 * Runs the engine queue. WorkManager persists the request, so queued downloads resume after
 * process death or a reboot (not after a user force-stop, which Android forbids).
 */
class DownloadWorker(ctx: Context, params: WorkerParameters) : QueueWorker(ctx, params) {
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

        /** For a screen that comes to the front: after a kill, work may be waiting with nobody running it. */
        fun kickIfWork(ctx: Context) {
            val waiting = runCatching {
                Core.ok(Core.hasWork()).getBoolean("work") || Core.ok(Core.ready()).getJSONArray("jobs").length() > 0
            }.getOrDefault(false)
            if (waiting) kick(ctx)
        }

        fun channel(ctx: Context) = StashNotifications.ensureChannels(ctx)
    }

    override fun getForegroundInfo(): ForegroundInfo = ForegroundInfo(
        NOTIFY_ID,
        StashNotifications.buildOngoing(
            applicationContext,
            buildOngoingNotificationModel("Getting ready", null, null, 0, 0, 1, paused = false, liveRecording = false, liveElapsedSec = null),
            LongArray(0), null, NOTIFY_ID,
        ),
        ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC,
    )

    override fun doWork(): Result {
        try {
            drain.lockInterruptibly()
        } catch (_: InterruptedException) {
            Thread.currentThread().interrupt()
            return Result.retry()
        }
        try {
            if (isStopped) return Result.retry()
            val ctx = applicationContext
            Core.ensure(ctx)
            if (!Core.ok(Core.hasWork()).getBoolean("work") && Core.ok(Core.ready()).getJSONArray("jobs").length() == 0) {
                return Result.success()
            }
            return if (drainQueue(NOTIFY_ID, AppSettings.read(ctx).background)) Result.success() else Result.retry()
        } finally {
            drain.unlock()
        }
    }
}

/** Small JSON helpers shared by the UI. */
fun JSONObject.str(key: String): String? = if (isNull(key)) null else optString(key).ifEmpty { null }
