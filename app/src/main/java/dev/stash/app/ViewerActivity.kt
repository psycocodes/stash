package dev.download.app

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.pdf.PdfRenderer
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.ParcelFileDescriptor
import android.provider.OpenableColumns
import android.text.Html
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.BaseAdapter
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ListView
import android.widget.MediaController
import android.widget.ScrollView
import android.widget.Toast
import android.widget.VideoView
import java.io.File

/** Routes a saved file to the built-in viewer, or to another app for unsupported types. */
object Viewers {
    fun kind(mime: String?, name: String): String? {
        val ext = name.substringAfterLast('.', "").lowercase()
        return when {
            ext in setOf("md", "markdown") || mime == "text/markdown" -> "markdown"
            mime == "text/html" || ext in setOf("html", "htm") -> "html"
            mime == "application/pdf" || ext == "pdf" -> "pdf"
            mime?.startsWith("video/") == true || mime?.startsWith("audio/") == true -> "media"
            ext in setOf("mp4", "webm", "mkv", "m4a", "opus", "ogg", "mp3", "flac", "wav") -> "media"
            mime?.startsWith("text/") == true || ext in setOf("txt", "vtt", "srt", "log", "json", "csv") -> "text"
            else -> null
        }
    }

    fun name(ctx: Context, uri: Uri): String =
        runCatching {
            ctx.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c -> if (c.moveToFirst()) c.getString(0) else null }
        }.getOrNull() ?: uri.lastPathSegment?.substringAfterLast('/') ?: "file"

    fun open(ctx: Context, uri: Uri) {
        val mime = ctx.contentResolver.getType(uri)
        if (kind(mime, name(ctx, uri)) != null) {
            ctx.startActivity(Intent(ctx, ViewerActivity::class.java).setDataAndType(uri, mime).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION))
        } else {
            external(ctx, uri, mime)
        }
    }

    fun external(ctx: Context, uri: Uri, mime: String?) {
        val i = Intent(Intent.ACTION_VIEW).setDataAndType(uri, mime ?: "*/*").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        try {
            ctx.startActivity(Intent.createChooser(i, "Open with"))
        } catch (_: ActivityNotFoundException) {
            Toast.makeText(ctx, "No app can open this file", Toast.LENGTH_LONG).show()
        }
    }
}

class ViewerActivity : Activity() {
    private var pdf: PdfRenderer? = null
    private var pdfFd: ParcelFileDescriptor? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.isNavigationBarContrastEnforced = false
        window.isStatusBarContrastEnforced = false
        if (Build.VERSION.SDK_INT >= 30) window.setDecorFitsSystemWindows(false)
        val uri = intent.data ?: return finish()
        val mime = intent.type ?: contentResolver.getType(uri)
        val name = Viewers.name(this, uri)
        val ctx = this

        val bar = LinearLayout(ctx).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(Ui.dp(ctx, 4), 0, Ui.dp(ctx, 8), 0)
            addView(Ui.backButton(ctx, "Back") { finishAfterTransition() })
            addView(Ui.text(ctx, "label", name).apply {
                typeface = Ui.font(ctx, 600)
                maxLines = 2
                ellipsize = android.text.TextUtils.TruncateAt.MIDDLE
                isAccessibilityHeading = true
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            addView(Ui.textButton(ctx, "Open with").apply {
                textSize = 13f
                setOnClickListener { Viewers.external(ctx, uri, mime) }
            })
        }
        val content: View = try {
            when (Viewers.kind(mime, name)) {
                "text" -> textView(readText(uri))
                "markdown" -> web(Markdown.toHtml(readText(uri)))
                "html" -> web(readText(uri))
                "pdf" -> pdfView(uri)
                "media" -> mediaView(uri)
                else -> textView("This file type has no built-in viewer. Use Open with.")
            }
        } catch (e: Exception) {
            textView("Could not open this file: ${e.message}")
        }
        val root = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            bar.minimumHeight = Ui.dp(ctx, 56)
            addView(bar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
            addView(View(ctx).apply { setBackgroundColor(getColor(R.color.outline)) },
                LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, Ui.dp(ctx, 1)))
            addView(content, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        }
        val frame = FrameLayout(ctx).apply { addView(root) }
        Ui.applyInsets(frame)
        setContentView(frame)
    }

