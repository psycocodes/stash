package dev.download.app

import android.app.NotificationManager
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import androidx.work.Constraints
import androidx.work.ExistingWorkPolicy
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequest
import androidx.work.OutOfQuotaPolicy
import androidx.work.WorkManager
import androidx.work.workDataOf
import java.util.UUID

/** Handles non-UI notification actions (Pause, Resume, Cancel, Stop live, Retry, Stash ready). */
class StashNotificationReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val app = context.applicationContext
        val action = intent.action ?: return
        val pending = goAsync()
        Thread {
            try {
                handle(app, action, intent)
            } finally {
                pending.finish()
            }
        }.start()
    }

    private fun handle(ctx: Context, action: String, intent: Intent) {
        val nm = ctx.getSystemService(NotificationManager::class.java)
        val notifyId = intent.getIntExtra(EXTRA_NOTIFY_ID, -1)
        val jobIds = intent.getLongArrayExtra(EXTRA_JOB_IDS)?.toList().orEmpty()
        val singleJobId = intent.getLongExtra(EXTRA_JOB_ID, -1L).takeIf { it > 0 }
        val workName = intent.getStringExtra(EXTRA_WORK_NAME)

        when (action) {
            ACTION_PAUSE -> {
                Core.ensure(ctx)
                val ids = jobIds.ifEmpty {
                    Core.ok(Core.jobs()).getJSONArray("jobs").objects()
                        .filter { it.optString("state") in setOf("queued", "running") }
                        .map { it.getLong("id") }
                }
                ids.forEach { id -> runCatching { Core.control(id, "pause") } }
                if (ids.isNotEmpty() && notifyId > 0) {
                    val jobs = Core.ok(Core.jobs()).getJSONArray("jobs").objects().filter { it.getLong("id") in ids }
                    val first = jobs.firstOrNull()
                    val title = first?.str("title") ?: first?.str("url") ?: "Download"
                    val pct = first?.takeUnless { it.isNull("progress") }?.let { (it.getDouble("progress") * 100).toInt() }
                    val done = jobs.count { it.optString("state") == "done" }
                    val failed = jobs.count { it.optString("state") == "failed" }
                    val model = buildOngoingNotificationModel(
                        itemTitle = title,
                        site = first?.let(StashNotifications::siteHost),
                        percent = pct,
                        doneCount = done,
                        failedCount = failed,
                        totalCount = jobs.size,
                        paused = true,
                        liveRecording = false,
                        liveElapsedSec = null,
                    )
                    nm.notify(
                        notifyId,
                        StashNotifications.buildOngoing(ctx, model, ids.toLongArray(), null, notifyId, workName),
                    )
                }
            }

            ACTION_RESUME -> {
                Core.ensure(ctx)
                val ids = jobIds.ifEmpty {
                    Core.ok(Core.jobs()).getJSONArray("jobs").objects()
                        .filter { it.optString("state") == "paused" }
                        .map { it.getLong("id") }
                }
                ids.forEach { id -> runCatching { Core.control(id, "resume") } }
                if (ids.isNotEmpty()) DownloadWorker.kick(ctx)
            }

            ACTION_CANCEL -> {
                if (!workName.isNullOrBlank()) {
                    WorkManager.getInstance(ctx).cancelUniqueWork(workName)
                }
                Core.ensure(ctx)
                jobIds.forEach { id -> runCatching { Core.control(id, "cancel") } }
                if (notifyId > 0) nm.cancel(notifyId)
            }

            ACTION_STOP_LIVE -> {
                if (singleJobId != null) {
                    Core.ensure(ctx)
                    runCatching { Core.control(singleJobId, "stop") }
                }
            }

            ACTION_RETRY -> {
                if (notifyId > 0) nm.cancel(notifyId)
                Core.ensure(ctx)
                jobIds.forEach { id -> runCatching { Core.control(id, "retry") } }
                if (jobIds.isNotEmpty()) DownloadWorker.kick(ctx)
            }

            ACTION_STASH_READY -> {
                if (notifyId > 0) nm.cancel(notifyId)
                val idStr = intent.getStringExtra(ShareProbe.REQUEST_ID) ?: return
                val requestId = runCatching { UUID.fromString(idStr) }.getOrNull() ?: return
                val state = runCatching { ShareProbe.read(ctx, requestId) }.getOrNull() ?: return
                val output = runCatching { Store.shareOutput(ctx) }.getOrNull() ?: return
                state.put("stash", true)
                state.put("output", output.json())
                state.remove("finished")
                ShareProbe.write(ctx, requestId, state)
                val work = OneTimeWorkRequest.Builder(StashWorker::class.java)
                    .setInputData(workDataOf(ShareProbe.REQUEST_ID to idStr))
                    .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
                    .setExpedited(OutOfQuotaPolicy.RUN_AS_NON_EXPEDITED_WORK_REQUEST)
                    .build()
                WorkManager.getInstance(ctx).enqueueUniqueWork("stash:$idStr", ExistingWorkPolicy.REPLACE, work)
            }
        }
    }

    companion object {
        const val ACTION_PAUSE = "dev.download.app.ACTION_PAUSE"
        const val ACTION_RESUME = "dev.download.app.ACTION_RESUME"
        const val ACTION_CANCEL = "dev.download.app.ACTION_CANCEL"
        const val ACTION_STOP_LIVE = "dev.download.app.ACTION_STOP_LIVE"
        const val ACTION_RETRY = "dev.download.app.ACTION_RETRY"
        const val ACTION_STASH_READY = "dev.download.app.ACTION_STASH_READY"
        const val EXTRA_JOB_IDS = "jobIds"
        const val EXTRA_JOB_ID = "jobId"
        const val EXTRA_NOTIFY_ID = "notifyId"
        const val EXTRA_WORK_NAME = "workName"
    }
}
