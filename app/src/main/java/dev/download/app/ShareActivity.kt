package dev.download.app

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.provider.OpenableColumns
import android.view.Gravity
import android.view.ViewGroup
import android.webkit.MimeTypeMap
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import org.json.JSONArray
import org.json.JSONObject

/**
 * Share target. Text with links gets a compact preview and one Download button. Shared files
 * (any type, e.g. WhatsApp attachments or PDFs) are copied byte-for-byte into the chosen folder
 * right away, while this activity still holds the sender's read grant.
 */
class ShareActivity : Activity() {
    private lateinit var folder: TextView
    private lateinit var status: TextView
    private lateinit var action: TextView
    private var pendingAction: (() -> Unit)? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Core.ensure(this)
        val ctx = this
        val streams = streams(intent)
        val text = listOfNotNull(intent.getStringExtra(Intent.EXTRA_SUBJECT), intent.getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString())
            .joinToString("\n")

        val sheet = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            val p = Ui.dp(ctx, 20)
            setPadding(p, Ui.dp(ctx, 16), p, Ui.dp(ctx, 16))
            background = Ui.rounded(ctx, getColor(R.color.surface), 24)
            isClickable = true // keep taps inside from dismissing
        }
        fun add(v: android.view.View, top: Int = 12) = sheet.addView(v, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = Ui.dp(ctx, top) })

        folder = Ui.textButton(ctx, "").apply { gravity = Gravity.START or Gravity.CENTER_VERTICAL; setPadding(0, 0, 0, 0); setOnClickListener { pickFolder(null) } }
        status = Ui.text(ctx, "meta", "")
        updateFolder()

        if (streams.isNotEmpty()) {
            add(Ui.text(ctx, "title", if (streams.size == 1) "Save shared file" else "Save ${streams.size} shared files"), 0)
            val names = streams.take(5).joinToString("\n") { u -> describe(u) } + if (streams.size > 5) "\n…and ${streams.size - 5} more" else ""
            add(Ui.text(ctx, "body", names).apply { maxLines = 6 })
            add(folder, 4)
            add(status, 0)
            action = Ui.primary(ctx, "Save").apply { setOnClickListener { ensureFolder { saveFiles(streams) } } }
        } else {
            val preview = runCatching { Core.ok(Core.preview(text, "")) }.getOrNull()
            val urls = preview?.getJSONObject("command")?.getJSONArray("urls") ?: JSONArray()
            add(Ui.text(ctx, "title", "Download"), 0)
            if (urls.length() == 0) {
                add(Ui.text(ctx, "body", "No link found in the shared text."))
                action = Ui.primary(ctx, "Close").apply { setOnClickListener { finish() } }
            } else {
                val first = urls.getString(0)
                val site = MainActivity.siteName(preview!!.getJSONArray("sites").let { if (it.isNull(0)) null else it.getString(0) })
                add(Ui.text(ctx, "body", if (urls.length() == 1) first else "${urls.length()} links").apply { maxLines = 2; ellipsize = android.text.TextUtils.TruncateAt.MIDDLE })
                add(Ui.text(ctx, "meta", site), 2)
                // Chips start from remembered preferences plus any words in the shared text ("as music").
                val parsed = preview.getJSONObject("command").getJSONObject("options")
                val opts = OptionsView(ctx, parsed) { o -> runCatching { Core.ok(Core.setPrefs(o.toString())) } }
                val links = (0 until urls.length()).joinToString(" ") { urls.getString(it) }
                if ((0 until urls.length()).any { urls.getString(it).contains("list=") }) opts.playlist.visibility = android.view.View.VISIBLE
                add(opts, 16)
                add(folder, 8)
                add(status, 0)
                action = Ui.primary(ctx, "Download").apply {
                    setOnClickListener { ensureFolder { queue(links, opts.options()) } }
                }
            }
        }
        add(action, 12)

        val scrim = FrameLayout(ctx).apply {
            setOnClickListener { finish() }
            val scroll = ScrollView(ctx).apply { addView(sheet) }
            addView(scroll, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM).apply {
                val m = Ui.dp(ctx, 8)
                setMargins(m, m, m, m)
            })
        }
        Ui.applyInsets(scrim)
        setContentView(scrim)
    }

    private fun streams(i: Intent): List<Uri> {
        @Suppress("DEPRECATION")
        return when (i.action) {
            Intent.ACTION_SEND_MULTIPLE -> i.getParcelableArrayListExtra<Uri>(Intent.EXTRA_STREAM).orEmpty()
            else -> listOfNotNull(i.getParcelableExtra<Uri>(Intent.EXTRA_STREAM))
        }
    }

    private fun meta(u: Uri): Pair<String, Long?> {
        var name: String? = null
        var size: Long? = null
        runCatching {
            contentResolver.query(u, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)?.use { c ->
                if (c.moveToFirst()) {
                    name = c.getString(0)
                    size = if (c.isNull(1)) null else c.getLong(1)
                }
            }
        }
        val fallback = "Shared file" + (MimeTypeMap.getSingleton().getExtensionFromMimeType(contentResolver.getType(u))?.let { ".$it" } ?: "")
        return (name?.takeIf { it.isNotBlank() } ?: fallback) to size
    }

    private fun describe(u: Uri): String {
        val (n, s) = meta(u)
        return if (s != null) "$n · ${MainActivity.mb(s)}" else n
    }

    private fun updateFolder() {
        folder.text = Store.folderName(this)?.let { "Save to: $it" } ?: "Choose a folder to save to"
    }

    private fun ensureFolder(then: () -> Unit) {
        if (Store.folder(this) != null) then() else pickFolder(then)
    }

    private fun pickFolder(then: (() -> Unit)?) {
        pendingAction = then
        startActivityForResult(Store.pickIntent(), 1)
    }

    @Deprecated("Platform Activity result API")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        val uri = data?.data
        if (requestCode == 1 && resultCode == RESULT_OK && uri != null) {
            Store.setFolder(this, uri)
            updateFolder()
            pendingAction?.invoke()
        }
        pendingAction = null
    }

    private fun queue(text: String, opts: JSONObject) {
        try {
            val jobs = Core.ok(Core.submit(text, opts.toString())).getJSONArray("jobs")
            DownloadWorker.kick(this)
            Toast.makeText(this, if (jobs.length() == 1) "Downloading" else "Downloading ${jobs.length()} links", Toast.LENGTH_SHORT).show()
            finish()
        } catch (e: CoreError) {
            status.text = e.message
        }
    }

    private fun saveFiles(uris: List<Uri>) {
        action.isEnabled = false
        action.alpha = 0.5f
        val tree = Store.folder(this)!!
        Thread {
            var failed = 0
            uris.forEachIndexed { i, u ->
                runOnUiThread { status.text = "Saving ${i + 1} of ${uris.size}…" }
                val (name, _) = meta(u)
                val result = JSONObject().put("title", name)
                try {
                    val dot = name.lastIndexOf('.')
                    val (stem, ext) = if (dot > 0) name.substring(0, dot) to name.substring(dot + 1) else name to ""
                    val mime = contentResolver.getType(u) ?: Saf.mimeFor(ext)
                    val out = contentResolver.openInputStream(u)!!.use { input ->
                        Saf.write(contentResolver, tree, Saf.root(tree), stem, ext, mime, input)
                    }
                    result.put("files", JSONArray().put(out.toString()))
                } catch (e: SecurityException) {
                    failed++
                    result.put("error", "The sharing app did not give access to this file. Share it again from that app.")
                } catch (e: Exception) {
                    failed++
                    result.put("error", "Could not save: ${e.message}")
                }
                runCatching { Core.ok(Core.recordImport(result.toString())) }
            }
            runOnUiThread {
                Toast.makeText(this, if (failed == 0) "Saved to ${Store.folderName(this)}" else "$failed of ${uris.size} files failed", Toast.LENGTH_LONG).show()
                finish()
            }
        }.start()
    }
}
