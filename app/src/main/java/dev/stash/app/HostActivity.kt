package dev.stash.app

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.app.NotificationManager
import android.content.ActivityNotFoundException
import android.content.ClipData
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.SystemClock
import android.provider.Settings
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import android.view.WindowInsets
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import android.widget.Toast
import android.window.OnBackInvokedCallback
import android.window.OnBackInvokedDispatcher
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import androidx.webkit.WebViewAssetLoader
import org.json.JSONObject
import java.io.ByteArrayInputStream

/**
 * The app's screens (onboarding, Home, Download page, Queue, Vault, Settings): the static bundle
 * from `web/app/`, packaged as assets under `ui/` and shown in a locked-down WebView. The bundle
 * talks to the engine through [StashBridge]. The share sheet stays native ([ShareActivity]).
 */
class HostActivity : Activity() {
    private lateinit var web: WebView
    private lateinit var frame: FrameLayout
    private lateinit var bridge: StashBridge
    private var backCallback: OnBackInvokedCallback? = null
    @Volatile private var pageReady = false
    /** The first screen is on the glass: the system splash can go. */
    @Volatile private var pagePainted = false

    /** Where the web app should open: `{screen, job?, text?}`, consumed by the bridge's `launch`. */
    @Volatile private var launch: JSONObject? = null

    /** Shared text carried through onboarding from the share sheet's "Set it up"; returned when setup ends. */
    private var pendingShare: String? = null
    private var waitingForSettings = false

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        // The system splash (dotted arrow) stays until the first screen is drawn, at most 1.5 s, then cuts
        // to the page's own first frame, which has the same arrow in the same place.
        val splashUntil = SystemClock.uptimeMillis() + 1500
        installSplashScreen().apply {
            setKeepOnScreenCondition { !pagePainted && SystemClock.uptimeMillis() < splashUntil }
            setOnExitAnimationListener { it.remove() }
        }
        super.onCreate(savedInstanceState)
        window.isNavigationBarContrastEnforced = false
        window.isStatusBarContrastEnforced = false
        @Suppress("DEPRECATION")
        window.statusBarColor = Color.TRANSPARENT
        @Suppress("DEPRECATION")
        window.navigationBarColor = Color.TRANSPARENT
        if (Build.VERSION.SDK_INT >= 30) window.setDecorFitsSystemWindows(false) else {
            @Suppress("DEPRECATION")
            window.decorView.systemUiVisibility = View.SYSTEM_UI_FLAG_LAYOUT_STABLE or
                View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
        }
        Core.ensure(this)

        pendingShare = savedInstanceState?.getString(STATE_SHARE)
        launch = savedInstanceState?.getString(STATE_LAUNCH)?.let { runCatching { JSONObject(it) }.getOrNull() }
        if (savedInstanceState == null) readIntent(intent)

        frame = FrameLayout(this).apply { setBackgroundColor(BG) }
        // Known before the first load, so the page never starts inset and then jumps to full screen.
        val index = runCatching { assets.open("ui/index.html").bufferedReader().use { it.readText() } }.getOrNull()
        pageHandlesInsets = index?.contains("name=\"stash-insets\" content=\"css\"") == true
        web = PageView(this).apply {
            setBackgroundColor(BG)
            overScrollMode = View.OVER_SCROLL_NEVER
            isVerticalScrollBarEnabled = false
            isHorizontalScrollBarEnabled = false
        }
        lockDown(web.settings)
        bridge = StashBridge(this, web)
        web.addJavascriptInterface(bridge, "StashNative")
        web.webViewClient = Client(WebViewAssetLoader.Builder()
            .setDomain(DOMAIN)
            .addPathHandler("/assets/", WebViewAssetLoader.AssetsPathHandler(this))
            .build())
        frame.addView(web, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        frame.setOnApplyWindowInsetsListener { _, insets ->
            applyInsets(insets)
            // A page that lays itself out gets the sizes as CSS only: the WebView must not apply them again.
            when {
                !pageHandlesInsets -> insets
                Build.VERSION.SDK_INT >= 30 -> WindowInsets.CONSUMED
                else -> @Suppress("DEPRECATION") insets.consumeSystemWindowInsets()
            }
        }
        setContentView(frame)
        frame.requestApplyInsets()

        if (Build.VERSION.SDK_INT >= 33) {
            backCallback = OnBackInvokedCallback { goBack() }.also {
                onBackInvokedDispatcher.registerOnBackInvokedCallback(OnBackInvokedDispatcher.PRIORITY_DEFAULT, it)
            }
        }

        val restored = savedInstanceState?.let { web.restoreState(it) } != null
        if (!restored) {
            // Without a bundle (web/app not built into this APK) the host stays a plain dark page.
            if (index != null) web.loadUrl(START_URL + (synchronized(this) { launch }?.let(::hashFor) ?: ""))
        }
    }