    override fun onDestroy() {
        pdf?.close()
        pdfFd?.close()
        super.onDestroy()
    }

    private fun readText(uri: Uri): String {
        val limit = 4 * 1024 * 1024
        val bytes = contentResolver.openInputStream(uri)!!.use { s -> s.readNBytes(limit + 1) }
        val text = String(bytes, 0, minOf(bytes.size, limit), Charsets.UTF_8)
        return if (bytes.size > limit) "$text\n\n[Truncated at 4 MB. Use Open with for the full file.]" else text
    }

    private fun textView(s: String) = ScrollView(this).apply {
        addView(Ui.text(context, "body", s).apply {
            setTextIsSelectable(true)
            val p = Ui.dp(context, 20)
            setPadding(p, p, p, p)
        })
    }

    /**
     * Untrusted HTML: no JavaScript, no file/content access, no network, no navigation.
     * Every subresource request is answered with an empty response.
     */
    private fun web(html: String) = WebView(this).apply {
        settings.javaScriptEnabled = false
        settings.allowFileAccess = false
        settings.allowContentAccess = false
        settings.blockNetworkLoads = true
        settings.domStorageEnabled = false
        settings.setSupportMultipleWindows(false)
        settings.javaScriptCanOpenWindowsAutomatically = false
        setBackgroundColor(getColor(R.color.bg))
        webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest) = true
            // The document itself is our inline data; every subresource it asks for is refused.
            override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest) =
                if (request.isForMainFrame) null
                else WebResourceResponse("text/plain", "utf-8", 403, "Blocked", emptyMap(), java.io.ByteArrayInputStream(ByteArray(0)))
        }
        loadDataWithBaseURL(null, html, "text/html", "utf-8", null)
    }

    private fun pdfView(uri: Uri): View {
        val fd = contentResolver.openFileDescriptor(uri, "r") ?: throw IllegalStateException("cannot read file")
        val seekable = runCatching { android.system.Os.lseek(fd.fileDescriptor, 0, android.system.OsConstants.SEEK_SET); true }.getOrDefault(false)
        pdfFd = if (seekable) fd else {
            // Streams that cannot seek (some share providers) are copied to cache first.
            val tmp = File(cacheDir, "view.pdf")
            ParcelFileDescriptor.AutoCloseInputStream(fd).use { i -> tmp.outputStream().use { i.copyTo(it) } }
            ParcelFileDescriptor.open(tmp, ParcelFileDescriptor.MODE_READ_ONLY)
        }
        val r = PdfRenderer(pdfFd!!).also { pdf = it }
        val width = resources.displayMetrics.widthPixels
        return ListView(this).apply {
            divider = null
            setBackgroundColor(getColor(R.color.surface_2))
            adapter = object : BaseAdapter() {
                override fun getCount() = r.pageCount
                override fun getItem(p: Int) = p
                override fun getItemId(p: Int) = p.toLong()
                override fun getView(p: Int, convert: View?, parent: ViewGroup): View {
                    val iv = convert as? ImageView ?: ImageView(context).apply {
                        adjustViewBounds = true
                        setPadding(0, 0, 0, Ui.dp(context, 8))
                        contentDescription = "PDF page"
                    }
                    synchronized(r) {
                        r.openPage(p).use { page ->
                            val h = (width.toFloat() * page.height / page.width).toInt()
                            val bmp = Bitmap.createBitmap(width, h, Bitmap.Config.ARGB_8888)
                            bmp.eraseColor(Color.WHITE)
                            page.render(bmp, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
                            iv.setImageBitmap(bmp)
                        }
                    }
                    return iv
                }
            }
        }
    }

    private fun mediaView(uri: Uri): View {
        val frame = FrameLayout(this).apply { setBackgroundColor(Color.BLACK) }
        val video = VideoView(this)
        frame.addView(video, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.CENTER))
        val controls = MediaController(this)
        controls.setAnchorView(frame)
        video.setMediaController(controls)
        video.setVideoURI(uri)
        video.setOnPreparedListener { video.start(); controls.show(0) }
        video.setOnErrorListener { _, _, _ ->
            Toast.makeText(this, "This device cannot play the file here. Try Open with.", Toast.LENGTH_LONG).show()
            true
        }
        return frame
    }
}

