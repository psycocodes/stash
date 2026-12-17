package dev.download.app

import android.app.Notification
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.Uri
import android.os.Build
import android.provider.OpenableColumns
import android.text.format.Formatter
import androidx.work.ForegroundInfo
import androidx.work.Worker
import androidx.work.WorkerParameters
import org.json.JSONArray
import org.json.JSONObject
import java.util.UUID

/** Continues a share probe after its sheet closes and, when requested, drains its download batch. */
class StashWorker(ctx: Context, params: WorkerParameters) : Worker(ctx, params) {
    private val ctx = applicationContext
    private val requestId = UUID.fromString(inputData.getString(ShareProbe.REQUEST_ID))
    private val foregroundId = (requestId.hashCode() and 0x1fffffff) + 2
    private val resultId = foregroundId + 0x40000000

    override fun getForegroundInfo() = foregroundInfo("Getting it ready", null, null, null)

    override fun doWork(): Result {
        val state = runCatching { ShareProbe.read(ctx, requestId) }.getOrNull() ?: return Result.failure()
        if (state.optBoolean("finished")) return Result.success()
        val stash = state.optBoolean("stash")
        val openReady = Intent(ctx, ShareActivity::class.java).setAction(ShareProbe.READY)
            .putExtra(ShareProbe.REQUEST_ID, requestId.toString())
        var jobId: Long? = null
        try {
            Core.ensure(ctx)
            if (stash) showForeground(foregroundInfo("Getting it ready", null, null, null))
            val snapshot = state.optJSONObject("snapshot")?.let(::ShareSnapshot)
                ?: ShareProbe.await(ctx, requestId, state.getString("text"))
            if (isStopped) return Result.retry()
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
                    val sizes = snapshot.rows.filter { it.available && it.url != null }
                        .associate { it.url!! to it.bytes(it.options(settings, automatic = automatic)) }
                    val done = runBatch(ids, sizes) ?: return Result.retry()
                    postCompletion(done, jobId, snapshot.title)
                } finally {
                    DownloadWorker.drain.unlock()
                }
            } else {
                posted("Ready to stash · tap to choose", snapshot.title, openReady)
            }
        } catch (e: InterruptedException) {
            Thread.currentThread().interrupt()
            return Result.retry()
        } catch (e: Exception) {
            if (isStopped) return Result.retry()
            val message = e.message ?: "Couldn't open the shared link"
            state.put("error", message)
            runCatching { ShareProbe.write(ctx, requestId, state) }
            posted("Could not stash", message, if (stash) ShareProbe.queueIntent(ctx, jobId) else openReady)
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

    private fun runBatch(ids: Set<Long>, sizes: Map<String, Long?>): List<JSONObject>? {
        var lastStatus: Progress? = null
        fun status() {
            val jobs = batchJobs(ids)
            val completed = jobs.count { !it.active() }
            val left = jobs.size - completed
            if (left == 0) return
            val current = jobs.firstOrNull { it.optString("state") == "running" }
            val progress = current?.takeUnless { it.isNull("progress") }?.getDouble("progress")
            val percentage = progress?.let { ((completed + it) * 100 / jobs.size).toInt().coerceIn(0, 100) }
            val leftBytes = totalSize(jobs.filter { it.active() }.map { job ->
                sizes[job.optString("url")]?.let { measured -> (measured - job.optLong("bytes").coerceAtLeast(0L)).coerceAtLeast(0L) }
            })
            val remaining = leftBytes?.let { Formatter.formatShortFileSize(ctx, it) } ?: "$left ${if (left == 1) "item" else "items"}"
            val info = Progress("Stashing ${completed + 1} of ${jobs.size} · $remaining left", current?.str("title"), percentage)
            if (info != lastStatus) {
                showForeground(foregroundInfo(info.title, info.text, info.percent, ids.firstOrNull()))
                lastStatus = info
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

    private data class Progress(val title: String, val text: String?, val percent: Int?)

    private fun batchJobs(ids: Set<Long>): List<JSONObject> {
        val jobs = Core.ok(Core.jobs()).getJSONArray("jobs").objects()
        val children = jobs.groupBy { it.longOrNull("parent") }
        fun expand(job: JSONObject): List<JSONObject> = if (job.optString("kind") == "playlist") {
            children[job.getLong("id")]?.flatMap(::expand).orEmpty()
        } else listOf(job)
        return jobs.filter { it.getLong("id") in ids }.flatMap(::expand)
    }

    private fun JSONObject.active() = optString("state") in setOf("queued", "running", "downloaded")

    private fun postCompletion(done: List<JSONObject>, jobId: Long?, fallbackTitle: String) {
        val saved = done.filter { it.optString("state") == "done" }
        val error = done.firstNotNullOfOrNull { it.str("error").takeIf { _ -> it.optString("state") == "failed" } }
        val title = when {
            saved.isEmpty() && error != null -> "Could not stash"
            saved.isEmpty() -> "Stash stopped"
            saved.size < done.size -> "Stashed ${saved.size} of ${done.size}"
            else -> "Stashed"
        }
        val size = totalSize(saved.map(::publishedSize))?.let { Formatter.formatShortFileSize(ctx, it) }
        val displayName = saved.singleOrNull()?.optJSONArray("results")?.optString(0)?.takeIf(String::isNotBlank)?.let {
            runCatching { Saf.name(ctx.contentResolver, Uri.parse(it)) }.getOrNull()
        }
        val headline = if (size == null) title else "$title · $size"
        posted(headline, error ?: displayName ?: fallbackTitle, ShareProbe.queueIntent(ctx, jobId))
    }

    private fun publishedSize(job: JSONObject): Long? = totalSize(job.optJSONArray("results")?.strings().orEmpty().map { path ->
        runCatching {
            ctx.contentResolver.query(Uri.parse(path), arrayOf(OpenableColumns.SIZE), null, null, null)?.use {
                if (it.moveToFirst() && !it.isNull(0)) it.getLong(0) else null
            }
        }.getOrNull()
    })

    private fun showForeground(info: ForegroundInfo) {
        // A late foreground start can be declined after the sharing app leaves the screen.
        runCatching { setForegroundAsync(info).get() }
    }

    private fun foregroundInfo(title: String, text: String?, progress: Int?, jobId: Long?) = ForegroundInfo(
        foregroundId, notification(title, text, progress, ShareProbe.queueIntent(ctx, jobId), ongoing = true),
        ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC,
    )

    private fun posted(title: String, text: String?, intent: Intent) {
        runCatching {
            ctx.getSystemService(NotificationManager::class.java)
                .notify(resultId, notification(title, text, null, intent, ongoing = false))
        }
    }

    private fun notification(title: String, text: String?, progress: Int?, intent: Intent, ongoing: Boolean): Notification {
        DownloadWorker.channel(ctx)
        val open = PendingIntent.getActivity(ctx, if (ongoing) foregroundId else resultId, intent,
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        return Notification.Builder(ctx, DownloadWorker.CHANNEL)
            .setSmallIcon(R.drawable.ic_notify).setContentTitle(title).setContentText(text).setContentIntent(open)
            .setOngoing(ongoing).setAutoCancel(!ongoing).setOnlyAlertOnce(true)
            .apply {
                if (ongoing) {
                    setProgress(100, progress ?: 0, progress == null)
                    if (Build.VERSION.SDK_INT >= 31) setForegroundServiceBehavior(Notification.FOREGROUND_SERVICE_IMMEDIATE)
                }
            }
            .build()
    }
}
