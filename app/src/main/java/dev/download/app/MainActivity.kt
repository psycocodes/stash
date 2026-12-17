package dev.download.app

import android.Manifest
import android.animation.ValueAnimator
import android.app.Activity
import android.app.AlertDialog
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.Editable
import android.text.TextUtils
import android.text.TextWatcher
import android.text.InputType
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.ViewTreeObserver
import android.view.inputmethod.InputMethodManager
import android.widget.BaseAdapter
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ListView
import android.widget.TextView
import android.widget.Toast
import org.json.JSONObject

class MainActivity : Activity() {
    private val main = Handler(Looper.getMainLooper())
    private lateinit var input: EditText
    private lateinit var hint: TextView
    private lateinit var folderButton: TextView
    private lateinit var options: OptionsView
    private lateinit var empty: TextView
    private lateinit var list: ListView
    private lateinit var composer: LinearLayout
    private lateinit var queueHeader: LinearLayout
    private lateinit var headerInList: FrameLayout
    private lateinit var headerAboveList: FrameLayout
    private lateinit var queueTitle: TextView
    private lateinit var queueBack: View
    private lateinit var clear: TextView
    private lateinit var stash: TextView
    private lateinit var menus: StashMenus
    private var queueOnly = false
    private var focusJobId = NO_JOB
    private val adapter = JobAdapter()
    private val tick = object : Runnable {
        override fun run() {
            refresh()
            main.postDelayed(this, 700)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.isNavigationBarContrastEnforced = false
        window.isStatusBarContrastEnforced = false
        if (Build.VERSION.SDK_INT >= 30) window.setDecorFitsSystemWindows(false)
        window.sharedElementEnterTransition = Ui.cardTransition()
        window.sharedElementReturnTransition = Ui.cardTransition()
        window.enterTransition = null
        val fromCard = intent.action == ACTION_QUEUE && intent.getBooleanExtra(EXTRA_CARD_TRANSITION, false) &&
            intent.getLongExtra(EXTRA_JOB_ID, NO_JOB) != NO_JOB && ValueAnimator.areAnimatorsEnabled()
        if (fromCard) postponeEnterTransition()
        Core.ensure(this)
        val ctx = this
        val pad = Ui.dp(ctx, 20)
        val frame = FrameLayout(ctx).apply {
            isFocusableInTouchMode = true
            requestFocus()
        }
        menus = StashMenus(frame)

        val title = Ui.text(ctx, "title", getString(R.string.app_name)).apply { isAccessibilityHeading = true }
        folderButton = Ui.textButton(ctx, "").apply {
            setSingleLine()
            ellipsize = TextUtils.TruncateAt.END
            maxWidth = Ui.dp(ctx, 144)
            textSize = 13f
            setOnClickListener { pickFolder() }
        }
        val header = LinearLayout(ctx).apply {
            gravity = Gravity.CENTER_VERTICAL
            addView(title, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
            addView(folderButton)
        }

        input = EditText(ctx).apply {
            id = R.id.link_input
            this.hint = "Paste a link"
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE or InputType.TYPE_TEXT_VARIATION_URI
            typeface = Ui.font(ctx)
            setTextSize(android.util.TypedValue.COMPLEX_UNIT_SP, 16f)
            setTextColor(getColor(R.color.text))
            setHintTextColor(getColor(R.color.muted))
            minHeight = Ui.dp(ctx, 62)
            maxLines = 4
            val p = Ui.dp(ctx, 16)
            setPadding(p, p, Ui.dp(ctx, 72), p)
            background = Ui.rounded(ctx, getColor(R.color.surface), 18, getColor(R.color.outline))
            addTextChangedListener(object : TextWatcher {
                override fun beforeTextChanged(s: CharSequence?, a: Int, b: Int, c: Int) {}
                override fun onTextChanged(s: CharSequence?, a: Int, b: Int, c: Int) {}
                override fun afterTextChanged(s: Editable?) = updateHint()
            })
        }
        val paste = Ui.textButton(ctx, "Paste").apply { setOnClickListener { pasteClipboard() } }
        val inputBox = FrameLayout(ctx).apply {
            addView(input, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            addView(paste, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.END or Gravity.CENTER_VERTICAL).apply { marginEnd = Ui.dp(ctx, 4) })
        }
        hint = Ui.text(ctx, "meta").apply {
            setPadding(Ui.dp(ctx, 4), 0, Ui.dp(ctx, 4), 0)
            visibility = View.GONE
            accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        }

        val prefs = Core.ok(Core.jobs()).getJSONObject("prefs")
        options = OptionsView(ctx, prefs, menus) { o -> runCatching { Core.ok(Core.setPrefs(o.toString())) } }

        stash = Ui.primary(ctx, "Stash").apply {
            isEnabled = false
            alpha = 0.35f
            setOnClickListener { submit() }
        }

        queueTitle = Ui.text(ctx, "heading", "Queue and history").apply { isAccessibilityHeading = true }
        queueBack = Ui.backButton(ctx, "Back to Download") {
            setQueueOnly(false)
            list.setSelection(0)
        }.apply { visibility = View.GONE }
        clear = Ui.textButton(ctx, "Clear finished").apply {
            textSize = 13f
            setOnClickListener { Core.ok(Core.clearFinished()); refresh() }
        }
        queueHeader = LinearLayout(ctx).apply {
            gravity = Gravity.CENTER_VERTICAL
            addView(queueBack)
            addView(queueTitle, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
            addView(clear)
        }
        list = ListView(ctx).apply {
            divider = ColorDrawable(Color.TRANSPARENT)
            dividerHeight = Ui.dp(ctx, 8)
            setHeaderDividersEnabled(false)
            selector = ColorDrawable(Color.TRANSPARENT)
            setOnItemClickListener { _, _, pos, _ ->
                this@MainActivity.adapter.items.getOrNull(pos - headerViewsCount)?.let { actions(it) }
            }
        }
        empty = Ui.text(ctx, "meta", "Stashed links and files appear here.").apply {
            val inset = Ui.dp(ctx, 16)
            setPadding(inset, inset, inset, inset)
            background = Ui.rounded(ctx, getColor(R.color.surface), 16, getColor(R.color.outline))
        }

        fun gap(dp: Int) = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
            topMargin = Ui.dp(ctx, dp)
        }
        composer = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            addView(header, gap(0))
            addView(inputBox, gap(16))
            addView(hint, gap(8))
            addView(options, gap(12))
            addView(stash, gap(16))
            setPadding(0, 0, 0, Ui.dp(ctx, 24))
        }
        headerInList = FrameLayout(ctx)
        headerAboveList = FrameLayout(ctx).apply {
            setPadding(pad, Ui.dp(ctx, 8), pad, 0)
            visibility = View.GONE
        }
        val form = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            addView(composer)
            addView(headerInList)
            addView(empty, gap(4))
        }
        list.addHeaderView(form, null, false)
        list.adapter = adapter
        list.clipToPadding = false
        list.setPadding(pad, Ui.dp(ctx, 10), pad, Ui.dp(ctx, 16))
        list.isVerticalScrollBarEnabled = false
        frame.addView(LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            addView(headerAboveList)
            addView(list, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        }, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        Ui.applyInsets(frame)
        setContentView(frame)
        handleIntent(intent)
        if (savedInstanceState?.getBoolean("queueOnly") == false) setQueueOnly(false)
        if (fromCard) frame.viewTreeObserver.addOnPreDrawListener(object : ViewTreeObserver.OnPreDrawListener {
            override fun onPreDraw(): Boolean {
                frame.viewTreeObserver.removeOnPreDrawListener(this)
                startPostponedEnterTransition()
                return true
            }
        })
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        handleIntent(intent)
    }

    private fun handleIntent(i: Intent?) {
        if (i?.action == ACTION_QUEUE) {
            setQueueOnly(true)
            focusJobId = i.getLongExtra(EXTRA_JOB_ID, NO_JOB)
            input.clearFocus()
            getSystemService(InputMethodManager::class.java).hideSoftInputFromWindow(input.windowToken, 0)
            refresh()
            val position = adapter.items.indexOfFirst { it.optLong("id") == focusJobId }
            val target = (position + list.headerViewsCount).coerceAtLeast(0)
            list.setSelectionFromTop(target, 0)
            if (!i.getBooleanExtra(EXTRA_CARD_TRANSITION, false)) animateQueueArrival(target)
            return
        }
        setQueueOnly(false)
        i?.getStringExtra(Intent.EXTRA_TEXT)?.let { input.setText(it) }
    }

    private fun setQueueOnly(onlyQueue: Boolean) {
        queueOnly = onlyQueue
        if (!onlyQueue) focusJobId = NO_JOB
        composer.visibility = if (onlyQueue) View.GONE else View.VISIBLE
        headerAboveList.visibility = if (onlyQueue) View.VISIBLE else View.GONE
        val slot = if (onlyQueue) headerAboveList else headerInList
        if (queueHeader.parent !== slot) {
            (queueHeader.parent as? ViewGroup)?.removeView(queueHeader)
            slot.addView(queueHeader, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        }
        queueBack.visibility = if (onlyQueue) View.VISIBLE else View.GONE
        queueTitle.text = if (onlyQueue) "Downloads" else "Queue and history"
        queueTitle.textSize = if (onlyQueue) 24f else 18f
    }

    private fun animateQueueArrival(position: Int) {
        if (!ValueAnimator.areAnimatorsEnabled()) return
        list.viewTreeObserver.addOnPreDrawListener(object : ViewTreeObserver.OnPreDrawListener {
            override fun onPreDraw(): Boolean {
                list.viewTreeObserver.removeOnPreDrawListener(this)
                val row = list.getChildAt(position - list.firstVisiblePosition) ?: list
                row.animate().cancel()
                row.alpha = 0.55f
                row.translationY = Ui.dp(this@MainActivity, 8).toFloat()
                row.animate().alpha(1f).translationY(0f).setDuration(220)
                    .setInterpolator(android.view.animation.PathInterpolator(0.2f, 0.8f, 0.2f, 1f)).start()
                return true
            }
        })
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putBoolean("queueOnly", queueOnly)
    }

    override fun onResume() {
        super.onResume()
        updateFolder()
        ShareProbe.cleanupOrphanedDrafts(applicationContext)
        if (runCatching { Core.ok(Core.hasWork()).getBoolean("work") }.getOrDefault(false)) DownloadWorker.kick(this)
        main.post(tick)
    }

    override fun onPause() {
        super.onPause()
        main.removeCallbacks(tick)
        menus.dismiss(immediate = true)
    }

    @Deprecated("Platform Back API on Android 12 and below")
    override fun onBackPressed() {
        if (menus.isShowing) {
            menus.dismiss()
            return
        }
        @Suppress("DEPRECATION")
        super.onBackPressed()
    }

    private fun updateHint() {
        val text = input.text.toString()
        if (text.isBlank()) {
            hint.text = ""
            hint.visibility = View.GONE
            options.showPlaylist(false)
            stash.isEnabled = false
            stash.alpha = 0.35f
            return
        }
        hint.visibility = View.VISIBLE
        var valid = false
        val detail = try {
            val p = Core.ok(Core.preview(text, options.options().toString()))
            val cmd = p.getJSONObject("command")
            val urls = cmd.getJSONArray("urls")
            val sites = p.getJSONArray("sites")
            options.showPlaylist((0 until urls.length()).any { urls.getString(it).contains("list=") })
            valid = urls.length() > 0
            if (urls.length() == 0) "No link found yet" else {
                val parts = mutableListOf(if (urls.length() == 1) siteName(if (sites.isNull(0)) null else sites.getString(0)) else "${urls.length()} links")
                val u = cmd.getJSONArray("understood")
                for (k in 0 until u.length()) parts += u.getString(k)
                parts.joinToString(" · ")
            }
        } catch (e: CoreError) {
            e.message
        }
        hint.text = detail
        stash.isEnabled = valid
        stash.alpha = if (valid) 1f else 0.35f
    }

    private fun pasteClipboard() {
        val clip = getSystemService(ClipboardManager::class.java).primaryClip
        val text = clip?.takeIf { it.itemCount > 0 }?.getItemAt(0)?.coerceToText(this)?.toString()
        if (text.isNullOrBlank()) Toast.makeText(this, "Clipboard is empty", Toast.LENGTH_SHORT).show() else input.setText(text)
    }

    private fun submit() {
        if (Store.folder(this) == null) {
            Toast.makeText(this, "Choose where downloads are saved first", Toast.LENGTH_SHORT).show()
            pickFolder()
            return
        }
        try {
            Core.ok(Core.submit(input.text.toString(), options.options().toString()))
            input.setText("")
            askNotifications()
            DownloadWorker.kick(this)
            refresh()
        } catch (e: CoreError) {
            hint.text = e.message
            hint.visibility = View.VISIBLE
        }
    }

    private fun askNotifications() {
        if (Build.VERSION.SDK_INT >= 33 && checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 2)
        }
    }

    private fun pickFolder() = startActivityForResult(Store.pickIntent(), 1)

    @Deprecated("Platform Activity result API")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        val uri = data?.data
        if (requestCode == 1 && resultCode == RESULT_OK && uri != null) {
            Store.setFolder(this, uri)
            updateFolder()
            DownloadWorker.kick(this) // finish anything that waited for a folder
        }
    }

