package dev.download.app

import android.app.Activity
import android.app.Application
import android.content.Context
import android.media.AudioAttributes
import android.media.AudioManager
import android.media.SoundPool
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.view.HapticFeedbackConstants
import java.lang.ref.WeakReference

class StashApp : Application() {
    override fun onCreate() {
        super.onCreate()
        registerActivityLifecycleCallbacks(Feedback)
        Feedback.load(this)
    }
}

/**
 * The sounds and the tick while a stash screen is in front (docs/UX-GUIDE.md 6). With none in front,
 * the result notifications sound through their channels instead, so one event never makes two.
 */
internal object Feedback : Application.ActivityLifecycleCallbacks {
    @Volatile private var resumed = WeakReference<Activity>(null)
    private val main by lazy { Handler(Looper.getMainLooper()) }
    private val watch = Watch()
    /** Jobs whose end was already sounded here: their notification stays quiet. */
    private val heard = HashSet<Long>()

    private var pool: SoundPool? = null
    private val clips = HashMap<String, Int>()
    private var audio: AudioManager? = null
    private var app: Context? = null
    private val sounder = Sounder(::play, { task, delay -> main.postDelayed(task, delay) }, SystemClock::uptimeMillis)

    val onScreen: Boolean get() = resumed.get() != null

    fun load(ctx: Context) {
        app = ctx.applicationContext
        audio = ctx.getSystemService(AudioManager::class.java)
        val sounds = SoundPool.Builder().setMaxStreams(1).setAudioAttributes(
            // The system stream: silent and vibrate mute it, and it never takes audio focus.
            AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_ASSISTANCE_SONIFICATION)
                .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build(),
        ).build()
        for ((name, res) in listOf("stash" to R.raw.stash, "done" to R.raw.done, "all-done" to R.raw.all_done, "fail" to R.raw.fail)) {
            clips[name] = sounds.load(ctx, res, 1)
        }
        pool = sounds
    }

    private fun play(name: String) {
        val ctx = app ?: return
        if (!onScreen || audio?.ringerMode != AudioManager.RINGER_MODE_NORMAL || !AppSettings.read(ctx).sounds) return
        clips[name]?.let { pool?.play(it, 1f, 1f, 1, 0, 1f) }
    }

    /** The person pressed stash in the app and at least one link was taken. */
    fun stashed() {
        main.post { sounder.sound("stash") }
    }

    fun wasHeard(id: Long): Boolean = synchronized(watch) { id in heard }

    /** The queue's jobs as they change. A playlist counts as one download. */
    fun observe(ctx: Context, jobs: List<CoreJobSnapshot>) {
        val news = synchronized(watch) {
            watch.see(jobs).also { if (onScreen) heard += it.saved + it.stuck }
        }
        if (news.saved.isEmpty() && news.stuck.isEmpty()) return
        val haptics = news.saved.isNotEmpty() && AppSettings.read(ctx).haptics
        main.post {
            val screen = resumed.get() ?: return@post
            if (haptics) screen.window?.decorView?.performHapticFeedback(
                if (Build.VERSION.SDK_INT >= 30) HapticFeedbackConstants.CONFIRM else HapticFeedbackConstants.CONTEXT_CLICK,
            )
            if (news.saved.isNotEmpty()) sounder.sound("done")
            if (news.stuck.isNotEmpty()) sounder.sound("fail")
            if (news.allDone) sounder.sound("all-done")
        }
    }

    override fun onActivityResumed(activity: Activity) {
        resumed = WeakReference(activity)
    }

    override fun onActivityPaused(activity: Activity) {
        if (resumed.get() === activity) resumed.clear()
    }

    override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) = Unit
    override fun onActivityStarted(activity: Activity) = Unit
    override fun onActivityStopped(activity: Activity) = Unit
    override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) = Unit
    override fun onActivityDestroyed(activity: Activity) = Unit
}

/** Which downloads ended since the last look. The same rules as `transitions` in web/app/src/logic.js. */
internal class Watch {
    data class News(val saved: List<Long>, val stuck: List<Long>, val allDone: Boolean)

    private val states = HashMap<Long, String>()
    private var run = 0

    /** Jobs already over when first seen stay silent: they ended while nobody watched. */
    fun see(jobs: List<CoreJobSnapshot>): News {
        val saved = mutableListOf<Long>()
        val stuck = mutableListOf<Long>()
        var idle = true
        for (job in jobs) {
            if (job.parent != null || job.kind == "import") continue
            val now = when {
                job.state == "failed" || job.state == "done" && (job.items?.failed ?: 0) > 0 -> "stuck"
                job.state == "done" -> "saved"
                else -> "live"
            }
            if (job.state in setOf("queued", "running", "downloaded") && !job.liveRadio) idle = false
            val was = states.put(job.id, now)
            if (was == null || was == now) continue
            if (now == "saved") saved += job.id else if (now == "stuck") stuck += job.id
        }
        run += saved.size + stuck.size
        val allDone = idle && run >= 2 && (saved.isNotEmpty() || stuck.isNotEmpty())
        if (idle) run = 0
        return News(saved, stuck, allDone)
    }
}

/**
 * Sounds that land together are one: the first waits 300 ms, then fail beats all-done beats done, and
 * 4 s of quiet follow. all-done waits the quiet out; the rest are dropped. "stash" plays at once unless
 * something is playing. A port of `sounder` in web/app/src/logic.js; call on one thread.
 */
internal class Sounder(
    private val play: (String) -> Unit,
    private val later: (Runnable, Long) -> Unit,
    private val now: () -> Long,
) {
    private var batch: MutableSet<String>? = null
    private var quiet = 0L
    private var busy = 0L

    private fun go(name: String) {
        busy = now() + 900
        play(name)
    }

    fun sound(name: String) {
        if (name == "stash") {
            if (now() >= busy) go(name)
            return
        }
        batch?.let { it += name; return }
        if (now() < quiet) {
            if (name == "all-done") later(Runnable { go(name) }, quiet - now())
            return
        }
        val gathered = mutableSetOf(name)
        batch = gathered
        later(Runnable {
            batch = null
            quiet = now() + 4000
            go(if ("fail" in gathered) "fail" else if ("all-done" in gathered) "all-done" else "done")
        }, 300)
    }
}