    private fun lockDown(s: WebSettings) {
        s.javaScriptEnabled = true
        s.domStorageEnabled = true
        s.allowFileAccess = false
        s.allowContentAccess = false
        @Suppress("DEPRECATION")
        s.allowFileAccessFromFileURLs = false
        @Suppress("DEPRECATION")
        s.allowUniversalAccessFromFileURLs = false
        s.mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
        s.setSupportMultipleWindows(false)
        s.javaScriptCanOpenWindowsAutomatically = false
        s.setGeolocationEnabled(false)
        s.mediaPlaybackRequiresUserGesture = true
        s.cacheMode = WebSettings.LOAD_NO_CACHE
        s.textZoom = 100
    }

    /**
     * The window is edge to edge. A page that draws under the system bars itself says so with
     * `<meta name="stash-insets" content="css">` (or `window.__stashHandlesInsets = true`) and reads the
     * bar and keyboard sizes from `--safe-top/right/bottom/left/keyboard`. Otherwise the host keeps the
     * page clear of the bars and the keyboard, and paints the bars in the page's own background colour.
     */
    private fun applyInsets(insets: WindowInsets) {
        val d = resources.displayMetrics.density
        val bars: IntArray
        val ime: Int
        if (Build.VERSION.SDK_INT >= 30) {
            val i = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
            bars = intArrayOf(i.left, i.top, i.right, i.bottom)
            ime = insets.getInsets(WindowInsets.Type.ime()).bottom
        } else {
            @Suppress("DEPRECATION")
            val system = intArrayOf(insets.systemWindowInsetLeft, insets.systemWindowInsetTop, insets.systemWindowInsetRight, insets.systemWindowInsetBottom)
            val cut = insets.displayCutout
            // Android 10 has no keyboard inset of its own: it is what the bottom grew by over the bars.
            @Suppress("DEPRECATION")
            val stable = insets.stableInsetBottom
            ime = if (system[3] > stable) system[3] else 0
            bars = intArrayOf(
                maxOf(system[0], cut?.safeInsetLeft ?: 0), maxOf(system[1], cut?.safeInsetTop ?: 0),
                maxOf(system[2], cut?.safeInsetRight ?: 0), maxOf(if (ime > 0) stable else system[3], cut?.safeInsetBottom ?: 0),
            )
        }
        val (l, t, r, b) = bars
        // The keyboard covers the navigation bar, so with it up only the keyboard is left at the bottom.
        safeArea = JSONObject().put("top", t / d).put("right", r / d).put("bottom", if (ime > 0) 0 else b / d)
            .put("left", l / d).put("keyboard", ime / d)
        barInsets = intArrayOf(l, t, r, maxOf(b, ime))
        layoutForInsets()
        pushInsets()
    }

    private var barInsets = IntArray(4)
    @Volatile private var pageHandlesInsets = false

    private fun layoutForInsets() {
        val (l, t, r, b) = if (pageHandlesInsets) listOf(0, 0, 0, 0) else barInsets.toList()
        val lp = web.layoutParams as? FrameLayout.LayoutParams ?: return
        if (lp.leftMargin != l || lp.topMargin != t || lp.rightMargin != r || lp.bottomMargin != b) {
            lp.setMargins(l, t, r, b)
            web.layoutParams = lp
        }
    }