    private fun updateFolder() {
        val name = Store.folderName(this)
        folderButton.text = name ?: "Choose folder"
        folderButton.contentDescription = name?.let { "Save to $it. Change folder" } ?: "Choose save folder"
    }

    private var lastJobs = ""

    private fun refresh() {
        val jobs = runCatching { Core.ok(Core.jobs()).getJSONArray("jobs") }.getOrNull() ?: return
        val snapshot = jobs.toString()
        if (snapshot == lastJobs) return // nothing changed: keep the UI idle
        lastJobs = snapshot
        adapter.items = (jobs.length() - 1 downTo 0).map { jobs.getJSONObject(it) }
        empty.visibility = if (adapter.items.isEmpty()) View.VISIBLE else View.GONE
        clear.visibility = if (adapter.items.any { it.optString("state") in setOf("done", "failed", "canceled") }) View.VISIBLE else View.GONE
        adapter.notifyDataSetChanged()
    }

    private fun actions(job: JSONObject) {
        val id = job.getLong("id")
        val state = job.optString("state")
        val acts = mutableListOf<Pair<String, () -> Unit>>()
        val results = job.optJSONArray("results")
        if (results != null && results.length() > 0) {
            for (i in 0 until results.length()) {
                val uri = Uri.parse(results.getString(i))
                val name = Viewers.name(this, uri)
                acts += "Open $name" to { Viewers.open(this, uri) }
            }
        }
        when (state) {
            "queued", "running" -> acts += "Pause" to { control(id, "pause") }
            "paused" -> acts += "Resume" to { control(id, "resume") }
            "failed", "canceled" -> acts += "Retry" to { control(id, "retry") }
        }
        if (state == "running" && job.optBoolean("live_radio") && job.optLong("bytes") > 0) {
            acts.add(0, "Stop and save" to { control(id, "stop") })
        }
        if (state !in listOf("done", "canceled") || job.optString("kind") == "playlist") acts += "Cancel" to { control(id, "cancel") }
        if (state != "running") acts += "Remove from list" to { control(id, "remove") }
        job.str("url")?.let { u -> acts += "Copy link" to { copy(u) } }
        val title = job.str("title") ?: job.str("url") ?: "Item"
        AlertDialog.Builder(this)
            .setTitle(title)
            .setItems(acts.map { it.first }.toTypedArray()) { _, w -> acts[w].second() }
            .show()
    }

