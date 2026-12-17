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
        var lastStatus: OngoingNotificationModel? = null
        fun status() {
            val jobs = batchJobs(ids)
            if (jobs.none { it.active() }) return
            val current = jobs.firstOrNull { it.optString("state") == "running" } ?: jobs.firstOrNull { it.active() } ?: return
            val currentId = current.getLong("id")
            val isLive = current.optBoolean("live_radio") && current.optLong("bytes") > 0
            val liveElapsedSec = if (isLive) {
                val start = liveStartMs.getOrPut(currentId) { SystemClock.elapsedRealtime() }
                ((SystemClock.elapsedRealtime() - start) / 1000L).coerceAtLeast(1L)
            } else null
            val doneCount = jobs.count { it.optString("state") == "done" }
            val failedCount = jobs.count { it.optString("state") == "failed" }
            val pct = current.takeUnless { it.isNull("progress") }?.let { (it.getDouble("progress") * 100).toInt().coerceIn(0, 100) }
            val model = buildOngoingNotificationModel(
                itemTitle = current.str("title") ?: current.str("url") ?: "Download",
                site = StashNotifications.siteHost(current) ?: defaultSite,
                percent = pct,
                doneCount = doneCount,
                failedCount = failedCount,
                totalCount = jobs.size,
                paused = false,
                liveRecording = isLive,
                liveElapsedSec = liveElapsedSec,
            )
            if (model != lastStatus) {
                val notif = StashNotifications.buildOngoing(
                    ctx = ctx,
                    model = model,
                    jobIds = jobs.map { it.getLong("id") }.toLongArray(),
                    liveJobId = currentId.takeIf { isLive },
                    notifyId = foregroundId,
                    workName = workName,
                )
                showForeground(ForegroundInfo(foregroundId, notif, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC))
                lastStatus = model
            }
        }
        status()
        val ticker = Thread {
            try {
                while (!isStopped) {
                    Thread.sleep(1000)
                    if (!Thread.currentThread().isInterrupted) runCatching { status() }
                }
            } catch (_: InterruptedException) {
            }
        }.apply { isDaemon = true; start() }
        try {
            while (!isStopped) {
                Finalizer.runAll(ctx)
                val jobs = batchJobs(ids)
                if (jobs.none { it.active() }) return jobs
                if (Core.ok(Core.runNext()).isNull("ran")) Thread.sleep(500)
            }
            return null
        } finally {
            ticker.interrupt()
        }
    }

    private fun batchJobs(ids: Set<Long>): List<JSONObject> {
        val jobs = Core.ok(Core.jobs()).getJSONArray("jobs").objects()
        val children = jobs.groupBy { it.longOrNull("parent") }
        fun expand(job: JSONObject): List<JSONObject> = if (job.optString("kind") == "playlist") {
            children[job.getLong("id")]?.flatMap(::expand).orEmpty()
        } else listOf(job)
        return jobs.filter { it.getLong("id") in ids }.flatMap(::expand)
    }

    private fun JSONObject.active() = optString("state") in setOf("queued", "running", "downloaded")

    private fun showForeground(info: ForegroundInfo) {
        // A late foreground start can be declined after the sharing app leaves the screen.
        runCatching { setForegroundAsync(info).get() }
    }

    private fun postErrorNotification(message: String, site: String?, intent: Intent) {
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