    /** After a load: does the page handle insets, and which background does it paint? */
    private fun readPageChrome() {
        val js = "(function(){var m=document.querySelector('meta[name=stash-insets]');" +
            "var e=document.getElementById('app')||document.body;" +
            "return JSON.stringify({own:!!(window.__stashHandlesInsets||(m&&m.content==='css')),bg:e?getComputedStyle(e).backgroundColor:''})})()"
        web.evaluateJavascript(js) { raw ->
            val o = runCatching { JSONObject(JSONObject("{\"v\":$raw}").getString("v")) }.getOrNull() ?: return@evaluateJavascript
            pageHandlesInsets = o.optBoolean("own")
            BridgeJson.cssColour(o.optString("bg"))?.let { frame.setBackgroundColor(it) }
            layoutForInsets()
            pushInsets()
        }
    }

    private var safeArea: JSONObject = JSONObject().put("top", 0).put("right", 0).put("bottom", 0).put("left", 0).put("keyboard", 0)

    private fun pushInsets() {
        if (!pageReady) return
        val a = safeArea
        val js = "(function(a){var s=document.documentElement.style;" +
            "['top','right','bottom','left','keyboard'].forEach(function(k){s.setProperty('--safe-'+k,a[k]+'px')});" +
            "window.__stashInsets=a;window.dispatchEvent(new Event('stashinsets'))})($a)"
        web.evaluateJavascript(js, null)
    }

    /** A landscape keyboard must not swap the page for its own full screen editor. */
    private class PageView(ctx: Context) : WebView(ctx) {
        override fun onCreateInputConnection(outAttrs: EditorInfo): InputConnection? =
            super.onCreateInputConnection(outAttrs).also { outAttrs.imeOptions = outAttrs.imeOptions or EditorInfo.IME_FLAG_NO_EXTRACT_UI }
    }

    private inner class Client(private val loader: WebViewAssetLoader) : WebViewClient() {
        override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? {
            // Only the bundle: a missing file is a 404 here, never a network request. No remote content:
            // everything the screens show comes from the bundle or the bridge.
            if (request.url.host == DOMAIN) return loader.shouldInterceptRequest(request.url) ?: refuse(404, "Not Found")
            return refuse(403, "Forbidden")
        }

        private fun refuse(code: Int, reason: String) =
            WebResourceResponse("text/plain", "utf-8", code, reason, emptyMap(), ByteArrayInputStream(ByteArray(0)))

        override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
            val url = request.url
            if (url.scheme == "https" && url.host == DOMAIN) return false
            // A link the user tapped opens in their browser; nothing else may navigate the host.
            if (request.isForMainFrame && request.hasGesture() && (url.scheme == "https" || url.scheme == "http")) {
                runCatching { startActivity(Intent(Intent.ACTION_VIEW, url).addCategory(Intent.CATEGORY_BROWSABLE)) }
            }
            return true
        }

        override fun onPageFinished(view: WebView, url: String) {
            pageReady = true
            view.postVisualStateCallback(0, object : WebView.VisualStateCallback() {
                override fun onComplete(requestId: Long) {
                    pagePainted = true
                }
            })
            readPageChrome()
            pushInsets()
            deliverLaunch()
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        readIntent(intent)
        deliverLaunch()
    }

    private fun readIntent(i: Intent?) {
        when (i?.action) {
            ACTION_QUEUE -> launch = JSONObject().put("screen", "queue").apply {
                i.getLongExtra(EXTRA_JOB_ID, -1L).takeIf { it >= 0 }?.let { put("job", it) }
                i.getStringExtra(EXTRA_SECTION)?.let { put("section", it) }
            }
            ACTION_SETUP -> {
                pendingShare = i.getStringExtra(Intent.EXTRA_TEXT)
                launch = JSONObject().put("screen", "onboarding")
            }
            Intent.ACTION_SEND -> i.getStringExtra(Intent.EXTRA_TEXT)?.let { launch = JSONObject().put("screen", "home").put("text", it) }
            else -> if (!AppSettings.onboarded(this)) launch = JSONObject().put("screen", "onboarding")
        }
    }

    /** The web app's hash route for a destination (`#/queue`, `#/job/<id>`, `#/home`); onboarding has none. */
    private fun hashFor(l: JSONObject): String? = when (l.optString("screen")) {
        "queue" -> if (l.has("job")) "#/job/${l.getLong("job")}" else if (l.optString("section") == "needs") "#/queue/needs" else "#/queue"
        "home" -> "#/home"
        else -> null
    }

    /** The bridge's `launch()`: where to open, once. */
    fun takeLaunch(): JSONObject? = synchronized(this) { launch.also { launch = null } }