    private fun copy(text: String) {
        getSystemService(ClipboardManager::class.java).setPrimaryClip(android.content.ClipData.newPlainText("link", text))
    }

    private fun control(id: Long, action: String) {
        try {
            Core.ok(Core.control(id, action))
            if (action == "resume" || action == "retry") DownloadWorker.kick(this)
        } catch (e: CoreError) {
            Toast.makeText(this, e.message, Toast.LENGTH_LONG).show()
        }
        refresh()
    }

    private inner class JobAdapter : BaseAdapter() {
        var items: List<JSONObject> = emptyList()
        override fun getCount() = items.size
        override fun getItem(position: Int) = items[position]
        override fun getItemId(position: Int) = items[position].getLong("id")
        override fun hasStableIds() = true

        override fun getView(position: Int, convertView: View?, parent: ViewGroup): View {
            val ctx = parent.context
            val v = convertView as? JobRow ?: JobRow(ctx)
            v.bind(items[position])
            return v
        }
    }

    private inner class JobRow(ctx: Context) : LinearLayout(ctx) {
        private val title = Ui.text(ctx, "label").apply { maxLines = 2; ellipsize = TextUtils.TruncateAt.END }
        private val meta = Ui.text(ctx, "meta").apply { maxLines = 3; ellipsize = TextUtils.TruncateAt.END }
        private val rule = ProgressRule(ctx).apply { background = Ui.rounded(ctx, ctx.getColor(R.color.outline), 2); clipToOutline = true }
        private val tile = FrostedField(ctx).apply { setField("", live = false, image = null) }
        private val rowIcon = FrameLayout(ctx).apply {
            addView(tile, FrameLayout.LayoutParams(FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT))
            addView(ImageView(ctx).apply { setImageResource(R.drawable.ic_notify) }, FrameLayout.LayoutParams(
                Ui.dp(ctx, 21), Ui.dp(ctx, 21), Gravity.CENTER,
            ))
            background = Ui.rounded(ctx, ctx.getColor(R.color.surface_2), 11)
            clipToOutline = true
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
        }

        init {
            orientation = VERTICAL
            background = Ui.ripple(ctx, Ui.rounded(ctx, ctx.getColor(R.color.surface), 18), 18)
            val pad = Ui.dp(ctx, 12)
            setPadding(pad, pad, pad, pad)
            addView(LinearLayout(ctx).apply {
                gravity = Gravity.CENTER_VERTICAL
                addView(rowIcon, LayoutParams(Ui.dp(ctx, 48), Ui.dp(ctx, 42)))
                addView(LinearLayout(ctx).apply {
                    orientation = VERTICAL
                    addView(title)
                    addView(meta, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT).apply { topMargin = Ui.dp(ctx, 4) })
                }, LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f).apply { marginStart = Ui.dp(ctx, 12) })
                addView(Ui.text(ctx, "meta", "›").apply {
                    textSize = 20f
                    importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
                }, LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT).apply {
                    marginStart = Ui.dp(ctx, 10)
                    marginEnd = Ui.dp(ctx, 3)
                })
            }, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT))
            addView(rule, LayoutParams(LayoutParams.MATCH_PARENT, Ui.dp(ctx, 2)).apply { topMargin = Ui.dp(ctx, 10) })
        }

        fun bind(j: JSONObject) {
            transitionName = "stash-card-${j.getLong("id")}"
            val name = j.str("title") ?: j.str("url") ?: "Shared file"
            title.text = name
            tile.setField(name, live = j.optBoolean("live_radio"), image = null)
            val state = j.optString("state")
            val p = if (j.isNull("progress")) null else j.getDouble("progress").toFloat()
            val parts = mutableListOf<String>()
            if (j.optString("kind") == "import") parts += "Shared file" else parts += siteName(j.optString("site"))
            parts += when (state) {
                "running" -> when {
                    j.optBoolean("live_radio") && j.optLong("bytes") > 0 -> "Recording live"
                    p != null -> "${(p * 100).toInt()}%"
                    else -> "Starting"
                }
                "downloaded" -> "Saving"
                "done" -> "Saved" + (j.str("folder")?.let { " in $it" } ?: "")
                else -> state.replaceFirstChar { it.uppercase() }
            }
            if (state == "running" && j.optLong("bytes") > 0) parts += mb(j.optLong("bytes"))
            j.str("error")?.let { parts += it }
            meta.text = parts.joinToString(" · ")
            meta.setTextColor(context.getColor(if (state == "failed") R.color.error else R.color.text_2))
            rule.failed = state == "failed"
            rule.visibility = if (state in setOf("failed", "running", "paused")) View.VISIBLE else View.GONE
            rule.fraction = when (state) {
                "running", "paused" -> p
                else -> null
            }
        }
    }

    companion object {
        const val ACTION_QUEUE = "dev.download.app.QUEUE"
        const val EXTRA_JOB_ID = "jobId"
        const val EXTRA_CARD_TRANSITION = "cardTransition"
        private const val NO_JOB = -1L

        fun siteName(s: String?) = ShareProbe.siteLabel(s)

        fun mb(b: Long) = if (b >= 1 shl 30) "%.2f GB".format(b / 1073741824.0) else "%.1f MB".format(b / 1048576.0)
    }
}