/** Small CommonMark subset rendered to escaped HTML for the sandboxed WebView. */
object Markdown {
    private fun esc(s: String) = Html.escapeHtml(s)

    private fun inline(s: String): String {
        var t = esc(s)
        t = Regex("`([^`]+)`").replace(t) { "<code>${it.groupValues[1]}</code>" }
        t = Regex("\\*\\*([^*]+)\\*\\*").replace(t) { "<strong>${it.groupValues[1]}</strong>" }
        t = Regex("(?<![*\\w])\\*([^*]+)\\*(?!\\*)").replace(t) { "<em>${it.groupValues[1]}</em>" }
        t = Regex("\\[([^\\]]+)]\\(([^)\\s]+)\\)").replace(t) { "<a href=\"${it.groupValues[2]}\">${it.groupValues[1]}</a>" }
        return t
    }

    fun toHtml(md: String): String {
        val out = StringBuilder()
        var para = mutableListOf<String>()
        var list: String? = null
        var code = false
        fun flush() {
            if (para.isNotEmpty()) out.append("<p>").append(para.joinToString(" ") { inline(it) }).append("</p>\n")
            para = mutableListOf()
        }
        fun closeList() {
            list?.let { out.append("</$it>\n") }
            list = null
        }
        for (raw in md.lines()) {
            val line = raw.trimEnd()
            if (line.trimStart().startsWith("```")) {
                flush(); closeList()
                out.append(if (code) "</code></pre>\n" else "<pre><code>")
                code = !code
                continue
            }
            if (code) {
                out.append(esc(raw)).append('\n')
                continue
            }
            val h = Regex("^(#{1,6})\\s+(.*)").find(line)
            val ul = Regex("^\\s*[-*+]\\s+(.*)").find(line)
            val ol = Regex("^\\s*\\d+[.)]\\s+(.*)").find(line)
            when {
                line.isBlank() -> { flush(); closeList() }
                h != null -> { flush(); closeList(); val n = h.groupValues[1].length; out.append("<h$n>${inline(h.groupValues[2])}</h$n>\n") }
                ul != null || ol != null -> {
                    flush()
                    val tag = if (ul != null) "ul" else "ol"
                    if (list != tag) { closeList(); out.append("<$tag>\n"); list = tag }
                    out.append("<li>${inline((ul ?: ol)!!.groupValues[1])}</li>\n")
                }
                line.startsWith(">") -> { flush(); closeList(); out.append("<blockquote>${inline(line.removePrefix(">").trim())}</blockquote>\n") }
                Regex("^(-{3,}|\\*{3,})$").matches(line.trim()) -> { flush(); closeList(); out.append("<hr>\n") }
                else -> para.add(line.trim())
            }
        }
        flush(); closeList()
        if (code) out.append("</code></pre>\n")
        val css = "body{font:16px/1.6 sans-serif;max-width:70ch;margin:20px auto;padding:0 20px;color:#F2F2F0;background:#111}" +
            "a{color:#F2F2F0;text-underline-offset:3px}" +
            "pre{overflow-x:auto;padding:12px;border-radius:12px;background:#232323}code{font-family:monospace}" +
            "blockquote{margin:0;padding-left:12px;border-left:1px solid #8A8A8A;color:#A3A3A3}h1,h2,h3{line-height:1.25;margin:1.4em 0 .5em}"
        return "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><style>$css</style></head><body>$out</body></html>"
    }
}