    /**
     * Tell an already loaded page about a new destination: `window.__stashOpen(l)` when the page has
     * it, else its hash route (only once setup is done, so onboarding is never interrupted). The page
     * may also pull it with the bridge's `launch()`.
     */
    private fun deliverLaunch() {
        if (!pageReady) return
        val l = synchronized(this) { launch } ?: return
        val hash = if (AppSettings.onboarded(this)) hashFor(l) else null
        val js = "(function(l,h){if(window.__stashOpen){window.__stashOpen(l);return true}" +
            "if(h){if(location.hash!==h)location.hash=h;return true}return false})($l,${JSONObject.quote(hash ?: "")})"
        web.evaluateJavascript(js) { took ->
            if (took == "true") synchronized(this) { if (launch === l) launch = null }
        }
    }

    /** Onboarding finished. If setup started from the share sheet, go back to it with the same links. */
    fun onOnboarded() {
        val text = pendingShare ?: return
        pendingShare = null
        val share = Intent(this, ShareActivity::class.java)
            .setAction(Intent.ACTION_SEND)
            .setType("text/plain")
            .putExtra(Intent.EXTRA_TEXT, text)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        startActivity(share)
        finish()
    }

    private fun goBack() {
        if (!pageReady) {
            finish()
            return
        }
        web.evaluateJavascript("(function(){try{return !!(window.__stashBack&&window.__stashBack())}catch(e){return false}})()") { handled ->
            if (handled != "true") finish()
        }
    }

    @Deprecated("Platform Back API on Android 12 and below")
    override fun onBackPressed() = goBack()

    fun versionName(): String = runCatching { packageManager.getPackageInfo(packageName, 0).versionName }.getOrNull() ?: ""

    /** Home's arrow: the same popup that sharing a link opens. */
    fun openSheet(text: String) = startActivity(
        Intent(this, ShareActivity::class.java).setAction(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, text),
    )

    fun openFile(uri: Uri, rel: String) {
        val ext = rel.substringAfterLast('.', "")
        val view = Intent(Intent.ACTION_VIEW).setDataAndType(uri, Saf.mimeFor(ext))
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        try {
            startActivity(view)
        } catch (_: ActivityNotFoundException) {
            throw CoreError("No app on this phone opens .$ext files")
        }
    }

    /** The share sheet with the saved file itself; the chosen app may read this one file. */
    fun shareFile(uri: Uri, rel: String) {
        val send = Intent(Intent.ACTION_SEND).setType(Saf.mimeFor(rel.substringAfterLast('.', "")))
            .putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        send.clipData = ClipData.newRawUri(rel.substringAfterLast('/'), uri)
        startActivity(Intent.createChooser(send, null)
            // Sharing a saved file back into stash would do nothing.
            .putExtra(Intent.EXTRA_EXCLUDE_COMPONENTS, arrayOf(ComponentName(this, ShareActivity::class.java))))
    }

    /** A mail draft the person reads and sends themselves. */
    fun compose(kind: String, body: String) {
        val mail = Intent(Intent.ACTION_SENDTO, Uri.parse("mailto:"))
            .putExtra(Intent.EXTRA_SUBJECT, "stash $kind").putExtra(Intent.EXTRA_TEXT, body)
        try {
            startActivity(mail)
        } catch (_: ActivityNotFoundException) {
            throw CoreError("No email app on this phone")
        }
    }

