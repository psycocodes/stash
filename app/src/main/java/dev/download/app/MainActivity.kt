package dev.download.app

import android.Manifest
import android.app.Activity
import android.app.AlertDialog
import android.content.ClipboardManager
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.Editable
import android.text.TextWatcher
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.BaseAdapter
import android.widget.EditText
import android.widget.FrameLayout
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
    private val adapter = JobAdapter()
    private val tick = object : Runnable {
        override fun run() {
            refresh()
            main.postDelayed(this, 700)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Core.ensure(this)
        val ctx = this
        val pad = Ui.dp(ctx, 20)

        val title = Ui.text(ctx, "title", getString(R.string.app_name))
        folderButton = Ui.textButton(ctx, "").apply { setOnClickListener { pickFolder() } }
        val header = LinearLayout(ctx).apply {
            gravity = Gravity.CENTER_VERTICAL
            addView(title, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
            addView(folderButton)
        }

        input = EditText(ctx).apply {
            this.hint = "Paste a link, e.g. a YouTube playlist or X post"
            setTextSize(android.util.TypedValue.COMPLEX_UNIT_SP, 16f)
            setTextColor(getColor(R.color.text))
            setHintTextColor(getColor(R.color.text_2))
            minHeight = Ui.dp(ctx, 56)
            maxLines = 4
            val p = Ui.dp(ctx, 16)
            setPadding(p, p, Ui.dp(ctx, 72), p)
            background = Ui.rounded(ctx, getColor(R.color.surface_2), 16)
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
        hint = Ui.text(ctx, "meta", "")

        val prefs = Core.ok(Core.jobs()).getJSONObject("prefs")
        options = OptionsView(ctx, prefs) { o -> runCatching { Core.ok(Core.setPrefs(o.toString())) } }

        val download = Ui.primary(ctx, "Download").apply { setOnClickListener { submit() } }

        val queueHeader = LinearLayout(ctx).apply {
            gravity = Gravity.CENTER_VERTICAL
            addView(Ui.text(ctx, "heading", "Queue and history"), LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
            addView(Ui.textButton(ctx, "Clear finished").apply { setOnClickListener { Core.ok(Core.clearFinished()); refresh() } })
        }
        val list = ListView(ctx).apply {
            divider = null
            setOnItemClickListener { _, _, pos, _ -> actions(this@MainActivity.adapter.getItem(pos - headerViewsCount)) }
        }
        empty = Ui.text(ctx, "meta", "Nothing here yet. Paste a link above, or share a link or file to Download from any app. Files land in the folder you choose.").apply {
            setPadding(0, Ui.dp(ctx, 16), 0, 0)
        }

        // The form is the list header, so the whole screen scrolls as one surface.
        val form = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            fun gap(dp: Int) = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Ui.dp(ctx, dp) }
            addView(header, gap(8))
            addView(inputBox, gap(12))
            addView(hint, gap(6))
            addView(options, gap(12))
            addView(download, gap(16))
            addView(queueHeader, gap(24))
            addView(empty)
        }
        list.addHeaderView(form, null, false)
        list.adapter = adapter
        list.clipToPadding = false
        list.setPadding(pad, 0, pad, 0)
        list.isVerticalScrollBarEnabled = false
        val root = list
        val frame = FrameLayout(ctx).apply { addView(root) }
        Ui.applyInsets(frame)
        setContentView(frame)
        handleIntent(intent)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        handleIntent(intent)
    }

    private fun handleIntent(i: Intent?) {
        i?.getStringExtra(Intent.EXTRA_TEXT)?.let { input.setText(it) }
    }

    override fun onResume() {
        super.onResume()
        folderButton.text = Store.folderName(this)?.let { "Save to: $it" } ?: "Choose folder"
        if (runCatching { Core.ok(Core.hasWork()).getBoolean("work") }.getOrDefault(false)) DownloadWorker.kick(this)
        main.post(tick)
    }

    override fun onPause() {
        super.onPause()
        main.removeCallbacks(tick)
    }

    private fun updateHint() {
        val text = input.text.toString()
        if (text.isBlank()) {
            hint.text = ""
            options.playlist.visibility = View.GONE
            return
        }
        hint.text = try {
            val p = Core.ok(Core.preview(text, options.options().toString()))
            val cmd = p.getJSONObject("command")
            val urls = cmd.getJSONArray("urls")
            val sites = p.getJSONArray("sites")
            options.playlist.visibility = if ((0 until urls.length()).any { urls.getString(it).contains("list=") }) View.VISIBLE else View.GONE
            if (urls.length() == 0) "No link found yet" else {
                val parts = mutableListOf(if (urls.length() == 1) siteName(if (sites.isNull(0)) null else sites.getString(0)) else "${urls.length()} links")
                val u = cmd.getJSONArray("understood")
                for (k in 0 until u.length()) parts += u.getString(k)
                parts.joinToString(" · ")
            }
        } catch (e: CoreError) {
            e.message
        }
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
            folderButton.text = "Save to: ${Store.folderName(this)}"
            DownloadWorker.kick(this) // finish anything that waited for a folder
        }
    }

    private var lastJobs = ""

    private fun refresh() {
        val jobs = runCatching { Core.ok(Core.jobs()).getJSONArray("jobs") }.getOrNull() ?: return
        val snapshot = jobs.toString()
        if (snapshot == lastJobs) return // nothing changed: keep the UI idle
        lastJobs = snapshot
        adapter.items = (jobs.length() - 1 downTo 0).map { jobs.getJSONObject(it) }
        empty.visibility = if (adapter.items.isEmpty()) View.VISIBLE else View.GONE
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
                val name = Uri.decode(uri.lastPathSegment ?: "").substringAfterLast('/')
                acts += "Open $name" to { Viewers.open(this, uri) }
            }
        }
        when (state) {
            "queued", "running" -> acts += "Pause" to { control(id, "pause") }
            "paused" -> acts += "Resume" to { control(id, "resume") }
            "failed", "canceled" -> acts += "Retry" to { control(id, "retry") }
        }
        if (state !in listOf("done", "canceled") || job.optString("kind") == "playlist") acts += "Cancel" to { control(id, "cancel") }
        if (state != "running") acts += "Remove from list" to { control(id, "remove") }
        job.str("url")?.let { u -> acts += "Copy link" to { copy(u) } }
        val title = job.str("title") ?: job.str("url") ?: "Item"
        AlertDialog.Builder(this)
            .setTitle(title)
            .setMessage(job.str("error"))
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

        override fun getView(position: Int, convertView: View?, parent: ViewGroup): View {
            val ctx = parent.context
            val v = convertView as? JobRow ?: JobRow(ctx)
            v.bind(items[position])
            return v
        }
    }

    private inner class JobRow(ctx: android.content.Context) : LinearLayout(ctx) {
        val title = Ui.text(ctx, "body").apply { maxLines = 2; ellipsize = android.text.TextUtils.TruncateAt.END }
        val meta = Ui.text(ctx, "meta").apply { maxLines = 2; ellipsize = android.text.TextUtils.TruncateAt.END }
        val rule = ProgressRule(ctx)

        init {
            orientation = VERTICAL
            minimumHeight = Ui.dp(ctx, 64)
            setPadding(0, Ui.dp(ctx, 12), 0, 0)
            addView(title)
            addView(meta, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT).apply { topMargin = Ui.dp(ctx, 2) })
            addView(rule, LayoutParams(LayoutParams.MATCH_PARENT, Ui.dp(ctx, 2)).apply { topMargin = Ui.dp(ctx, 12) })
        }

        fun bind(j: JSONObject) {
            title.text = j.str("title") ?: j.str("url") ?: "Shared file"
            val state = j.optString("state")
            val p = if (j.isNull("progress")) null else j.getDouble("progress").toFloat()
            val parts = mutableListOf<String>()
            if (j.optString("kind") == "import") parts += "Shared file" else parts += siteName(j.optString("site"))
            parts += when (state) {
                "running" -> if (p != null) "${(p * 100).toInt()}%" else "Starting"
                "downloaded" -> "Saving"
                "done" -> "Saved" + (j.str("folder")?.let { " in $it" } ?: "")
                else -> state.replaceFirstChar { it.uppercase() }
            }
            if (state == "running" && j.optLong("bytes") > 0) parts += mb(j.optLong("bytes"))
            j.str("error")?.let { parts += it }
            meta.text = parts.joinToString(" · ")
            meta.setTextColor(context.getColor(if (state == "failed") R.color.error else R.color.text_2))
            rule.failed = state == "failed"
            rule.fraction = when (state) {
                "running", "paused" -> p
                else -> null
            }
        }
    }

    companion object {
        fun siteName(s: String?) = when (s) {
            "youtube" -> "YouTube"
            "x" -> "X"
            "generic", null, "", "null" -> "Web"
            else -> s
        }

        fun mb(b: Long) = if (b >= 1 shl 30) "%.2f GB".format(b / 1073741824.0) else "%.1f MB".format(b / 1048576.0)
    }
}
