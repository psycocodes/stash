package dev.download.app

import android.app.Activity
import android.app.Application
import android.content.Context
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.HapticFeedbackConstants
import java.lang.ref.WeakReference

class StashApp : Application() {
    override fun onCreate() {
        super.onCreate()
        registerActivityLifecycleCallbacks(Feedback)
    }
}

/** What the phone does besides notifications, and whether a stash screen is in front to do it. */
internal object Feedback : Application.ActivityLifecycleCallbacks {
    @Volatile private var resumed = WeakReference<Activity>(null)
    private val main by lazy { Handler(Looper.getMainLooper()) }
    private val states = HashMap<Long, String>()

    val onScreen: Boolean get() = resumed.get() != null

    /** The queue's jobs as they change. A playlist counts as one download. */
    @Synchronized
    fun observe(ctx: Context, jobs: List<CoreJobSnapshot>) {
        if (finishedNow(states, jobs) && onScreen && AppSettings.read(ctx).haptics) main.post {
            resumed.get()?.window?.decorView?.performHapticFeedback(
                if (Build.VERSION.SDK_INT >= 30) HapticFeedbackConstants.CONFIRM else HapticFeedbackConstants.CONTEXT_CLICK,
            )
        }
    }

    /** True when a job seen waiting or running is now saved. Jobs already finished when first seen stay silent. */
    fun finishedNow(states: HashMap<Long, String>, jobs: List<CoreJobSnapshot>): Boolean {
        var finished = false
        for (job in jobs) {
            if (job.parent != null || job.kind == "import") continue
            val before = states.put(job.id, job.state)
            if (job.state == "done" && before in LIVE) finished = true
        }
        return finished
    }

    private val LIVE = setOf("queued", "running", "downloaded")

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