    /** Android's own page for what stash cannot switch itself: battery use and notification channels. */
    fun openSystem(kind: String) {
        val intent = when (kind) {
            "battery" -> Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null))
            "notifications" -> Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, packageName)
            else -> throw CoreError("Unknown settings page $kind")
        }
        try {
            startActivity(intent)
        } catch (_: ActivityNotFoundException) {
            throw CoreError("Open Android's settings for stash from your phone")
        }
    }

    // Permissions -------------------------------------------------------------------------------

    fun permissionState(kind: String): String = when (kind) {
        "notifications" -> notificationState()
        "storage" -> when {
            Store.folder(this) != null -> "granted"
            // The default base folder (Downloads/Stash) needs no permission; a lost grant does.
            Store.needsShareFolder(this) -> "denied"
            else -> "granted"
        }
        else -> throw CoreError("Unknown permission $kind")
    }

    private fun notificationState(): String {
        val enabled = getSystemService(NotificationManager::class.java).areNotificationsEnabled()
        val granted = Build.VERSION.SDK_INT < 33 ||
            checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED
        if (enabled && granted) return "granted"
        if (Build.VERSION.SDK_INT >= 33 && !granted) {
            val asked = getSharedPreferences("settings", MODE_PRIVATE).getBoolean("askedNotifications", false)
            if (!asked || shouldShowRequestPermissionRationale(Manifest.permission.POST_NOTIFICATIONS)) return "ask"
        }
        return "denied"
    }

    /** Start asking; returns false when there is nothing to show (the answer is the current state). */
    fun requestPermission(kind: String): Boolean = when (kind) {
        "notifications" -> when (notificationState()) {
            "ask" -> {
                getSharedPreferences("settings", MODE_PRIVATE).edit().putBoolean("askedNotifications", true).apply()
                requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), REQ_NOTIFICATIONS)
                true
            }
            "denied" -> {
                // Android no longer shows the prompt: its own notification settings are the way back.
                waitingForSettings = true
                runCatching {
                    startActivity(Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, packageName))
                }.isSuccess.also { if (!it) waitingForSettings = false }
            }
            else -> false
        }
        "storage" -> {
            @Suppress("DEPRECATION")
            startActivityForResult(Store.pickIntent(), REQ_STORAGE)
            true
        }
        else -> throw CoreError("Unknown permission $kind")
    }

    fun chooseFolder() {
        try {
            @Suppress("DEPRECATION")
            startActivityForResult(Store.pickIntent(), REQ_FOLDER)
        } catch (_: ActivityNotFoundException) {
            Toast.makeText(this, "No folder picker on this phone", Toast.LENGTH_SHORT).show()
            bridge.folderResult(null)
        }
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode == REQ_NOTIFICATIONS) bridge.permissionResult()
    }

    @Deprecated("Platform Activity result API")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        @Suppress("DEPRECATION")
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode != REQ_FOLDER && requestCode != REQ_STORAGE) return
        val uri = data?.data
        val chosen = resultCode == RESULT_OK && uri != null && runCatching { Store.setFolder(this, uri) }.isSuccess
        if (chosen) DownloadWorker.kick(this) // finish anything that waited for a folder
        if (requestCode == REQ_FOLDER) bridge.folderResult(if (chosen) Store.folderName(this) else null)
        else bridge.permissionResult()
    }

    override fun onResume() {
        super.onResume()
        if (waitingForSettings) {
            waitingForSettings = false
            bridge.permissionResult()
        }
        ShareProbe.cleanupOrphanedDrafts(applicationContext)
        DownloadWorker.kickIfWork(this)
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        web.saveState(outState)
        pendingShare?.let { outState.putString(STATE_SHARE, it) }
        synchronized(this) { launch }?.let { outState.putString(STATE_LAUNCH, it.toString()) }
    }

    override fun onDestroy() {
        if (Build.VERSION.SDK_INT >= 33) backCallback?.let { onBackInvokedDispatcher.unregisterOnBackInvokedCallback(it) }
        bridge.close()
        web.removeJavascriptInterface("StashNative")
        web.destroy()
        super.onDestroy()
    }

    companion object {
        const val DOMAIN = WebViewAssetLoader.DEFAULT_DOMAIN
        const val START_URL = "https://$DOMAIN/assets/ui/index.html"
        const val ACTION_QUEUE = ShareProbe.QUEUE
        const val ACTION_SETUP = "dev.stash.app.SETUP"
        const val EXTRA_JOB_ID = "jobId"
        const val EXTRA_SECTION = "section"
        private const val STATE_SHARE = "pendingShare"
        private const val STATE_LAUNCH = "launch"
        private const val REQ_NOTIFICATIONS = 11
        private const val REQ_FOLDER = 12
        private const val REQ_STORAGE = 13
        private val BG = Color.parseColor("#0e0e0e")

        /** Open onboarding carrying the shared text; setup returns to the share sheet with it. */
        fun setupIntent(ctx: android.content.Context, sharedText: String): Intent =
            Intent(ctx, HostActivity::class.java).setAction(ACTION_SETUP).putExtra(Intent.EXTRA_TEXT, sharedText)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP)
    }
}
