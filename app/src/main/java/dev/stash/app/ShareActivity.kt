package dev.stash.app

import android.Manifest
import android.animation.Animator
import android.animation.ArgbEvaluator
import android.animation.AnimatorListenerAdapter
import android.animation.ValueAnimator
import android.app.Activity
import android.app.ActivityOptions
import android.app.AlertDialog
import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Outline
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.provider.Settings
import android.text.InputType
import android.text.TextUtils
import android.view.Gravity
import android.view.MotionEvent
import android.view.VelocityTracker
import android.view.View
import android.view.ViewConfiguration
import android.view.ViewGroup
import android.view.ViewOutlineProvider
import android.view.ViewTreeObserver
import android.view.WindowInsets
import android.view.WindowManager
import android.view.accessibility.AccessibilityManager
import android.view.animation.DecelerateInterpolator
import android.view.animation.LinearInterpolator
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.window.OnBackInvokedDispatcher
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.math.roundToLong

/** Share entry point, with a single card from the first frame through queue hand-off. */
internal enum class ShareSheetPage { SHEET, CUSTOMIZE, CHOOSER, ONE_ITEM, PART, STOP_AFTER }

private typealias Page = ShareSheetPage

class ShareActivity : Activity() {
    private enum class Action { STASH, ANYWAY, NOTIFY }

    private class Flow(var request: ShareRequest) {
        var started = SystemClock.elapsedRealtime()
        var preview: Result<ShareSnapshot>? = null
        var settings: ShareSettings? = null
        var selected: Set<Int>? = null
        var page = Page.SHEET
        var chooserReturnPage = Page.SHEET
        var oneItemReturnPage = Page.CHOOSER
        var oneItemIndex: Int? = null
        var landscapeTab = StashLandscapeT4.Tab.DOWNLOAD
        val itemOverrides = mutableMapOf<Int, ShareSettings>()
        var slow = false
        var busy = false
        var error: String? = null
        var receipt: ShareReceipt? = null
        var addedLabel: String? = null
        var deferred = false
        var loadingFormat = LoadingFormatPreset.DEFAULT
        val loadingUrls: List<String> = if (request.hasAttachments) emptyList() else extractShareUrls(request.text)
        val loadingLooksPlaylist: Boolean = loadingUrls.any(::looksLikePlaylistUrl)
        var thumbnail: Bitmap? = null
        var thumbnailPending = false
        var waitingForFolder: Action? = null
        var waitingForNotifications: Action? = null
        var askedForNotifications = false
        val draftLock = Any()
        var draft = ShareProbe.DraftSession(request.id)
        var update: (() -> Unit)? = null

        fun itemSettings(index: Int): ShareSettings = itemOverrides[index] ?: (settings ?: ShareSettings())

        fun accept(result: Result<ShareSnapshot>) {
            if (preview != null) return
            preview = result
            result.getOrNull()?.let { snapshot ->
                if (settings == null) settings = applyLoadingFormat(snapshot, loadingFormat)
                selected = selected?.intersect(snapshot.selected) ?: snapshot.selected
                snapshot.thumbnail?.let { url ->
                    thumbnailPending = true
                    StashThumbnails.load(url) { image ->
                        thumbnail = image
                        thumbnailPending = false
                        update?.invoke()
                    }
                }
            }
            update?.invoke()
        }
    }

    private enum class DragMode { IDLE, DRAG }

    private lateinit var flow: Flow
    private val ui = Handler(Looper.getMainLooper())
    private val reduceMotion get() = AppSettings.reducedMotion(this)
    private val isLandscape: Boolean
        get() = resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE &&
            resources.configuration.screenWidthDp >= 560
    private lateinit var root: FrameLayout
    private lateinit var host: SheetHost
    private lateinit var sheetShell: SheetShell
    private lateinit var sheet: ScrollView
    private lateinit var pane: LinearLayout
    private lateinit var grab: FrameLayout
    private lateinit var card: StashCard
    private var strip: StashStrip? = null
    private var landscapeStrip: StashLandscapeStrip? = null
    private lateinit var formatRow: StashFormatRow
    private lateinit var stripFrame: FrameLayout
    private lateinit var footerRow: LinearLayout
    private lateinit var footer: TextView
    private lateinit var customizeButton: TextView
    private lateinit var actionSlot: FrameLayout
    private lateinit var actionBar: StashSplitActionBar
    private val action: StashActionButton get() = actionBar.single
    private lateinit var menus: StashMenus
    private lateinit var scrim: View
    private lateinit var morphProxy: StashMorphProxyView
    private var detail: StashDetail? = null
    private var chooser: StashChooser? = null
    private var customize: StashCustomize? = null
    private var oneItem: StashOneItem? = null
    private var partView: StashPartView? = null
    private var stopAfterView: StashStopAfterView? = null
    private var landscapeT4: StashLandscapeT4? = null
    private var morphActive = false
    private var expandAnimator: ValueAnimator? = null
    private var dismissAnimator: ValueAnimator? = null
    private var stripAnimator: ValueAnimator? = null
    private var entryAnimator: ValueAnimator? = null
    private var flyAnimator: ValueAnimator? = null
    private var openAnimator: ValueAnimator? = null
    private var flyPill: StashFlyPillView? = null
    private var pendingExpandOnLayout: View.OnLayoutChangeListener? = null
    private var pendingExpandPreDraw: ViewTreeObserver.OnPreDrawListener? = null
    private val morphEase = DecelerateInterpolator()
    private var shownPageHeight = 0f
    private var pageHeightTarget = 0f
    private var heightAnimator: ValueAnimator? = null
    private var expandProgress = 0f
    private var dismissOffset = 0f
    private var stripOffset = 0f
    private var openPull = 0f
    private var dragMode = DragMode.IDLE
    private var dismissing = false
    private var previewDrawn = false
    private var shownCompletion = false
    private var drawnThumbnail: Bitmap? = null
    private var waitForThumbnailUntil = 0L
    private var topInset = 0
    private var bottomInset = 0
    private var handoff = false
    private var animateReady = false
    private var firstLayoutCompleted = false
    private var pendingReadyEntry = false
    private val touchSlop by lazy { ViewConfiguration.get(this).scaledTouchSlop }

    private val snapshot: ShareSnapshot? get() = flow.preview?.getOrNull()
    private val settings: ShareSettings get() = flow.settings ?: ShareSettings()
    private val selected: Set<Int> get() = flow.selected.orEmpty()

    /** Before setup, the share goes to [WelcomeShareActivity] and this activity shows nothing. */
    private var forwarded = false

    @Suppress("DEPRECATION")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (savedInstanceState == null && lastNonConfigurationInstance == null && intent.action != ShareProbe.READY &&
            !AppSettings.onboarded(this)) {
            forwarded = true
            // The copy keeps the shared text and any attachments, and passes on the read grant.
            startActivity(Intent(intent).setClass(this, WelcomeShareActivity::class.java)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION))
            finish()
            return
        }
        window.clearFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
        window.setWindowAnimations(0)
        if (Build.VERSION.SDK_INT >= 34) {
            overrideActivityTransition(OVERRIDE_TRANSITION_CLOSE, 0, 0)
        }
        window.isNavigationBarContrastEnforced = false
        window.isStatusBarContrastEnforced = false
        if (Build.VERSION.SDK_INT >= 30) window.setDecorFitsSystemWindows(false) else {
            window.decorView.systemUiVisibility = View.SYSTEM_UI_FLAG_LAYOUT_STABLE or
                View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
        }
        window.sharedElementExitTransition = Ui.cardTransition()
        window.sharedElementReenterTransition = Ui.cardTransition()

        val retained = lastNonConfigurationInstance as? Flow
        flow = retained ?: Flow(ShareProbe.request(intent)).also { restore(it, savedInstanceState) }
        ShareProbe.markFlowActive(flow.request.id)
        ShareProbe.cleanupOrphanedDrafts(applicationContext)
        buildSheet()
        flow.update = ::render
        if (Build.VERSION.SDK_INT >= 33) {
            onBackInvokedDispatcher.registerOnBackInvokedCallback(OnBackInvokedDispatcher.PRIORITY_DEFAULT, ::back)
        }
        if (retained == null) {
            if (intent.action == ShareProbe.READY) {
                pendingReadyEntry = true
                sheetShell.visibility = View.INVISIBLE
                scrim.alpha = 0f
                firstLayoutCompleted = true
            } else enter()
            startProbe(flow)
        } else {
            firstLayoutCompleted = true
            animateReady = flow.preview == null
            render()
        }
        scheduleSlowState()
    }

    private fun buildSheet() {
        val landscape = isLandscape
        root = FrameLayout(this)
        scrim = View(this).apply {
            setBackgroundColor(0x9E000000.toInt())
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            setOnClickListener { back() }
        }
        root.addView(scrim, FrameLayout.LayoutParams(-1, -1))
        host = SheetHost(this)
        root.addView(host, FrameLayout.LayoutParams(-1, -1))
        menus = StashMenus(root)
        pane = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            clipChildren = false
            clipToPadding = false
        }
        grab = FrameLayout(this).apply {
            addView(View(context).apply { background = Ui.rounded(context, 0xFF6A6A6A.toInt(), 2) },
                FrameLayout.LayoutParams(dp(36), dp(4), Gravity.CENTER))
        }
        card = StashCard(this).apply {
            compactLandscape = landscape
            deck = if (flow.request.hasAttachments) flow.request.attachments.size > 1
                else flow.loadingUrls.size > 1 || flow.loadingLooksPlaylist
        }
        formatRow = StashFormatRow(this) { preset ->
            flow.loadingFormat = preset
        }.apply {
            setPreset(flow.loadingFormat)
            visibility = View.GONE
        }
        footer = stashText(this, "Looking at the link…", if (landscape) 12 else 13, R.color.muted).apply {
            gravity = Gravity.CENTER_VERTICAL
            maxLines = if (landscape) 1 else 3
            ellipsize = TextUtils.TruncateAt.END
            accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        }
        customizeButton = stashText(this, "Customize ›", if (landscape) 13 else 14, weight = 500).apply {
            setPadding(dp(8), 0, 0, 0)
            gravity = Gravity.CENTER_VERTICAL
            isFocusable = true
            visibility = View.GONE
            setOnClickListener { openCustomizeOrItemsFromFooter() }
        }
        footerRow = LinearLayout(this).apply {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = dp(48)
            setPadding(dp(4), 0, dp(4), 0)
            addView(footer, LinearLayout.LayoutParams(0, -2, 1f))
            addView(customizeButton, LinearLayout.LayoutParams(-2, dp(48)))
        }
        actionBar = StashSplitActionBar(
            this,
            onSingle = { requestAction(Action.STASH) },
            onLeft = { requestAction(Action.NOTIFY) },
            onRight = { requestAction(Action.ANYWAY) },
        ).apply {
            maxWidthDp = if (landscape) 252 else 328
        }
        if (landscape) {
            strip = null
            landscapeStrip = StashLandscapeStrip(this, menus)
            stripFrame = FrameLayout(this).apply {
                clipChildren = true
                visibility = View.GONE
                addView(landscapeStrip, FrameLayout.LayoutParams(-1, -2))
                addView(formatRow, FrameLayout.LayoutParams(-1, -2))
            }
            pane.addView(grab, LinearLayout.LayoutParams(-1, dp(24)))
            val cols = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                clipChildren = false
                clipToPadding = false
                setPadding(dp(16), 0, dp(16), dp(16))
            }
            cols.addView(card, LinearLayout.LayoutParams(dp(220), -2).apply { gravity = Gravity.CENTER_VERTICAL })
            val rightCol = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                clipChildren = false
                addView(stripFrame, LinearLayout.LayoutParams(-1, -2))
                addView(footerRow, LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(4) })
                addView(View(context), LinearLayout.LayoutParams(-1, dp(52)).apply { topMargin = dp(8) })
            }
            cols.addView(rightCol, LinearLayout.LayoutParams(dp(252), -2).apply { marginStart = dp(16) })
            pane.addView(cols, LinearLayout.LayoutParams(-1, -2))
            actionSlot = FrameLayout(this).apply {
                minimumHeight = dp(52)
                clipChildren = false
                clipToPadding = false
                setBackgroundColor(Color.TRANSPARENT)
                setPadding(dp(12), 0, dp(16), dp(16))
                addView(actionBar, FrameLayout.LayoutParams(-1, -2, Gravity.CENTER))
            }
            sheet = ScrollView(this).apply {
                isClickable = true
                isFillViewport = false
                isVerticalScrollBarEnabled = false
                clipChildren = false
                clipToPadding = true
                setPadding(0, 0, 0, 0)
                addView(pane, FrameLayout.LayoutParams(-1, -2))
            }
        } else {
            landscapeStrip = null
            strip = StashStrip(this, menus)
            stripFrame = FrameLayout(this).apply {
                clipChildren = true
                visibility = View.GONE
                addView(strip, FrameLayout.LayoutParams(-1, dp(60), Gravity.BOTTOM))
                addView(formatRow, FrameLayout.LayoutParams(-1, -2, Gravity.BOTTOM))
            }
            pane.addView(grab, LinearLayout.LayoutParams(-1, dp(34)))
            pane.addView(card, LinearLayout.LayoutParams(-1, -2))
            pane.addView(stripFrame, LinearLayout.LayoutParams(-1, dp(72)))
            pane.addView(footerRow, LinearLayout.LayoutParams(-1, -2))
            actionSlot = FrameLayout(this).apply {
                minimumHeight = dp(54)
                clipChildren = false
                clipToPadding = false
                setBackgroundColor(getColor(R.color.bg))
                setPadding(dp(12), 0, dp(12), dp(16))
                addView(actionBar, FrameLayout.LayoutParams(-1, -2, Gravity.CENTER))
            }
            sheet = ScrollView(this).apply {
                isClickable = true
                isFillViewport = false
                isVerticalScrollBarEnabled = false
                clipChildren = false
                clipToPadding = true
                setPadding(dp(12), 0, dp(12), dp(70))
                addView(pane, FrameLayout.LayoutParams(-1, -2))
            }
        }
        morphProxy = StashMorphProxyView(this).apply { visibility = View.GONE }
        sheetShell = SheetShell(this).apply {
            setBackgroundColor(getColor(R.color.bg))
            clipToOutline = true
            outlineProvider = object : ViewOutlineProvider() {
                private val radius = dp(28).toFloat()
                override fun getOutline(view: View, outline: Outline) {
                    val w = view.width
                    val h = view.height
                    if (w <= 0 || h <= 0) return
                    val top = currentSheetTop().roundToInt().coerceIn(0, h)
                    outline.setRoundRect(0, top, w, h + dp(28), radius)
                }
            }
            addView(sheet, FrameLayout.LayoutParams(-1, -2, Gravity.BOTTOM))
            addView(morphProxy, FrameLayout.LayoutParams(-1, -1))
            if (landscape) {
                addView(actionSlot, FrameLayout.LayoutParams(dp(280), -2, Gravity.BOTTOM or Gravity.END))
            } else {
                addView(actionSlot, FrameLayout.LayoutParams(-1, -2, Gravity.BOTTOM))
            }
            addOnLayoutChangeListener { _, _, top, _, bottom, _, oldTop, _, oldBottom ->
                if (bottom - top != oldBottom - oldTop) applyVisualState()
            }
        }
        card.addOnLayoutChangeListener { _, _, top, _, bottom, _, oldTop, _, oldBottom ->
            if (bottom - top != oldBottom - oldTop) updateCardMaxHeight()
        }
        footerRow.addOnLayoutChangeListener { _, _, top, _, bottom, _, oldTop, _, oldBottom ->
            if (bottom - top != oldBottom - oldTop) updateCardMaxHeight()
        }
        actionSlot.addOnLayoutChangeListener { _, _, top, _, bottom, _, oldTop, _, oldBottom ->
            if (bottom - top != oldBottom - oldTop) syncActionSlotSpace()
        }
        sheet.addOnLayoutChangeListener { _, _, top, _, bottom, _, oldTop, _, oldBottom ->
            if (bottom - top != oldBottom - oldTop) applyVisualState()
        }
        host.addOnLayoutChangeListener { _, left, top, right, bottom, oldLeft, oldTop, oldRight, oldBottom ->
            if (bottom - top != oldBottom - oldTop) updateCardMaxHeight()
            if (left != oldLeft || top != oldTop || right != oldRight || bottom != oldBottom) host.invalidate()
        }
        host.addView(sheetShell, FrameLayout.LayoutParams(-1, -1, Gravity.CENTER_HORIZONTAL or Gravity.BOTTOM))
        root.setOnApplyWindowInsetsListener { _, insets ->
            if (Build.VERSION.SDK_INT >= 30) {
                val safe = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
                applyInsets(safe.left, safe.top, safe.right, safe.bottom)
            } else {
                @Suppress("DEPRECATION")
                applyInsets(insets.systemWindowInsetLeft, insets.systemWindowInsetTop, insets.systemWindowInsetRight, insets.systemWindowInsetBottom)
            }
            insets
        }
        setContentView(root)
        root.requestApplyInsets()
    }

    private fun applyInsets(left: Int, top: Int, right: Int, bottom: Int) {
        topInset = top
        bottomInset = bottom
        if (isLandscape) {
            val sym = max(left, right)
            val screenW = resources.displayMetrics.widthPixels
            if (screenW - 2 * sym >= dp(520)) {
                host.setPadding(sym, top, sym, 0)
            } else {
                host.setPadding(left, top, right, 0)
            }
            actionSlot.setPadding(dp(12), 0, dp(16), dp(16) + bottom)
            sheet.setPadding(0, 0, 0, bottom)
            landscapeT4?.setPadding(0, 0, 0, bottom)
        } else {
            host.setPadding(left, top, right, 0)
            actionSlot.setPadding(dp(12), 0, dp(12), dp(16) + bottom)
            detail?.setPadding(0, 0, 0, bottom)
        }
        syncActionSlotSpace()
    }

    private fun actionSlotHeight(): Int = max(dp(70) + bottomInset, actionSlot.height)

    private fun syncActionSlotSpace() {
        if (!::sheet.isInitialized || !::actionSlot.isInitialized) return
        val actionSpace = actionSlotHeight()
        if (!isLandscape) {
            sheet.setPadding(dp(12), 0, dp(12), actionSpace)
        }
        detail?.bottomBar?.setPadding(0, 0, 0, max(dp(80), actionSpace - bottomInset))
        updateCardMaxHeight()
    }

    private fun updateCardMaxHeight() {
        if (!::host.isInitialized || !::card.isInitialized) return
        val hostH = if (host.height > 0) host.height else resources.displayMetrics.heightPixels
        val usable = (hostH - host.paddingTop - host.paddingBottom).coerceAtLeast(0)
        if (usable == 0) return
        if (isLandscape) {
            val fixed = dp(24) + dp(16) + bottomInset + card.nonPictureHeight()
            card.maxPictureHeight = (usable - fixed).coerceAtLeast(dp(60))
            return
        }
        val stripH = if (stripFrame.visibility == View.VISIBLE) dp(72) else 0
        val footerH = if (footerRow.height > 0) footerRow.height else dp(48)
        val fixed = dp(34) + card.nonPictureHeight() + stripH + footerH + actionSlotHeight()
        card.maxPictureHeight = (usable - fixed).coerceAtLeast(0)
    }

    private fun enter() {
        sheetShell.visibility = View.INVISIBLE
        scrim.alpha = 0f
        slideSheetIn {
            firstLayoutCompleted = true
            animateReady = true
            render()
        }
    }

    private fun slideSheetIn(onSettled: (() -> Unit)? = null) {
        val run = {
            applyVisualState()
            sheetShell.visibility = View.VISIBLE
            if (reduceMotion) {
                sheetShell.alpha = 0f
                sheetShell.animate().alpha(1f).setDuration(200).setInterpolator(LinearInterpolator())
                    .setUpdateListener { host.invalidate() }.start()
                scrim.alpha = 0f
                scrim.animate().alpha(1f).setDuration(200).setInterpolator(LinearInterpolator()).start()
            } else {
                val startOffset = compactHeight().coerceAtLeast(dp(240).toFloat())
                dismissOffset = startOffset
                applyVisualState()
                scrim.animate().cancel()
                scrim.animate().alpha(1f).setDuration(300).setInterpolator(LinearInterpolator()).start()
                entryAnimator?.cancel()
                entryAnimator = ValueAnimator.ofFloat(startOffset, 0f).apply {
                    duration = 300
                    interpolator = stashEase
                    addUpdateListener {
                        dismissOffset = it.animatedValue as Float
                        applyVisualState()
                    }
                    addListener(object : AnimatorListenerAdapter() {
                        override fun onAnimationEnd(animation: Animator) {
                            dismissOffset = 0f
                            applyVisualState()
                        }
                    })
                    start()
                }
            }
            if (onSettled != null) ui.postDelayed(onSettled, if (reduceMotion) 200 else 300)
        }
        if (sheet.height > 0 && sheetShell.height > 0) run() else sheetShell.addOnLayoutChangeListener(object : View.OnLayoutChangeListener {
            override fun onLayoutChange(view: View, l: Int, t: Int, r: Int, b: Int, oldL: Int, oldT: Int, oldR: Int, oldB: Int) {
                if (sheet.height == 0 || sheetShell.height == 0) return
                sheetShell.removeOnLayoutChangeListener(this)
                run()
            }
        })
    }

    private fun showPendingReadySheet() {
        if (pendingReadyEntry) {
            pendingReadyEntry = false
            slideSheetIn()
        } else if (detail == null) {
            sheetShell.visibility = View.VISIBLE
        }
    }

    private fun startProbe(state: Flow) {
        val app = applicationContext
        val launch = intent
        if (launch.action != ShareProbe.READY) {
            ShareProbe.start(app, state.request, state::accept)
            return
        }
        Thread {
            val saved = runCatching { ShareProbe.ready(app, launch) }
            Handler(Looper.getMainLooper()).post { state.accept(saved.map { checkNotNull(it) }) }
        }.start()
    }

    private fun scheduleSlowState() {
        val started = flow.started
        val remaining = (2000 - (SystemClock.elapsedRealtime() - started)).coerceAtLeast(0)
        ui.postDelayed({
            if (flow.started == started && flow.preview == null) {
                flow.slow = true
                render()
            }
        }, remaining)
    }

    private fun render() {
        if (isDestroyed || isFinishing || dismissing) return
        if (!firstLayoutCompleted) return
        if (flow.deferred) {
            dismissSheet()
            return
        }
        flow.receipt?.let { receipt ->
            renderCompletion(receipt)
            return
        }
        val data = snapshot
        val enabled = !flow.busy && flow.waitingForNotifications == null && flow.waitingForFolder == null
        if (data == null) {
            val failure = flow.preview?.exceptionOrNull()
            if (failure != null) {
                renderProbeError(failure)
                return
            }
            val late = flow.slow && !flow.request.hasAttachments
            if (!flow.request.hasAttachments) {
                val urls = flow.loadingUrls
                val hosts = urls.mapNotNull { u ->
                    Uri.parse(u).host?.lowercase(java.util.Locale.ROOT)?.removePrefix("www.")?.takeIf(String::isNotBlank)
                }.distinct()
                card.deck = flow.loadingUrls.size > 1 || flow.loadingLooksPlaylist
                when {
                    urls.size > 1 -> card.setLoadingInfo(
                        "Reading ${urls.size} links…",
                        hosts.joinToString(" · "),
                        "LINKS",
                        "${urls.size}",
                    )
                    flow.loadingLooksPlaylist -> card.setLoadingInfo(
                        "Reading the link…",
                        listOfNotNull(hosts.firstOrNull(), "still listing").joinToString(" · "),
                    )
                    else -> card.setLoadingInfo(
                        "Reading the link…",
                        hosts.firstOrNull().orEmpty(),
                    )
                }
                if (shouldShowLoadingFormatRow(flow.request.hasAttachments, late)) {
                    if (stripFrame.visibility != View.VISIBLE || formatRow.visibility != View.VISIBLE) {
                        val beforeHeight = sheet.height
                        stripFrame.visibility = View.VISIBLE
                        formatRow.visibility = View.VISIBLE
                        strip?.visibility = View.GONE
                        landscapeStrip?.visibility = View.GONE
                        formatRow.setPreset(flow.loadingFormat)
                        updateCardMaxHeight()
                        animateStripReveal(formatRow, beforeHeight, animate = !pendingReadyEntry)
                    }
                } else if (stripFrame.visibility == View.VISIBLE || formatRow.visibility == View.VISIBLE) {
                    stripFrame.visibility = View.GONE
                    formatRow.visibility = View.GONE
                    strip?.visibility = View.GONE
                    landscapeStrip?.visibility = View.GONE
                    updateCardMaxHeight()
                }
            } else {
                card.deck = flow.request.attachments.size > 1
                card.setLoadingInfo("Reading the file…", "")
                if (stripFrame.visibility == View.VISIBLE) {
                    stripFrame.visibility = View.GONE
                    formatRow.visibility = View.GONE
                    strip?.visibility = View.GONE
                    landscapeStrip?.visibility = View.GONE
                    updateCardMaxHeight()
                }
            }
            footer.text = flow.error ?: when {
                flow.busy -> "Getting it ready"
                late -> "Taking longer than usual"
                flow.request.hasAttachments -> "Looking at the shared file…"
                else -> "Looking at the link…"
            }
            footer.setTextColor(getColor(if (flow.error != null) R.color.error else R.color.muted))
            val btn = loadingButtonState(
                flow.request.hasAttachments,
                flow.loadingUrls.size,
                flow.loadingLooksPlaylist,
                late,
            )
            if (flow.busy) {
                actionBar.setBusyDots(mergeFromSplit = true)
            } else {
                actionBar.setState(
                    singleLabel = btn.singleLabel,
                    singleSize = null,
                    singleEnabled = btn.singleEnabled && enabled,
                    singleLive = false,
                    split = btn.split,
                    leftLabel = btn.leftLabel,
                    rightLabel = btn.rightLabel,
                    splitEnabled = enabled,
                    animate = !pendingReadyEntry,
                )
            }
            return
        }
        if (!previewDrawn && flow.thumbnailPending && animateReady && !flow.slow) {
            if (waitForThumbnailUntil == 0L) {
                val now = SystemClock.elapsedRealtime()
                waitForThumbnailUntil = minOf(now + 180, flow.started + 2000)
                if (waitForThumbnailUntil > now) ui.postDelayed(::render, waitForThumbnailUntil - now)
            }
            if (SystemClock.elapsedRealtime() < waitForThumbnailUntil) return
        }
        if (detail == null && landscapeT4 == null) showPendingReadySheet()
        if (settings.embedThumbnail && !data.canEmbedThumbnail(settings)) flow.settings = settings.copy(embedThumbnail = false)
        if (settings.fileName != null && !nameable(data)) flow.settings = settings.copy(fileName = null)
        if (!previewDrawn) reveal(data)
        if (flow.thumbnail != null && drawnThumbnail !== flow.thumbnail) {
            drawnThumbnail = flow.thumbnail
            drawnThumbnail?.let(card::updateThumbnail)
            customize?.preview(title(data), miniMeta(data), drawnThumbnail)
            landscapeT4?.setPreview(title(data), miniMeta(data), drawnThumbnail)
        }
        if (flow.page != Page.SHEET && detail == null && landscapeT4 == null) showDetail(flow.page, animate = false)
        val visibleSettings = stripSettings(data)
        if (visibleSettings.isNotEmpty()) {
            strip?.setSettings(visibleSettings)
            landscapeStrip?.setSettings(visibleSettings)
        }
        when (data.kind) {
            ShareKind.PLAYLIST -> card.updateNumber(cardNumber(data), data.playlistLabels(selected).cardLabel)
            ShareKind.LINKS -> card.updateNumber(cardNumber(data))
            ShareKind.VIDEO -> {
                if (canChoosePart(data)) {
                    card.updatePartRange(formatPartRange(settings.start, settings.end, data.duration))
                } else {
                    card.updatePartRange(null)
                }
            }
            else -> card.updatePartRange(null)
        }
        footer.text = flow.error ?: if (Store.needsShareFolder(this)) "Choose a folder" else "Saves to ${Store.shareFolderName(this)}"
        footer.setTextColor(getColor(if (flow.error == null) R.color.muted else R.color.error))
        customizeButton.text = if (data.kind == ShareKind.LINKS) "Items ›" else "Customize ›"
        customizeButton.setOnClickListener { openCustomizeOrItemsFromFooter() }
        if (customizeButton.visibility != View.VISIBLE) {
            customizeButton.visibility = View.VISIBLE
            if (animateReady) {
                customizeButton.alpha = 0f
                customizeButton.animate().cancel()
                customizeButton.animate().alpha(1f).setDuration(200).setInterpolator(if (reduceMotion) LinearInterpolator() else stashEase).start()
            }
        }
        customizeButton.isEnabled = enabled
        if (flow.busy) {
            actionBar.setBusyDots(mergeFromSplit = true)
        } else {
            updateAction(action, data, enabled)
            if (actionBar.isSplit) {
                actionBar.setSplit(false, animate = !reduceMotion)
            }
        }
        renderDetailViews(data)
    }

    private fun openCustomizeOrItemsFromFooter() {
        val data = snapshot ?: return
        if (data.kind == ShareKind.LINKS) {
            flow.chooserReturnPage = Page.SHEET
            flow.landscapeTab = StashLandscapeT4.Tab.ITEMS
            showDetail(Page.CHOOSER)
        } else {
            flow.landscapeTab = StashLandscapeT4.Tab.DOWNLOAD
            showDetail(Page.CUSTOMIZE)
        }
    }

    private fun renderDetailViews(data: ShareSnapshot) {
        val totalCount = if (data.kind == ShareKind.PLAYLIST) data.selected.size else data.items.size
        val hasItems = data.kind == ShareKind.PLAYLIST || data.kind == ShareKind.LINKS
        val mixed = data.hasMixedMedia(selected)
        val download = customizeDownloadSettings(data)
        val embed = when {
            data.canEmbedThumbnail(settings) -> StashToggle("Embed thumbnail", settings.embedThumbnail) {
                setSettings(settings.copy(embedThumbnail = it))
            }
            download.isNotEmpty() && data.kind != ShareKind.LIVE -> StashToggle(
                "Embed thumbnail", false,
                if (isLandscape) null else "Available for one video with a thumbnail in MP4 or M4A",
            )
            else -> null
        }
        val playlistFolderToggle = if (data.kind == ShareKind.PLAYLIST) {
            StashToggle("Folder for the playlist", settings.playlistFolder) {
                setSettings(settings.copy(playlistFolder = it))
            }
        } else null
        val rememberHost = data.rows.firstOrNull { it.available && !it.fixed }?.data?.str("host") ?: data.host
        val rememberToggle = rememberHost.takeIf { it.isNotBlank() && download.isNotEmpty() && data.kind != ShareKind.LIVE }
            ?.let { host -> StashToggle("Remember for $host", settings.remember) { setSettings(settings.copy(remember = it)) } }

        detail?.let { expanded ->
            expanded.status.text = flow.error.orEmpty()
            expanded.status.visibility = if (flow.error != null) View.VISIBLE else View.GONE
            when (flow.page) {
                Page.CHOOSER -> {
                    expanded.titleView.text = when {
                        data.kind == ShareKind.PLAYLIST -> data.playlistLabels(selected).chooserTitle
                        flow.request.hasAttachments -> "Choose files"
                        else -> "Items"
                    }
                    expanded.count.text = "${selected.size} of $totalCount"
                    chooser?.update(selected)
                }
                Page.ONE_ITEM -> {
                    val idx = flow.oneItemIndex ?: 0
                    val item = data.items.getOrNull(idx) ?: return@let
                    expanded.titleView.text = item.title
                    expanded.count.text = "${idx + 1} of ${data.items.size}"
                    oneItem?.bind(
                        thumbnailUrl = item.thumbnail,
                        fallbackBitmap = drawnThumbnail,
                        duration = item.duration,
                        settings = oneItemSettings(data, idx),
                        customized = isItemCustomized(idx, settings, flow.itemOverrides),
                    )
                }
                Page.PART -> {
                    expanded.titleView.text = "Part of the video"
                    expanded.count.text = ""
                    partView?.bind(title(data), miniMeta(data), drawnThumbnail, settings.start, settings.end)
                }
                Page.STOP_AFTER -> {
                    expanded.titleView.text = "Stop after"
                    expanded.count.text = ""
                    stopAfterView?.bind(StopPreset.fromSettings(settings))
                }
                else -> {
                    expanded.titleView.text = "Customize"
                    expanded.count.text = ""
                    customize?.preview(title(data), miniMeta(data), drawnThumbnail)
                    val sections = mutableListOf<StashSection>()
                    if (hasItems) {
                        val itemsLabel = if (selected.size == totalCount) "All $totalCount" else "${selected.size} of $totalCount"
                        sections += StashSection(
                            "Select",
                            listOf(
                                StashSetting("Items", itemsLabel, open = {
                                    flow.chooserReturnPage = Page.CUSTOMIZE
                                    showDetail(Page.CHOOSER, animate = false)
                                }),
                            ),
                        )
                    }
                    if (mixed) {
                        if (download.isNotEmpty()) sections += StashSection("Videos", download)
                        sections += StashSection("Photos", listOf(StashSetting("Format", "Original")))
                    } else if (download.isNotEmpty()) {
                        sections += StashSection("Download", download)
                    }
                    val savingList = savingSettings(data).toMutableList()
                    val toggles = mutableListOf<StashToggle>()
                    playlistFolderToggle?.let { toggles += it }
                    embed?.let { toggles += it }
                    rememberToggle?.let { toggles += it }
                    sections += StashSection("Saving", savingList, toggles)
                    customize?.update(sections)
                }
            }
        }

        landscapeT4?.let { t4 ->
            t4.setPreview(title(data), miniMeta(data), drawnThumbnail)
            t4.setError(flow.error)
            if (flow.page == Page.ONE_ITEM) {
                val idx = flow.oneItemIndex ?: 0
                val item = data.items.getOrNull(idx)
                if (item != null) {
                    t4.bindOneItem(
                        index = idx,
                        total = data.items.size,
                        item = item,
                        fallbackBitmap = drawnThumbnail,
                        settings = oneItemSettings(data, idx),
                        customized = isItemCustomized(idx, settings, flow.itemOverrides),
                        onReset = { resetOneItem(idx) },
                    )
                    return@let
                }
            }
            if (flow.page == Page.PART) {
                val pv = partView ?: createPartView(data, compact = true).also { partView = it }
                pv.bind(title(data), miniMeta(data), drawnThumbnail, settings.start, settings.end)
                t4.bindCustomView("Part of the video", pv)
                return@let
            }
            if (flow.page == Page.STOP_AFTER) {
                val sv = stopAfterView ?: createStopAfterView(compact = true).also { stopAfterView = it }
                sv.bind(StopPreset.fromSettings(settings))
                t4.bindCustomView("Stop after", sv)
                return@let
            }
            val downloadTiles = buildList {
                if (mixed) {
                    download.take(2).forEach { add(StashLandscapeT4.TileSpec(setting = it)) }
                    add(StashLandscapeT4.TileSpec(setting = StashSetting("Photos", "Original")))
                    if (playlistFolderToggle != null) add(StashLandscapeT4.TileSpec(toggle = playlistFolderToggle))
                    else download.getOrNull(2)?.let { add(StashLandscapeT4.TileSpec(setting = it)) }
                } else {
                    download.forEachIndexed { idx, setting ->
                        val span = download.size == 3 && idx == 2 && playlistFolderToggle == null
                        add(StashLandscapeT4.TileSpec(setting = setting, spanFull = span))
                    }
                    playlistFolderToggle?.let { add(StashLandscapeT4.TileSpec(toggle = it)) }
                }
            }
            val savingTiles = buildList {
                savingSettings(data).forEach { add(StashLandscapeT4.TileSpec(setting = it)) }
                embed?.let { add(StashLandscapeT4.TileSpec(toggle = it)) }
                rememberToggle?.let { add(StashLandscapeT4.TileSpec(toggle = it)) }
            }
            t4.bindTabs(
                tab = flow.landscapeTab,
                hasItems = hasItems,
                selectedCount = selected.size,
                totalCount = totalCount,
                downloadTiles = downloadTiles,
                savingTiles = savingTiles,
            )
            if (flow.landscapeTab == StashLandscapeT4.Tab.ITEMS && hasItems) {
                val avail = data.rows.indices.filter { data.rows[it].available }
                val hint = if (data.rows.all { it.mediaKind == ShareMediaKind.VIDEO }) {
                    "Tick to include. Tap a video to customise it"
                } else {
                    "Tick to include. Tap an item to customise it"
                }
                t4.bindItems(
                    items = data.items,
                    selected = selected,
                    availableIndices = avail,
                    hintText = hint,
                    rowMeta = { idx -> itemRowMeta(data, idx) },
                    onChoose = { items ->
                        if (!flow.busy) {
                            flow.selected = items
                            flow.error = null
                            syncDraft()
                            render()
                        }
                    },
                    onOpenItem = { idx -> openOneItem(idx) },
                )
            }
        }
    }

    private fun reveal(data: ShareSnapshot) {
        previewDrawn = true
        val (label, number) = when (data.kind) {
            ShareKind.VIDEO -> when {
                data.isGif -> (if (data.duration != null) "GIF" else "") to (stashDuration(data.duration) ?: "GIF")
                data.duration != null -> "Length" to stashDuration(data.duration).orEmpty()
                else -> "" to ""
            }
            ShareKind.PLAYLIST -> data.playlistLabels(selected).cardLabel to cardNumber(data)
            ShareKind.LINKS -> "Links" to cardNumber(data)
            ShareKind.FILE -> "" to stashSize(data.bytes(settings)).orEmpty()
            ShareKind.LIVE -> "Stream" to "Live"
        }
        drawnThumbnail = flow.thumbnail
        card.deck = data.kind == ShareKind.PLAYLIST || data.kind == ShareKind.LINKS
        card.updatePartRange(if (canChoosePart(data)) formatPartRange(settings.start, settings.end, data.duration) else null)
        card.reveal(source(data), meta(data), title(data), label, number, drawnThumbnail,
            live = data.kind == ShareKind.LIVE, file = data.kind == ShareKind.FILE, links = data.kind == ShareKind.LINKS, animate = animateReady)
        syncDraft()
        formatRow.visibility = View.GONE
        val activeStrip: View? = strip ?: landscapeStrip
        if (stripSettings(data).isNotEmpty() && activeStrip != null) {
            val beforeHeight = sheet.height
            stripFrame.visibility = View.VISIBLE
            activeStrip.visibility = View.VISIBLE
            updateCardMaxHeight()
            animateStripReveal(activeStrip, beforeHeight, animate = animateReady)
        } else {
            activeStrip?.visibility = View.GONE
            stripFrame.visibility = View.GONE
            updateCardMaxHeight()
        }
    }

    private fun animateStripReveal(targetView: View, beforeHeight: Int, animate: Boolean) {
        if (!isLandscape && animate && !reduceMotion && beforeHeight > 0) {
            targetView.alpha = 0f
            sheetShell.viewTreeObserver.addOnPreDrawListener(object : ViewTreeObserver.OnPreDrawListener {
                override fun onPreDraw(): Boolean {
                    sheetShell.viewTreeObserver.removeOnPreDrawListener(this)
                    val delta = (sheet.height - beforeHeight).toFloat()
                    if (delta > 0f && !dismissing && expandProgress == 0f) {
                        stripAnimator?.cancel()
                        stripOffset = delta
                        applyVisualState()
                        stripAnimator = ValueAnimator.ofFloat(delta, 0f).apply {
                            duration = 280
                            interpolator = stashEase
                            addUpdateListener {
                                stripOffset = it.animatedValue as Float
                                applyVisualState()
                            }
                            addListener(object : AnimatorListenerAdapter() {
                                override fun onAnimationEnd(animation: Animator) {
                                    stripOffset = 0f
                                    applyVisualState()
                                }
                            })
                            start()
                        }
                        targetView.animate().cancel()
                        targetView.animate().alpha(1f).setStartDelay(80).setDuration(200).setInterpolator(stashEase).start()
                    } else {
                        targetView.alpha = 1f
                    }
                    return true
                }
            })
        } else if (animate) {
            targetView.alpha = 0f
            targetView.animate().cancel()
            targetView.animate().alpha(1f).setDuration(200).setInterpolator(LinearInterpolator()).start()
        } else {
            targetView.alpha = 1f
        }
    }

    private fun renderProbeError(failure: Throwable) {
        showPendingReadySheet()
        formatRow.visibility = View.GONE
        strip?.visibility = View.GONE
        landscapeStrip?.visibility = View.GONE
        stripFrame.visibility = View.GONE
        updateCardMaxHeight()
        actionBar.setState(
            singleLabel = "stash",
            singleSize = null,
            singleEnabled = false,
            singleLive = false,
            split = false,
            leftLabel = "",
            rightLabel = "",
            splitEnabled = false,
            animate = !reduceMotion,
        )
        if (!previewDrawn) {
            previewDrawn = true
            val subject = if (flow.request.hasAttachments) "Shared file" else "Shared link"
            card.deck = false
            card.reveal(subject, "", "Preview unavailable", "", "", null, file = flow.request.hasAttachments, animate = false)
        }
        footer.text = failure.message ?: "Could not read the share"
        footer.setTextColor(getColor(R.color.error))
        val retryable = intent.action != ShareProbe.READY && (flow.request.hasAttachments || flow.request.text.isNotBlank())
        customizeButton.text = if (retryable) "Try again" else "Close"
        customizeButton.visibility = View.VISIBLE
        customizeButton.alpha = 1f
        customizeButton.setOnClickListener { if (retryable) retry() else dismissSheet() }
    }

    private fun retry() {
        stripAnimator?.cancel()
        stripOffset = 0f
        ShareProbe.discardDraft(applicationContext, flow.draft)
        ShareProbe.markFlowInactive(flow.request.id)
        flow.request = ShareProbe.request(intent)
        flow.draft = ShareProbe.DraftSession(flow.request.id)
        ShareProbe.markFlowActive(flow.request.id)
        flow.preview = null
        flow.started = SystemClock.elapsedRealtime()
        flow.slow = false
        flow.error = null
        flow.itemOverrides.clear()
        flow.oneItemIndex = null
        waitForThumbnailUntil = 0L
        previewDrawn = false
        stripFrame.animate().cancel()
        strip?.animate()?.cancel()
        landscapeStrip?.animate()?.cancel()
        strip?.alpha = 1f
        landscapeStrip?.alpha = 1f
        stripFrame.alpha = 1f
        strip?.visibility = View.GONE
        landscapeStrip?.visibility = View.GONE
        formatRow.visibility = View.GONE
        stripFrame.visibility = View.GONE
        updateCardMaxHeight()
        actionBar.setState("stash", null, false, false, false, "", "", false, animate = false)
        customizeButton.animate().cancel()
        customizeButton.text = "Customize ›"
        customizeButton.visibility = View.GONE
        customizeButton.setOnClickListener { openCustomizeOrItemsFromFooter() }
        card.deck = if (flow.request.hasAttachments) flow.request.attachments.size > 1
            else flow.loadingUrls.size > 1 || flow.loadingLooksPlaylist
        card.reset()
        applyVisualState()
        render()
        scheduleSlowState()
        startProbe(flow)
    }

    private fun title(data: ShareSnapshot): String {
        if (data.kind != ShareKind.LINKS) return data.title
        val titles = data.items.take(2).joinToString(", ") { it.title }
        return if (data.items.size <= 2) titles else "$titles and ${data.items.size - 2} more"
    }

    private fun source(data: ShareSnapshot): String = when (data.kind) {
        ShareKind.LINKS -> "${data.items.size} ${if (flow.request.hasAttachments) "files" else "links"}"
        ShareKind.FILE -> if (flow.request.hasAttachments) "Shared file" else "Direct file"
        ShareKind.LIVE -> data.site
        else -> data.uploader ?: data.site
    }

    private fun meta(data: ShareSnapshot): String = when (data.kind) {
        ShareKind.PLAYLIST -> listOf(data.host, data.playlistLabels().metaLabel).filter(String::isNotBlank).joinToString(" · ")
        ShareKind.LINKS -> data.host.takeIf(String::isNotBlank)?.let { "$it and ${data.items.size - 1} more" }.orEmpty()
        ShareKind.VIDEO -> if (data.isReel) "Reel · ${data.host}" else data.host
        else -> data.host
    }

    private fun miniMeta(data: ShareSnapshot) = listOf(source(data), meta(data)).filter(String::isNotBlank).distinct().joinToString(" · ")

    private fun cardNumber(data: ShareSnapshot) = if (selected == data.selected) "${data.items.size}" else "${selected.size}/${data.items.size}"

    private fun updateAction(button: StashActionButton, data: ShareSnapshot, enabled: Boolean) {
        val fullBytes = data.bytes(settings, flow.itemOverrides, selected)
        val partActive = canChoosePart(data) && isPartActive(settings.start, settings.end, data.duration)
        val n = selected.size
        val (label, detail) = when {
            flow.busy -> "Stashing…" to null
            partActive -> "stash this part" to stashSize(estimatePartBytes(fullBytes, settings.start, settings.end, data.duration))
            data.kind == ShareKind.LIVE -> "Record live" to StopPreset.fromSettings(settings).buttonDetail
            else -> stashActionLabel(
                kind = data.kind,
                allKinds = data.rows.map { it.mediaKind },
                selectedKinds = selected.sorted().mapNotNull { data.rows.getOrNull(it)?.mediaKind },
                selectedCount = n,
                hasAttachments = flow.request.hasAttachments,
                isGif = data.isGif,
            ) to stashSize(fullBytes)
        }
        button.setLabel(label, detail, enabled && n > 0, live = data.kind == ShareKind.LIVE && !flow.busy)
    }

    private fun stripSettings(data: ShareSnapshot): List<StashSetting> = when (data.kind) {
        ShareKind.PLAYLIST, ShareKind.LINKS -> {
            val total = data.items.size
            val label = when {
                data.kind == ShareKind.PLAYLIST && selected == data.selected -> "All ${selected.size}"
                selected.size == total -> "All $total"
                else -> "${selected.size} of $total"
            }
            val items = StashSetting("Items", label, open = {
                flow.chooserReturnPage = Page.SHEET
                flow.landscapeTab = StashLandscapeT4.Tab.ITEMS
                showDetail(Page.CHOOSER)
            })
            if (hasConfigurableMedia(data)) listOf(items, format(data), quality(data)) else listOf(items)
        }
        ShareKind.VIDEO -> downloadSettings(data)
        ShareKind.LIVE -> downloadSettings(data)
        ShareKind.FILE -> emptyList()
    }

    private fun downloadSettings(data: ShareSnapshot): List<StashSetting> = when (data.kind) {
        ShareKind.LIVE -> listOf(
            StashSetting("Format", data.liveFormat?.uppercase()?.let { "$it · as aired" } ?: "As aired"),
        )
        ShareKind.FILE -> emptyList()
        else -> when {
            data.isGif -> listOf(StashSetting("Format", "GIF"))
            hasConfigurableMedia(data) -> listOf(format(data), quality(data), subtitles(data))
            else -> emptyList()
        }
    }

    private fun customizeDownloadSettings(data: ShareSnapshot): List<StashSetting> = when (data.kind) {
        ShareKind.LIVE -> listOf(
            StashSetting("Stop after", StopPreset.fromSettings(settings).customizeValue, open = {
                openStopAfter()
            }),
            StashSetting("Format", data.liveFormat?.uppercase()?.let { "$it · as aired" } ?: "As aired"),
        )
        else -> {
            val base = downloadSettings(data)
            if (canChoosePart(data)) {
                val partLabel = formatPartRange(settings.start, settings.end, data.duration) ?: "Whole"
                base + StashSetting("Part", partLabel, open = { openPart() })
            } else {
                base
            }
        }
    }

    private fun openPart() {
        val data = snapshot ?: return
        if (!canChoosePart(data) || flow.busy) return
        if (isLandscape) {
            flow.page = Page.PART
            render()
            landscapeT4?.post { applyVisualState(syncAlpha = false) }
        } else {
            showDetail(Page.PART, animate = false)
        }
    }

    private fun openStopAfter() {
        val data = snapshot ?: return
        if (data.kind != ShareKind.LIVE || flow.busy) return
        if (isLandscape) {
            flow.page = Page.STOP_AFTER
            render()
            landscapeT4?.post { applyVisualState(syncAlpha = false) }
        } else {
            showDetail(Page.STOP_AFTER, animate = false)
        }
    }

    private fun createPartView(data: ShareSnapshot, compact: Boolean): StashPartView {
        val duration = data.duration ?: 1L
        val url = data.data.str("url")
        val yt = isYouTubeUrl(url, data.host)
        return StashPartView(
            this,
            durationSeconds = duration,
            showYouTubeLink = yt && url != null,
            compact = compact,
            onRangeChange = { start, end ->
                setSettings(settings.copy(start = start, end = end))
            },
            onFindOnYouTube = { startSec ->
                val targetUrl = url?.let { youtubeUrlAt(it, startSec) } ?: return@StashPartView
                runCatching {
                    startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(targetUrl)))
                }.onFailure {
                    flow.error = "Could not open YouTube"
                    render()
                }
            },
            onUseWhole = {
                setSettings(settings.copy(start = null, end = null))
            },
        )
    }

    private fun createStopAfterView(compact: Boolean): StashStopAfterView = StashStopAfterView(
        this,
        compact = compact,
        onSelect = { preset ->
            val (after, at) = preset.toEngineTiming(System.currentTimeMillis() / 1000L)
            setSettings(settings.copy(stopAfter = after, stopAt = at))
        },
    )

    private fun hasConfigurableMedia(data: ShareSnapshot) = !data.isGif &&
        data.rows.any { it.available && !it.fixed && it.mediaKind != ShareMediaKind.GIF } &&
        (data.kind != ShareKind.PLAYLIST || data.playlistLabels(selected).hasMediaChoices)

    private fun formatLabel(mode: String, compat: Boolean) = formatLabelText(mode, compat)

    private fun tickedConfigurableSettings(data: ShareSnapshot): List<ShareSettings> = selected.sorted().mapNotNull { idx ->
        val row = data.rows.getOrNull(idx)
        if (row != null && row.available && !row.fixed && row.mediaKind !in setOf(ShareMediaKind.PHOTO, ShareMediaKind.GIF)) flow.itemSettings(idx) else null
    }

    private fun applyAllSettingsUpdate(transform: (ShareSettings) -> ShareSettings) {
        if (flow.busy) return
        val (newDefault, newOverrides) = updateAllOverrides(settings, flow.itemOverrides, transform)
        flow.itemOverrides.clear()
        flow.itemOverrides.putAll(newOverrides)
        setSettings(newDefault)
    }

    private fun format(data: ShareSnapshot): StashSetting {
        val ticked = tickedConfigurableSettings(data)
        val value = computeAggregateFormatLabel(ticked)
        val custom = value == "Custom"
        val choices = data.choices.groupBy { it.mode to it.compat }.map { (kind, group) ->
            val preferred = group.firstOrNull { it.maxHeight == settings.maxHeight } ?: group.first()
            val options = preferred.applyTo(settings)
            val (_, previewOverrides) = updateAllOverrides(settings, flow.itemOverrides) { preferred.applyTo(it) }
            StashChoice(
                formatLabel(kind.first, kind.second),
                stashSize(data.bytes(options, previewOverrides, selected)),
                !custom && kind.first == settings.mode && kind.second == settings.compat,
            ) { applyAllSettingsUpdate { preferred.applyTo(it) } }
        }
        return StashSetting("Format", value, choices)
    }

    private fun quality(data: ShareSnapshot): StashSetting {
        val ticked = tickedConfigurableSettings(data)
        val agg = computeAggregateQualityLabel(ticked)
        val custom = agg == "Custom"
        val candidates = data.choices.filter { it.mode == settings.mode && it.compat == settings.compat }
            .sortedByDescending { it.maxHeight ?: Int.MAX_VALUE }
        val current = if (custom) null else candidates.firstOrNull { it.matches(settings) }
        val choices = candidates.distinctBy { qualityVariant(data, it) }.map { choice ->
            val options = choice.applyTo(settings)
            val height = qualityHeight(data, choice)
            val (_, previewOverrides) = updateAllOverrides(settings, flow.itemOverrides) { choice.applyTo(it) }
            val size = stashSize(data.bytes(options, previewOverrides, selected))
            val detail = if (height != null && choice.maxHeight == null) listOfNotNull("Best", size).joinToString(" · ") else size
            val selectedQuality = current != null && qualityVariant(data, choice) == qualityVariant(data, current)
            StashChoice(height?.let { "${it}p" } ?: "Best available", detail, selectedQuality) {
                applyAllSettingsUpdate { choice.applyTo(it) }
            }
        }
        val value = if (custom) "Custom" else current?.let { qualityHeight(data, it) }?.let { "${it}p" } ?: "Best"
        return StashSetting("Quality", value, choices.takeIf { it.size > 1 }.orEmpty())
    }

    private fun qualityHeight(data: ShareSnapshot, choice: ShareChoice): Int? =
        choice.height.takeIf { data.kind == ShareKind.VIDEO } ?: choice.maxHeight

    private fun qualityVariant(data: ShareSnapshot, choice: ShareChoice) = Triple(qualityHeight(data, choice), choice.ext, choice.bytes)

    private fun subtitles(data: ShareSnapshot): StashSetting {
        val supported = data.hasSubtitles || data.kind == ShareKind.PLAYLIST || data.kind == ShareKind.LINKS
        val ticked = tickedConfigurableSettings(data)
        val value = computeAggregateSubtitlesLabel(ticked, supported)
        val custom = value == "Custom"
        return StashSetting("Subtitles", value, if (!supported) emptyList() else {
            listOf(false, true).map { on ->
                val options = settings.copy(subtitles = on)
                val (_, previewOverrides) = updateAllOverrides(settings, flow.itemOverrides) { it.copy(subtitles = on) }
                StashChoice(if (on) "On" else "Off", stashSize(data.bytes(options, previewOverrides, selected)), !custom && settings.subtitles == on) {
                    applyAllSettingsUpdate { it.copy(subtitles = on) }
                }
            }
        })
    }

    private fun oneItemSettings(data: ShareSnapshot, index: Int): List<StashSetting> {
        val row = data.rows.getOrNull(index) ?: return emptyList()
        if (row.mediaKind == ShareMediaKind.PHOTO) {
            return listOf(StashSetting("Format", "Original"))
        }
        if (row.mediaKind == ShareMediaKind.GIF) {
            return listOf(StashSetting("Format", "GIF"))
        }
        if (row.fixed) {
            return listOf(StashSetting("Format", row.choices.firstOrNull()?.ext?.uppercase() ?: "File"))
        }
        val cur = flow.itemSettings(index)
        val rowChoices = row.choices.ifEmpty { data.choices }
        val fmtChoices = rowChoices.groupBy { it.mode to it.compat }.map { (kind, group) ->
            val preferred = group.firstOrNull { it.maxHeight == cur.maxHeight } ?: group.first()
            val next = preferred.applyTo(cur)
            StashChoice(
                formatLabel(kind.first, kind.second),
                stashSize(row.bytes(next)),
                kind.first == cur.mode && kind.second == cur.compat,
            ) { setItemSettings(index, next) }
        }
        val fmtSetting = StashSetting("Format", formatLabel(cur.mode, cur.compat), fmtChoices)

        val candidates = rowChoices.filter { it.mode == cur.mode && it.compat == cur.compat }
            .sortedByDescending { it.maxHeight ?: Int.MAX_VALUE }
        val currentQ = candidates.firstOrNull { it.matches(cur) }
        val qChoices = candidates.distinctBy { Triple(it.height ?: it.maxHeight, it.ext, it.bytes) }.map { choice ->
            val next = choice.applyTo(cur)
            val height = choice.height ?: choice.maxHeight
            val size = stashSize(row.bytes(next))
            val detail = if (height != null && choice.maxHeight == null) listOfNotNull("Best", size).joinToString(" · ") else size
            val sel = currentQ != null && Triple(height, choice.ext, choice.bytes) == Triple(currentQ.height ?: currentQ.maxHeight, currentQ.ext, currentQ.bytes)
            StashChoice(height?.let { "${it}p" } ?: "Best available", detail, sel) { setItemSettings(index, next) }
        }
        val qVal = currentQ?.let { it.height ?: it.maxHeight }?.let { "${it}p" } ?: "Best"
        val qSetting = StashSetting("Quality", qVal, qChoices.takeIf { it.size > 1 }.orEmpty())

        val subsSupported = row.data.optBoolean("hasSubtitles") || data.hasSubtitles || data.kind == ShareKind.PLAYLIST
        val subsSetting = StashSetting("Subtitles", if (cur.subtitles && subsSupported) "On" else "Off", if (!subsSupported) emptyList() else {
            listOf(false, true).map { on ->
                val next = cur.copy(subtitles = on)
                StashChoice(if (on) "On" else "Off", stashSize(row.bytes(next)), cur.subtitles == on) { setItemSettings(index, next) }
            }
        })
        return listOf(fmtSetting, qSetting, subsSetting)
    }

    private fun itemRowMeta(data: ShareSnapshot, index: Int): Pair<String, String?> {
        val item = data.items[index]
        val row = data.rows[index]
        val dur = stashDuration(item.duration)
        if (row.mediaKind == ShareMediaKind.PHOTO) {
            return listOfNotNull(dur, "Photo", "Original").joinToString(" · ") to null
        }
        if (row.mediaKind == ShareMediaKind.GIF) {
            return listOfNotNull(dur, "GIF").joinToString(" · ") to null
        }
        val eff = flow.itemSettings(index)
        val kindWord = when (row.mediaKind) {
            ShareMediaKind.AUDIO -> "Audio"
            else -> "Video"
        }
        val valLabel = if (eff.mode == "audio") formatLabel(eff.mode, eff.compat) else qualityLabelText(eff)
        return if (isItemCustomized(index, settings, flow.itemOverrides)) {
            dur.orEmpty() to "Custom · $valLabel"
        } else {
            listOfNotNull(dur, kindWord, valLabel).joinToString(" · ") to null
        }
    }

    private fun openOneItem(index: Int) {
        val data = snapshot ?: return
        if (index !in data.items.indices || !data.items[index].available) return
        flow.oneItemReturnPage = if (flow.page == Page.CUSTOMIZE) Page.CUSTOMIZE else Page.CHOOSER
        flow.oneItemIndex = index
        if (isLandscape) {
            flow.page = Page.ONE_ITEM
            render()
        } else {
            showDetail(Page.ONE_ITEM, animate = false)
        }
    }

    private fun setItemSettings(index: Int, value: ShareSettings) {
        if (flow.busy) return
        if (value == settings) flow.itemOverrides.remove(index) else flow.itemOverrides[index] = value
        flow.error = null
        syncDraft()
        render()
    }

    private fun resetOneItem(index: Int) {
        if (flow.busy) return
        flow.itemOverrides.remove(index)
        flow.error = null
        syncDraft()
        render()
    }

    private fun savingSettings(data: ShareSnapshot): List<StashSetting> {
        val folder = Store.shareFolderName(this)
        val usingDownloads = Store.folder(this) == null && !Store.needsShareFolder(this)
        val destinations = listOf(
            StashChoice("Downloads", null, usingDownloads) {
                Store.useDownloads(this)
                syncDraft()
                render()
            },
            StashChoice(if (usingDownloads || Store.needsShareFolder(this)) "Choose a folder…" else folder,
                if (usingDownloads || Store.needsShareFolder(this)) null else "Change",
                !usingDownloads && !Store.needsShareFolder(this)) { pickFolder(null) },
        )
        return listOf(
            StashSetting("Save to", folder, destinations),
            StashSetting("File name", settings.fileName ?: "Title", open = if (nameable(data)) ::changeFileName else null),
        )
    }

    private fun nameable(data: ShareSnapshot) = selected.singleOrNull()?.let { data.rows[it].kind != ShareKind.PLAYLIST } == true

    private fun currentDraftKey(): ShareProbe.DraftKey = ShareProbe.DraftKey(
        settings = settings,
        selected = selected.toSet(),
        folder = Store.folder(this)?.toString(),
        perItemSettings = flow.itemOverrides.toMap(),
    )

    private fun syncDraft() {
        val data = snapshot ?: return
        if (flow.receipt != null || flow.deferred || flow.request.hasAttachments) return
        ShareProbe.syncDraft(applicationContext, flow.draft, data, currentDraftKey())
    }

    private fun setSettings(value: ShareSettings) {
        if (flow.busy) return
        flow.settings = if (value.embedThumbnail && snapshot?.canEmbedThumbnail(value) != true) value.copy(embedThumbnail = false) else value
        flow.error = null
        syncDraft()
        render()
    }

    private fun handleLandscapeBack() {
        when {
            menus.isShowing -> menus.dismiss()
            flow.busy -> Unit
            flow.page == Page.ONE_ITEM -> {
                flow.page = Page.CUSTOMIZE
                flow.landscapeTab = StashLandscapeT4.Tab.ITEMS
                render()
            }
            flow.page == Page.PART || flow.page == Page.STOP_AFTER -> {
                flow.page = Page.CUSTOMIZE
                flow.landscapeTab = StashLandscapeT4.Tab.DOWNLOAD
                partView = null
                stopAfterView = null
                render()
                landscapeT4?.post { applyVisualState(syncAlpha = false) }
            }
            else -> closeDetail()
        }
    }

    private fun prepareDetail(page: Page): View {
        val data = checkNotNull(snapshot)
        if (isLandscape) {
            removeDetailView()
            val t4 = landscapeT4 ?: StashLandscapeT4(
                this,
                menus,
                onBack = ::handleLandscapeBack,
                onTabChange = { tab ->
                    if (!flow.busy) {
                        flow.landscapeTab = tab
                        flow.page = if (tab == StashLandscapeT4.Tab.ITEMS) Page.CHOOSER else Page.CUSTOMIZE
                        render()
                    }
                },
            ).apply {
                setPadding(0, 0, 0, bottomInset)
                alpha = 0f
            }.also {
                landscapeT4 = it
                val insertAt = sheetShell.indexOfChild(morphProxy).let { idx -> if (idx >= 0) idx else sheetShell.childCount }
                sheetShell.addView(it, insertAt, FrameLayout.LayoutParams(-1, -1))
            }
            if (page == Page.CHOOSER) flow.landscapeTab = StashLandscapeT4.Tab.ITEMS
            applyVisualState()
            return t4
        }

        removeLandscapeT4View()
        val full = detail ?: StashDetail(this, "", back = ::back).apply {
            setPadding(0, 0, 0, bottomInset)
            bottomBar.setPadding(0, 0, 0, max(dp(80), actionSlotHeight() - bottomInset))
            alpha = 0f
        }.also {
            detail = it
            val insertAt = sheetShell.indexOfChild(morphProxy).let { idx -> if (idx >= 0) idx else sheetShell.childCount }
            sheetShell.addView(it, insertAt, FrameLayout.LayoutParams(-1, -1))
        }
        full.titleView.text = when (page) {
            Page.CUSTOMIZE -> "Customize"
            Page.PART -> "Part of the video"
            Page.STOP_AFTER -> "Stop after"
            Page.ONE_ITEM -> data.items.getOrNull(flow.oneItemIndex ?: 0)?.title ?: "Item"
            else -> when {
                data.kind == ShareKind.PLAYLIST -> data.playlistLabels(selected).chooserTitle
                flow.request.hasAttachments -> "Choose files"
                else -> "Items"
            }
        }
        full.body.removeAllViews()
        chooser = null
        customize = null
        oneItem = null
        partView = null
        stopAfterView = null
        when (page) {
            Page.CUSTOMIZE -> {
                customize = StashCustomize(this, menus).also {
                    it.preview(title(data), miniMeta(data), drawnThumbnail)
                    full.body.addView(it, LinearLayout.LayoutParams(-1, -1))
                }
            }
            Page.PART -> {
                partView = createPartView(data, compact = false).also {
                    it.bind(title(data), miniMeta(data), drawnThumbnail, settings.start, settings.end)
                    full.body.addView(it, LinearLayout.LayoutParams(-1, -1))
                }
            }
            Page.STOP_AFTER -> {
                stopAfterView = createStopAfterView(compact = false).also {
                    it.bind(StopPreset.fromSettings(settings))
                    full.body.addView(it, LinearLayout.LayoutParams(-1, -1))
                }
            }
            Page.ONE_ITEM -> {
                val idx = flow.oneItemIndex ?: 0
                oneItem = StashOneItem(this, menus) { resetOneItem(flow.oneItemIndex ?: idx) }.also {
                    full.body.addView(it, LinearLayout.LayoutParams(-1, -1))
                }
            }
            else -> {
                val hint = if (data.rows.all { it.mediaKind == ShareMediaKind.VIDEO }) {
                    "Tick to include. Tap a video to customise it"
                } else {
                    "Tick to include. Tap an item to customise it"
                }
                chooser = StashChooser(
                    this,
                    data.items,
                    hintText = hint,
                    rowMeta = { idx -> itemRowMeta(data, idx) },
                    choose = { items ->
                        if (!flow.busy) {
                            flow.selected = items
                            flow.error = null
                            syncDraft()
                            render()
                        }
                    },
                    openItem = ::openOneItem,
                ).also { full.body.addView(it, LinearLayout.LayoutParams(-1, -1)) }
            }
        }
        applyVisualState()
        return full
    }

    private fun clearPendingExpandLayout() {
        pendingExpandOnLayout?.let { listener ->
            if (::sheetShell.isInitialized) sheetShell.removeOnLayoutChangeListener(listener)
            pendingExpandOnLayout = null
        }
        pendingExpandPreDraw?.let { listener ->
            if (::sheetShell.isInitialized) sheetShell.viewTreeObserver.removeOnPreDrawListener(listener)
            pendingExpandPreDraw = null
        }
    }

    private fun isMorphReady(): Boolean {
        if (isLandscape) {
            val t4 = landscapeT4 ?: return false
            return t4.previewChip.width > 0 && t4.chipCover.width > 0
        }
        val d = detail ?: return false
        val c = customize ?: return false
        return d.header.height > 0 && d.bottomBar.height > 0 && c.previewCard.width > 0 && c.cover.width > 0
    }

    private fun startExpandAfterLayout(full: View) {
        val run = {
            if (!isLandscape) {
                detail?.let { expanded ->
                    val targetBottomPad = (sheetShell.height.toFloat() - pageHeight()).roundToInt().coerceAtLeast(0)
                    if (expanded.body.paddingBottom != targetBottomPad) {
                        expanded.body.setPadding(0, 0, 0, targetBottomPad)
                    }
                }
            }
            animateExpandTo(1f, 390L) {
                morphActive = false
                applyVisualState()
            }
        }
        if (sheetShell.height > 0 && (!morphActive || isMorphReady())) {
            run()
        } else {
            val preDraw = object : ViewTreeObserver.OnPreDrawListener {
                override fun onPreDraw(): Boolean {
                    if (sheetShell.height == 0 || (morphActive && !isMorphReady())) {
                        full.requestLayout()
                        return true
                    }
                    sheetShell.viewTreeObserver.removeOnPreDrawListener(this)
                    if (pendingExpandPreDraw === this) pendingExpandPreDraw = null
                    run()
                    return true
                }
            }
            pendingExpandPreDraw = preDraw
            sheetShell.viewTreeObserver.addOnPreDrawListener(preDraw)
            full.requestLayout()
        }
    }

    private fun showDetail(page: Page, animate: Boolean = true) {
        if (snapshot == null || flow.busy || flow.receipt != null || dismissing) return
        val existingDetail: View? = if (isLandscape) landscapeT4 else detail
        if (existingDetail != null && flow.page == page && expandProgress == 1f && expandAnimator?.isRunning != true) return
        menus.dismiss()
        clearPendingExpandLayout()
        entryAnimator?.cancel()
        dismissOffset = 0f
        scrim.alpha = 1f
        val wasExpanded = existingDetail != null && expandProgress == 1f
        expandAnimator?.cancel()
        val full = prepareDetail(page)
        flow.page = page
        sheet.importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
        morphActive = !reduceMotion && page == Page.CUSTOMIZE && !wasExpanded
        render()
        if (!animate || wasExpanded) {
            morphActive = false
            expandProgress = 1f
            applyVisualState()
            if (reduceMotion) {
                sheet.alpha = 0f
                full.alpha = 1f
            }
            return
        }
        if (reduceMotion) {
            morphActive = false
            expandProgress = 1f
            applyVisualState(syncAlpha = false)
            sheet.animate().cancel()
            full.animate().cancel()
            sheet.alpha = 0f
            full.alpha = 0f
            full.animate().alpha(1f).setDuration(200).setInterpolator(LinearInterpolator()).start()
        } else {
            applyVisualState()
            startExpandAfterLayout(full)
        }
    }

    private fun closeDetail(animate: Boolean = true) {
        val full: View = (if (isLandscape) landscapeT4 else detail) ?: return
        menus.dismiss()
        clearPendingExpandLayout()
        expandAnimator?.cancel()
        val wasCustomize = flow.page == Page.CUSTOMIZE
        flow.page = Page.SHEET
        flow.oneItemIndex = null
        sheet.importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_AUTO
        if (!animate) {
            morphActive = false
            expandProgress = 0f
            removeDetailView()
            applyVisualState()
            return
        }
        if (reduceMotion) {
            morphActive = false
            expandProgress = 0f
            grab.alpha = 1f
            card.alpha = 1f
            card.setContentFade(1f)
            stripFrame.alpha = 1f
            footerRow.alpha = 1f
            sheet.translationY = 0f
            applyVisualState(syncAlpha = false)
            sheet.animate().cancel()
            full.animate().cancel()
            sheet.alpha = 0f
            sheet.animate().alpha(1f).setDuration(200).setInterpolator(LinearInterpolator()).start()
            full.animate().alpha(0f).setDuration(200).setInterpolator(LinearInterpolator())
                .withEndAction { removeDetailIfSettled() }.start()
        } else {
            morphActive = wasCustomize
            animateExpandTo(0f, if (wasCustomize) 390L else 300L) {
                morphActive = false
                removeDetailIfSettled()
                applyVisualState()
            }
        }
    }

    private fun animateExpandTo(target: Float, durationMs: Long, onEnd: (() -> Unit)? = null) {
        expandAnimator?.cancel()
        if (reduceMotion || expandProgress == target) {
            expandProgress = target
            applyVisualState()
            onEnd?.invoke()
            return
        }
        val start = expandProgress
        expandAnimator = ValueAnimator.ofFloat(start, target).apply {
            duration = durationMs
            interpolator = if (morphActive) morphEase else stashEase
            addUpdateListener { anim ->
                expandProgress = anim.animatedValue as Float
                applyVisualState()
            }
            addListener(object : AnimatorListenerAdapter() {
                private var cancelled = false
                override fun onAnimationCancel(animation: Animator) { cancelled = true }
                override fun onAnimationEnd(animation: Animator) {
                    if (!cancelled) {
                        expandProgress = target
                        applyVisualState()
                        onEnd?.invoke()
                    }
                }
            })
            start()
        }
    }

    private fun removeDetailIfSettled() {
        if (expandProgress == 0f && dragMode == DragMode.IDLE && flow.page == Page.SHEET) {
            removeDetailView()
            removeLandscapeT4View()
        }
    }

    private fun removeDetailView() {
        detail?.let { if (it.parent === sheetShell) sheetShell.removeView(it) }
        detail = null
        chooser = null
        customize = null
        oneItem = null
        partView = null
        stopAfterView = null
    }

    private fun removeLandscapeT4View() {
        landscapeT4?.let { if (it.parent === sheetShell) sheetShell.removeView(it) }
        landscapeT4 = null
        partView = null
        stopAfterView = null
    }

    private fun compactHeight(): Float {
        val h = (sheet.height - stripOffset).coerceAtLeast(0f)
        val full = sheetShell.height.toFloat()
        return if (full > 0f) min(h, full) else h
    }

    private fun expandedHeight(): Float {
        val full = sheetShell.height.toFloat()
        if (full <= 0f) return 0f
        val compact = compactHeight().roundToInt()
        if (isLandscape) {
            val t4 = landscapeT4 ?: return compact.toFloat()
            val w = sheetShell.width.takeIf { it > 0 } ?: return full
            val contentH = t4.contentHeight(w)
            return computeLandscapeExpandedHeight(
                sheetMaxHeight = full.roundToInt(),
                compactHeight = compact,
                contentHeight = contentH,
                bottomPadding = t4.paddingBottom,
            ).toFloat()
        }
        val fullDetail = detail ?: return full
        val w = sheetShell.width.takeIf { it > 0 } ?: return maxOf(compact, (full * 0.94f).roundToInt()).toFloat()
        val headerH = fullDetail.header.height.takeIf { it > 0 } ?: dp(60)
        val bottomH = fullDetail.bottomBar.height.takeIf { it > 0 } ?: max(dp(96), actionSlotHeight() + dp(12))
        val contentH = when (flow.page) {
            Page.CUSTOMIZE -> customize?.let { sv ->
                val inner = sv.getChildAt(0) ?: return@let 0
                inner.measure(
                    View.MeasureSpec.makeMeasureSpec(w, View.MeasureSpec.EXACTLY),
                    View.MeasureSpec.UNSPECIFIED,
                )
                inner.measuredHeight
            } ?: 0
            Page.ONE_ITEM -> oneItem?.let { sv ->
                val inner = sv.getChildAt(0) ?: return@let 0
                inner.measure(
                    View.MeasureSpec.makeMeasureSpec(w, View.MeasureSpec.EXACTLY),
                    View.MeasureSpec.UNSPECIFIED,
                )
                inner.measuredHeight
            } ?: 0
            Page.PART -> partView?.let { sv ->
                val inner = sv.getChildAt(0) ?: return@let 0
                inner.measure(
                    View.MeasureSpec.makeMeasureSpec(w, View.MeasureSpec.EXACTLY),
                    View.MeasureSpec.UNSPECIFIED,
                )
                inner.measuredHeight
            } ?: 0
            Page.STOP_AFTER -> stopAfterView?.let { sv ->
                val inner = sv.getChildAt(0) ?: return@let 0
                inner.measure(
                    View.MeasureSpec.makeMeasureSpec(w, View.MeasureSpec.EXACTLY),
                    View.MeasureSpec.UNSPECIFIED,
                )
                inner.measuredHeight
            } ?: 0
            Page.CHOOSER -> chooser?.contentHeight(w) ?: 0
            else -> 0
        }
        return computePortraitExpandedHeight(
            sheetMaxHeight = full.roundToInt(),
            compactHeight = compact,
            headerHeight = headerH,
            contentHeight = contentH,
            bottomBarHeight = bottomH,
            bottomPadding = fullDetail.paddingBottom,
        ).toFloat()
    }

    /** [expandedHeight] as shown: it glides when a page changes or its content arrives. */
    private fun pageHeight(): Float {
        if (detail == null && landscapeT4 == null) {
            heightAnimator?.cancel()
            pageHeightTarget = 0f
            return expandedHeight()
        }
        // Closing: the sheet falls from the height the last page had.
        if (flow.page == Page.SHEET && pageHeightTarget != 0f) return shownPageHeight
        val target = expandedHeight()
        if (target == pageHeightTarget) return shownPageHeight
        val from = if (pageHeightTarget == 0f) target else shownPageHeight
        pageHeightTarget = target
        heightAnimator?.cancel()
        if (reduceMotion || expandProgress < 1f || from == target) {
            shownPageHeight = target
        } else {
            shownPageHeight = from
            heightAnimator = ValueAnimator.ofFloat(from, target).apply {
                duration = 300
                interpolator = stashEase
                addUpdateListener {
                    shownPageHeight = it.animatedValue as Float
                    applyVisualState(syncAlpha = false)
                }
                start()
            }
        }
        return shownPageHeight
    }

    private fun visibleSheetHeight(): Float {
        val compact = compactHeight()
        val expanded = pageHeight()
        val frac = if (morphActive && dragMode == DragMode.IDLE) {
            ((expandProgress - 0.14f) / 0.68f).coerceIn(0f, 1f)
        } else {
            expandProgress
        }
        return if (expanded > 0f) compact + (expanded - compact) * frac else compact
    }

    private fun currentSheetTop(): Float {
        val full = sheetShell.height.toFloat()
        if (full <= 0f) return 0f
        return (full - visibleSheetHeight() - openPull).coerceIn(0f, full)
    }

    private fun rectInShell(view: View): RectF? {
        if (!::sheetShell.isInitialized || view.width <= 0 || view.height <= 0) return null
        val shellLoc = IntArray(2)
        val viewLoc = IntArray(2)
        sheetShell.getLocationInWindow(shellLoc)
        view.getLocationInWindow(viewLoc)
        val x = (viewLoc[0] - shellLoc[0]).toFloat()
        val y = (viewLoc[1] - shellLoc[1]).toFloat()
        return RectF(x, y, x + view.width, y + view.height)
    }

    private fun syncMorphGeometry(): Boolean {
        val cardRect = rectInShell(card) ?: return false
        cardRect.offset(0f, -(sheet.translationY + card.translationY))
        val deckOff = card.cardBottomDeckOffset().toFloat()
        cardRect.bottom = (cardRect.bottom - deckOff).coerceAtLeast(cardRect.top)
        val picBottom = (cardRect.top + card.currentPictureHeight().toFloat()).coerceAtMost(cardRect.bottom)
        val startPic = RectF(cardRect.left, cardRect.top, cardRect.right, picBottom)
        val targetView: Pair<View, View>? = if (isLandscape) {
            landscapeT4?.let { it.previewChip to it.chipCover }
        } else {
            customize?.let { it.previewCard to it.cover }
        }
        val (endContainer, endThumb) = targetView ?: return false
        val endContainerRect = rectInShell(endContainer) ?: return false
        val endThumbRect = rectInShell(endThumb) ?: return false
        if (!isLandscape) {
            val topAtRest = (sheetShell.height.toFloat() - pageHeight()).coerceAtLeast(0f)
            val rise = detail?.header?.translationY ?: 0f
            val curTop = detail?.translationY ?: 0f
            val dy = topAtRest - curTop - rise
            endContainerRect.offset(0f, dy)
            endThumbRect.offset(0f, dy)
        }
        morphProxy.landscape = isLandscape
        morphProxy.startCard = cardRect
        morphProxy.startPic = startPic
        morphProxy.startCardRadius = dp(card.cardCornerRadiusDp()).toFloat()
        morphProxy.startPicRadius = dp(card.cardCornerRadiusDp()).toFloat()
        morphProxy.startFlapOverlap = card.cardFlapOverlapPx().toFloat()
        morphProxy.endCard = endContainerRect
        morphProxy.endPic = endThumbRect
        morphProxy.endCardRadius = dp(if (isLandscape) 26 else 16).toFloat()
        morphProxy.endPicRadius = dp(if (isLandscape) 20 else 10).toFloat()
        val data = snapshot
        morphProxy.title = if (data != null) title(data) else ""
        morphProxy.meta = if (data != null) miniMeta(data) else ""
        morphProxy.bitmap = drawnThumbnail
        return true
    }

    private fun applyVisualState(syncAlpha: Boolean = true) {
        if (!::sheetShell.isInitialized) return
        grab.translationY = stripOffset
        card.translationY = stripOffset
        val p = expandProgress.coerceIn(0f, 1f)
        val top = currentSheetTop()
        sheetShell.translationY = dismissOffset
        sheetShell.invalidateOutline()
        host.invalidate()
        val canMorph = morphActive && syncMorphGeometry()
        val morphT = ((p - 0.14f) / 0.68f).coerceIn(0f, 1f)
        val showProxy = canMorph && p > 0.14f && p < 0.82f
        if (showProxy) {
            morphProxy.visibility = View.VISIBLE
            morphProxy.progress = morphT
        } else {
            morphProxy.visibility = View.GONE
        }
        if (syncAlpha) {
            sheet.alpha = 1f
            val rowsAlpha = if (canMorph) (1f - p / 0.18f).coerceIn(0f, 1f) else (1f - p / 0.35f).coerceIn(0f, 1f)
            grab.alpha = if (canMorph) rowsAlpha else (1f - p / 0.2f).coerceIn(0f, 1f)
            if (canMorph) {
                card.setContentFade(rowsAlpha)
                card.alpha = if (p <= 0.14f) 1f else 0f
            } else {
                card.setContentFade(1f)
                card.alpha = rowsAlpha
            }
            if (stripFrame.visibility == View.VISIBLE) stripFrame.alpha = rowsAlpha
            footerRow.alpha = rowsAlpha
            sheet.translationY = if (isLandscape || canMorph) 0f else -(p / 0.35f).coerceIn(0f, 1f) * dp(16)
        }
        detail?.let { expanded ->
            if (canMorph) {
                val contentAlpha = ((p - 0.80f) / 0.20f).coerceIn(0f, 1f)
                if (syncAlpha) {
                    expanded.alpha = if (p > 0.005f) 1f else 0f
                    expanded.header.alpha = contentAlpha
                    expanded.bottomBar.alpha = contentAlpha
                    customize?.groups?.alpha = contentAlpha
                }
                expanded.header.translationY = 0f
                expanded.body.translationY = 0f
                customize?.previewCard?.alpha = if (p >= 0.82f) 1f else 0f
            } else {
                val detailFraction = ((p - 0.5f) / 0.5f).coerceIn(0f, 1f)
                val rise = if (reduceMotion || !syncAlpha) 0f else (1f - detailFraction) * dp(16)
                if (syncAlpha) {
                    expanded.alpha = detailFraction
                    expanded.header.alpha = 1f
                    expanded.bottomBar.alpha = 1f
                    customize?.groups?.alpha = 1f
                }
                expanded.header.translationY = rise
                expanded.body.translationY = rise
                customize?.previewCard?.alpha = 1f
            }
            expanded.translationY = top
            expanded.bottomBar.translationY = -top
            val targetBottomPad = (sheetShell.height.toFloat() - pageHeight()).roundToInt().coerceAtLeast(0)
            if (expanded.body.paddingBottom != targetBottomPad) {
                expanded.body.setPadding(0, 0, 0, targetBottomPad)
            }
        }
        landscapeT4?.let { t4 ->
            if (canMorph) {
                val contentAlpha = ((p - 0.80f) / 0.20f).coerceIn(0f, 1f)
                if (syncAlpha) {
                    t4.alpha = if (p > 0.005f) 1f else 0f
                    t4.topBar.alpha = contentAlpha
                    t4.contentArea.alpha = contentAlpha
                    t4.errorStatus.alpha = contentAlpha
                }
                t4.previewChip.alpha = if (p >= 0.82f) 1f else 0f
            } else {
                if (syncAlpha) {
                    t4.alpha = p
                    t4.topBar.alpha = 1f
                    t4.contentArea.alpha = 1f
                    t4.errorStatus.alpha = 1f
                }
                t4.previewChip.alpha = 1f
            }
            t4.translationY = top
            t4.bottomRow.translationY = -top
            val targetBottomPad = (sheetShell.height.toFloat() - pageHeight()).roundToInt().coerceAtLeast(0)
            if (t4.contentArea.paddingBottom != targetBottomPad) {
                t4.contentArea.setPadding(0, 0, 0, targetBottomPad)
            }
        }
    }

    private fun dismissSheet() {
        if (dismissing || isDestroyed || isFinishing) return
        dismissing = true
        if (flow.receipt == null && !flow.deferred) {
            ShareProbe.discardDraft(applicationContext, flow.draft)
        }
        ui.removeCallbacksAndMessages(null)
        menus.dismiss(immediate = true)
        clearPendingExpandLayout()
        entryAnimator?.cancel()
        expandAnimator?.cancel()
        dismissAnimator?.cancel()
        stripAnimator?.cancel()
        scrim.animate().cancel()
        sheetShell.animate().cancel()
        if (reduceMotion) {
            scrim.animate().alpha(0f).setDuration(200).setInterpolator(LinearInterpolator()).start()
            sheetShell.animate().alpha(0f).setDuration(200).setInterpolator(LinearInterpolator())
                .setUpdateListener { host.invalidate() }
                .withEndAction { finish() }.start()
            return
        }
        val travel = visibleSheetHeight().coerceAtLeast(dp(240).toFloat())
        val startOffset = dismissOffset
        val remaining = ((travel - startOffset) / travel).coerceIn(0.25f, 1f)
        val dur = (260L * remaining).roundToLong().coerceIn(140L, 260L)
        scrim.animate().alpha(0f).setDuration(dur).setInterpolator(LinearInterpolator()).start()
        dismissAnimator = ValueAnimator.ofFloat(startOffset, travel).apply {
            duration = dur
            interpolator = stashEase
            addUpdateListener { anim ->
                dismissOffset = anim.animatedValue as Float
                applyVisualState(syncAlpha = false)
            }
            addListener(object : AnimatorListenerAdapter() {
                override fun onAnimationEnd(animation: Animator) {
                    finish()
                }
            })
            start()
        }
    }

    private fun changeFileName() {
        val input = EditText(this).apply {
            setSingleLine(true)
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
            typeface = Ui.font(this@ShareActivity)
            setTextColor(getColor(R.color.text))
            setHintTextColor(getColor(R.color.muted))
            hint = "Title"
            setText(settings.fileName.orEmpty())
            selectAll()
        }
        val frame = FrameLayout(this).apply {
            setPadding(dp(24), 0, dp(24), 0)
            addView(input, FrameLayout.LayoutParams(-1, -2))
        }
        val dialog = AlertDialog.Builder(this).setTitle("File name").setView(frame)
            .setNegativeButton("Cancel", null).setPositiveButton("Save", null).create()
        dialog.setOnShowListener {
            dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener {
                val name = input.text.toString().trim()
                if (name.length > 150 || name == "." || name == ".." || name.any { it == '/' || it == '\\' || it.isISOControl() }) {
                    input.error = "Enter a file name without slashes (up to 150 characters)"
                } else {
                    setSettings(settings.copy(fileName = name.ifEmpty { null }))
                    dialog.dismiss()
                }
            }
        }
        dialog.show()
        input.requestFocus()
        dialog.window?.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_VISIBLE)
    }

    private fun requestAction(rawRequest: Action) {
        if (flow.busy || flow.receipt != null || flow.waitingForFolder != null || flow.waitingForNotifications != null) return
        val request = when {
            rawRequest == Action.STASH && snapshot == null -> Action.ANYWAY
            rawRequest == Action.ANYWAY && snapshot != null -> Action.STASH
            else -> rawRequest
        }
        if (request == Action.STASH && (snapshot == null || selected.isEmpty())) return
        if (request == Action.ANYWAY && snapshot == null && !flow.loadingLooksPlaylist && flow.loadingUrls.size <= 1 && !flow.slow) return
        flow.error = null
        if (request != Action.NOTIFY && Store.needsShareFolder(this)) {
            pickFolder(request)
            return
        }
        if (!notificationPermission() && (!flow.askedForNotifications || request == Action.NOTIFY) && Build.VERSION.SDK_INT >= 33) {
            if (flow.askedForNotifications && !shouldShowRequestPermissionRationale(Manifest.permission.POST_NOTIFICATIONS)) {
                if (request == Action.NOTIFY) openNotificationSettings()
                else perform(request)
                return
            }
            flow.askedForNotifications = true
            flow.waitingForNotifications = request
            render()
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), NOTIFICATIONS)
        } else perform(request)
    }

    private fun notificationPermission() = Build.VERSION.SDK_INT < 33 ||
        checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED

    private fun openNotificationSettings(channelBlocked: Boolean = false) {
        flow.error = "Turn on notifications to get a reminder"
        render()
        val action = if (channelBlocked) Settings.ACTION_CHANNEL_NOTIFICATION_SETTINGS else Settings.ACTION_APP_NOTIFICATION_SETTINGS
        val settings = Intent(action).putExtra(Settings.EXTRA_APP_PACKAGE, packageName)
        if (channelBlocked) settings.putExtra(Settings.EXTRA_CHANNEL_ID, StashNotifications.FINISHED_CHANNEL)
        startActivity(settings)
    }

    private fun perform(request: Action) {
        if (request == Action.NOTIFY) {
            StashNotifications.ensureChannels(this)
            val notifications = getSystemService(NotificationManager::class.java)
            val blocked = notifications.getNotificationChannel(StashNotifications.FINISHED_CHANNEL)?.importance == NotificationManager.IMPORTANCE_NONE
            if (!notifications.areNotificationsEnabled() || blocked) {
                openNotificationSettings(channelBlocked = notifications.areNotificationsEnabled() && blocked)
                return
            }
        }
        val app = applicationContext
        val state = flow
        if (request != Action.STASH) {
            val startedAt = SystemClock.elapsedRealtime()
            state.busy = true
            val formatPreset = state.loadingFormat
            if (request == Action.ANYWAY && actionBar.isSplit) {
                actionBar.setSplit(false, animate = !reduceMotion)
            }
            render()
            Thread {
                val result = runCatching {
                    ShareProbe.defer(app, state.request, stash = request == Action.ANYWAY, loadingFormat = formatPreset)
                }
                val mainHandler = Handler(Looper.getMainLooper())
                mainHandler.post {
                    result.fold(
                        onSuccess = {
                            if (request == Action.NOTIFY) {
                                state.busy = false
                                state.deferred = true
                                state.update?.invoke()
                            } else {
                                Feedback.stashed()
                                val hold = if (reduceMotion) 0L else (450L - (SystemClock.elapsedRealtime() - startedAt)).coerceAtLeast(0L)
                                mainHandler.postDelayed({
                                    state.busy = false
                                    state.addedLabel = "Added"
                                    state.receipt = ShareReceipt(null)
                                    state.update?.invoke()
                                }, hold)
                            }
                        },
                        onFailure = {
                            state.busy = false
                            state.error = it.message ?: "Could not start background work"
                            state.update?.invoke()
                        },
                    )
                }
            }.start()
            return
        }
        val data = snapshot ?: return
        val draftKey = currentDraftKey()
        val startedAt = SystemClock.elapsedRealtime()
        state.busy = true
        render()
        Thread {
            val result = runCatching { ShareProbe.commitDraftOrSubmit(app, state.draft, data, draftKey) }
            val mainHandler = Handler(Looper.getMainLooper())
            mainHandler.post {
                result.fold(
                    onSuccess = { receipt ->
                        Feedback.stashed()
                        val addedText = if (data.kind == ShareKind.LIVE) "Recording" else "Added"
                        val hold = if (reduceMotion) 0L else (450L - (SystemClock.elapsedRealtime() - startedAt)).coerceAtLeast(0L)
                        mainHandler.postDelayed({
                            state.busy = false
                            state.addedLabel = addedText
                            state.receipt = receipt
                            state.update?.invoke()
                        }, hold)
                    },
                    onFailure = {
                        state.busy = false
                        state.error = it.message ?: "Could not stash"
                        state.update?.invoke()
                    },
                )
            }
        }.start()
    }

    private fun pickFolder(after: Action?) {
        if (flow.busy) return
        flow.waitingForFolder = after
        render()
        @Suppress("DEPRECATION")
        startActivityForResult(Store.pickIntent(), PICK_FOLDER)
    }

    @Deprecated("Platform Activity result API")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode != PICK_FOLDER) return
        val after = flow.waitingForFolder
        flow.waitingForFolder = null
        val uri = data?.data
        if (resultCode == RESULT_OK && uri != null) {
            val stored = runCatching { Store.setFolder(this, uri) }
            if (stored.isSuccess) {
                flow.error = null
                syncDraft()
                if (after != null) {
                    requestAction(after)
                    return
                }
            } else flow.error = "Could not use that folder. Choose another folder."
        }
        render()
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode != NOTIFICATIONS) return
        val request = flow.waitingForNotifications ?: return
        flow.waitingForNotifications = null
        if (request == Action.NOTIFY && !notificationPermission()) {
            flow.error = "Notifications are off"
            render()
        } else perform(request)
    }

    private fun renderCompletion(receipt: ShareReceipt) {
        if (shownCompletion) return
        shownCompletion = true
        val data = snapshot
        if (data != null && !previewDrawn) reveal(data)
        val attachments = flow.request.hasAttachments
        val addedLabel = flow.addedLabel ?: if (data?.kind == ShareKind.LIVE) "Recording" else "Added"
        val importFailed = attachments && receipt.failed > 0
        if (importFailed) {
            closeDetail(animate = false)
            actionBar.setState("stash", null, false, false, false, "", "", false, animate = false)
        } else {
            actionBar.setAdded(addedLabel)
        }
        footer.text = when {
            !attachments -> "In your queue"
            receipt.failed == 0 -> "Saved to ${Store.shareFolderName(this)}"
            receipt.imported == 0 -> if (receipt.failed == 1) "Could not save the file" else "Could not save the files"
            else -> "Saved ${receipt.imported} of ${receipt.imported + receipt.failed} files"
        }
        footer.setTextColor(getColor(if (receipt.failed == 0) R.color.muted else R.color.error))
        if (receipt.jobId != null) {
            customizeButton.text = "View ›"
            customizeButton.visibility = View.VISIBLE
            customizeButton.isEnabled = true
            customizeButton.setOnClickListener { viewQueue() }
        } else {
            customizeButton.visibility = View.GONE
        }
        if (importFailed) {
            val accessibility = getSystemService(AccessibilityManager::class.java)
            val timeout = accessibility.getRecommendedTimeoutMillis(4200, AccessibilityManager.FLAG_CONTENT_TEXT or AccessibilityManager.FLAG_CONTENT_CONTROLS)
            ui.postDelayed({ if (!handoff) dismissSheet() }, timeout.toLong())
        } else {
            val holdMs = if (reduceMotion) 350L else 750L
            ui.postDelayed({ if (!handoff) exitWithX3(addedLabel) }, holdMs)
        }
    }

    private fun exitWithX3(label: String) {
        if (dismissing || isDestroyed || isFinishing) return
        if (reduceMotion) {
            dismissSheet()
            return
        }
        val activeBtn = actionBar.activeButton()
        val btnLoc = IntArray(2)
        val rootLoc = IntArray(2)
        activeBtn.getLocationInWindow(btnLoc)
        root.getLocationInWindow(rootLoc)
        val startW = activeBtn.width.toFloat()
        val startH = activeBtn.height.toFloat()
        if (startW <= 0f || startH <= 0f || root.width <= 0) {
            dismissSheet()
            return
        }
        dismissing = true
        ui.removeCallbacksAndMessages(null)
        menus.dismiss(immediate = true)
        clearPendingExpandLayout()
        entryAnimator?.cancel()
        expandAnimator?.cancel()
        dismissAnimator?.cancel()
        stripAnimator?.cancel()
        scrim.animate().cancel()
        sheetShell.animate().cancel()

        val startX = (btnLoc[0] - rootLoc[0]).toFloat()
        val startY = (btnLoc[1] - rootLoc[1]).toFloat()
        val endW = dp(56).toFloat()
        val endH = dp(20).toFloat()
        val endX = (root.width - endW) / 2f
        val endY = if (topInset >= dp(24)) (topInset - endH) / 2f else dp(6).toFloat()

        val pill = StashFlyPillView(this, label, startX, startY, startW, startH, endX, endY, endW, endH)
        flyPill = pill
        root.addView(pill, FrameLayout.LayoutParams(-1, -1))
        actionBar.visibility = View.INVISIBLE

        val travel = visibleSheetHeight().coerceAtLeast(dp(240).toFloat())
        val startOffset = dismissOffset
        scrim.animate().alpha(0f).setDuration(360L).setInterpolator(LinearInterpolator()).start()
        flyAnimator?.cancel()
        flyAnimator = ValueAnimator.ofFloat(0f, 1f).apply {
            duration = 480L
            interpolator = LinearInterpolator()
            addUpdateListener { anim ->
                val f = anim.animatedValue as Float
                pill.progress = f
                dismissOffset = startOffset + (travel - startOffset) * stashEase.getInterpolation(f)
                applyVisualState(syncAlpha = false)
            }
            addListener(object : AnimatorListenerAdapter() {
                override fun onAnimationEnd(animation: Animator) {
                    (pill.parent as? ViewGroup)?.removeView(pill)
                    if (flyPill === pill) flyPill = null
                    finish()
                }
            })
            start()
        }
    }

    private fun viewQueue() {
        val job = flow.receipt?.jobId
        // The Queue is a screen of the web app (HostActivity), which opens on the job; there is no
        // shared card element to carry across, so the sheet simply hands over.
        startActivity(ShareProbe.queueIntent(this, job).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        finish()
    }

    private fun back() {
        when {
            menus.isShowing -> menus.dismiss()
            flow.busy -> Unit
            isLandscape && landscapeT4 != null -> handleLandscapeBack()
            detail != null -> navigateDetailBackOneLevel()
            else -> dismissSheet()
        }
    }

    private fun navigateDetailBackOneLevel() {
        when (nextDetailBackPage(flow.page, flow.chooserReturnPage, flow.oneItemReturnPage)) {
            Page.CHOOSER -> {
                flow.oneItemIndex = null
                showDetail(Page.CHOOSER, animate = false)
            }
            Page.CUSTOMIZE -> {
                if (flow.page == Page.ONE_ITEM) flow.oneItemIndex = null
                showDetail(Page.CUSTOMIZE, animate = false)
            }
            Page.SHEET -> {
                closeDetail()
            }
            Page.ONE_ITEM, Page.PART, Page.STOP_AFTER -> Unit
        }
    }

    override fun finish() {
        if (Build.VERSION.SDK_INT >= 34) {
            overrideActivityTransition(OVERRIDE_TRANSITION_CLOSE, 0, 0)
        }
        super.finish()
        if (Build.VERSION.SDK_INT < 34) {
            @Suppress("DEPRECATION")
            overridePendingTransition(0, 0)
        }
    }

    @Deprecated("Platform Back API on Android 12 and below")
    override fun onBackPressed() = back()

    override fun onPause() {
        super.onPause()
        if (forwarded) return
        if (::sheetShell.isInitialized) sheetShell.settleInterruptedDrag()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (!hasFocus && ::sheetShell.isInitialized) sheetShell.settleInterruptedDrag()
    }

    override fun onStop() {
        super.onStop()
        if (forwarded) return
        if (handoff && !isFinishing) finish()
    }

    @Deprecated("Preserve an in-flight share across configuration changes")
    override fun onRetainNonConfigurationInstance(): Any? = if (::flow.isInitialized) flow else null

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        if (!::flow.isInitialized) return
        outState.putString("screen", flow.page.name)
        outState.putString("chooserReturnPage", flow.chooserReturnPage.name)
        outState.putString("oneItemReturnPage", flow.oneItemReturnPage.name)
        outState.putInt("oneItemIndex", flow.oneItemIndex ?: -1)
        outState.putString("landscapeTab", flow.landscapeTab.name)
        flow.settings?.let { s ->
            outState.putString("mode", s.mode)
            outState.putInt("quality", s.maxHeight ?: 0)
            outState.putBoolean("compat", s.compat)
            outState.putBoolean("subtitles", s.subtitles)
            outState.putString("fileName", s.fileName)
            outState.putBoolean("remember", s.remember)
            outState.putBoolean("embedThumbnail", s.embedThumbnail)
            outState.putBoolean("playlistFolder", s.playlistFolder)
            s.start?.let { outState.putDouble("timingStart", it) }
            s.end?.let { outState.putDouble("timingEnd", it) }
            s.stopAfter?.let { outState.putLong("timingStopAfter", it) }
            s.stopAt?.let { outState.putLong("timingStopAt", it) }
        }
        if (flow.itemOverrides.isNotEmpty()) {
            val ov = org.json.JSONObject()
            flow.itemOverrides.forEach { (idx, s) ->
                ov.put(idx.toString(), org.json.JSONObject().apply {
                    put("mode", s.mode)
                    put("quality", s.maxHeight ?: 0)
                    put("compat", s.compat)
                    put("subtitles", s.subtitles)
                    put("fileName", s.fileName ?: org.json.JSONObject.NULL)
                    put("remember", s.remember)
                    put("embedThumbnail", s.embedThumbnail)
                    put("playlistFolder", s.playlistFolder)
                })
            }
            outState.putString("itemOverrides", ov.toString())
        }
        flow.selected?.let { outState.putIntArray("selected", it.toIntArray()) }
        outState.putString("waitingForFolder", flow.waitingForFolder?.name)
        outState.putString("waitingForNotifications", flow.waitingForNotifications?.name)
        outState.putBoolean("askedForNotifications", flow.askedForNotifications)
        outState.putString("loadingFormat", flow.loadingFormat.name)
    }

    private fun restore(state: Flow, saved: Bundle?) {
        if (saved == null) return
        saved.getString("screen")?.let { runCatching { Page.valueOf(it) }.getOrNull()?.let { p -> state.page = p } }
        saved.getString("chooserReturnPage")?.let { runCatching { Page.valueOf(it) }.getOrNull()?.let { p -> state.chooserReturnPage = p } }
        saved.getString("oneItemReturnPage")?.let { runCatching { Page.valueOf(it) }.getOrNull()?.let { p -> state.oneItemReturnPage = p } }
        val itemIdx = saved.getInt("oneItemIndex", -1)
        state.oneItemIndex = if (itemIdx >= 0) itemIdx else null
        saved.getString("landscapeTab")?.let { runCatching { StashLandscapeT4.Tab.valueOf(it) }.getOrNull()?.let { t -> state.landscapeTab = t } }
        saved.getString("mode")?.let { mode ->
            state.settings = ShareSettings(
                mode = mode,
                maxHeight = saved.getInt("quality").takeIf { it > 0 },
                compat = saved.getBoolean("compat"),
                subtitles = saved.getBoolean("subtitles"),
                fileName = saved.getString("fileName"),
                remember = saved.getBoolean("remember"),
                embedThumbnail = saved.getBoolean("embedThumbnail"),
                playlistFolder = saved.getBoolean("playlistFolder", true),
                start = if (saved.containsKey("timingStart")) saved.getDouble("timingStart") else null,
                end = if (saved.containsKey("timingEnd")) saved.getDouble("timingEnd") else null,
                stopAfter = if (saved.containsKey("timingStopAfter")) saved.getLong("timingStopAfter") else null,
                stopAt = if (saved.containsKey("timingStopAt")) saved.getLong("timingStopAt") else null,
            )
        }
        saved.getString("itemOverrides")?.let { json ->
            runCatching {
                val ov = org.json.JSONObject(json)
                val keys = ov.keys()
                while (keys.hasNext()) {
                    val key = keys.next()
                    val idx = key.toIntOrNull() ?: continue
                    val o = ov.optJSONObject(key) ?: continue
                    state.itemOverrides[idx] = ShareSettings(
                        mode = o.optString("mode", "video"),
                        maxHeight = o.optInt("quality", 0).takeIf { it > 0 },
                        compat = o.optBoolean("compat", false),
                        subtitles = o.optBoolean("subtitles", false),
                        fileName = if (o.isNull("fileName")) null else o.optString("fileName"),
                        remember = o.optBoolean("remember", false),
                        embedThumbnail = o.optBoolean("embedThumbnail", false),
                        playlistFolder = o.optBoolean("playlistFolder", true),
                    )
                }
            }
        }
        state.selected = saved.getIntArray("selected")?.toSet()
        state.waitingForFolder = saved.getString("waitingForFolder")?.let(Action::valueOf)
        state.waitingForNotifications = saved.getString("waitingForNotifications")?.let(Action::valueOf)
        state.askedForNotifications = saved.getBoolean("askedForNotifications")
        saved.getString("loadingFormat")?.let {
            runCatching { LoadingFormatPreset.valueOf(it) }.getOrNull()?.let { p -> state.loadingFormat = p }
        }
    }

    override fun onDestroy() {
        if (!::flow.isInitialized) {
            super.onDestroy()
            return
        }
        ShareProbe.markFlowInactive(flow.request.id)
        openAnimator?.cancel()
        if (isFinishing && !isChangingConfigurations && flow.receipt == null && !flow.deferred) {
            ShareProbe.discardDraft(applicationContext, flow.draft)
        }
        flow.update = null
        ui.removeCallbacksAndMessages(null)
        menus.dismiss(immediate = true)
        clearPendingExpandLayout()
        entryAnimator?.cancel()
        expandAnimator?.cancel()
        dismissAnimator?.cancel()
        stripAnimator?.cancel()
        flyAnimator?.cancel()
        flyPill?.let { (it.parent as? android.view.ViewGroup)?.removeView(it) }
        flyPill = null
        super.onDestroy()
    }

    private inner class SheetHost(ctx: Context) : FrameLayout(ctx) {
        private val flarePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = ctx.getColor(R.color.bg) }
        private val flarePath = Path()
        private val flareRadius = dp(24).toFloat()

        init {
            setWillNotDraw(false)
        }

        override fun onDraw(canvas: Canvas) {
            if (sheetShell.visibility != View.VISIBLE || sheetShell.width <= 0 || sheetShell.height <= 0) return
            if (sheetShell.width >= width) return
            val b = sheetShell.bottom + sheetShell.translationY
            if (b <= 0f) return
            val r = flareRadius
            flarePaint.alpha = (sheetShell.alpha * 255f).roundToInt().coerceIn(0, 255)
            val l = sheetShell.left.toFloat()
            if (l > 0f) {
                flarePath.rewind()
                flarePath.moveTo(l, b - r)
                flarePath.lineTo(l + 1f, b - r)
                flarePath.lineTo(l + 1f, b)
                flarePath.lineTo(l - r, b)
                flarePath.arcTo(l - 2f * r, b - 2f * r, l, b, 90f, -90f, false)
                flarePath.close()
                canvas.drawPath(flarePath, flarePaint)
            }
            val rt = sheetShell.right.toFloat()
            if (rt < width.toFloat()) {
                flarePath.rewind()
                flarePath.moveTo(rt, b - r)
                flarePath.lineTo(rt - 1f, b - r)
                flarePath.lineTo(rt - 1f, b)
                flarePath.lineTo(rt + r, b)
                flarePath.arcTo(rt, b - 2f * r, rt + 2f * r, b, 90f, 90f, false)
                flarePath.close()
                canvas.drawPath(flarePath, flarePaint)
            }
        }
    }

    private inner class SheetShell(ctx: Context) : FrameLayout(ctx) {
        private var activePointerId = MotionEvent.INVALID_POINTER_ID
        private var downX = 0f
        private var downY = 0f
        private var dragAnchorRawY = 0f
        private var lastMoveRawY = 0f
        private var dragTravelAccum = 0f
        private var touchInGrab = false
        private var touchInDetailHeader = false
        private var tracker: VelocityTracker? = null

        override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
            val available = MeasureSpec.getSize(widthMeasureSpec)
            val capped = min(available, dp(if (isLandscape) 520 else 460))
            super.onMeasure(MeasureSpec.makeMeasureSpec(capped, MeasureSpec.EXACTLY), heightMeasureSpec)
        }

        override fun dispatchTouchEvent(ev: MotionEvent): Boolean {
            if (dismissing) return true
            if (dragMode == DragMode.IDLE && ev.actionMasked == MotionEvent.ACTION_DOWN) {
                val top = currentSheetTop() + translationY
                if (ev.y < top) return false
            }
            return super.dispatchTouchEvent(ev)
        }

        override fun onInterceptTouchEvent(ev: MotionEvent): Boolean {
            if (dismissing || menus.isShowing || flow.busy) return false
            when (ev.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    dragMode = DragMode.IDLE
                    recordTouchDown(ev)
                    return false
                }
                MotionEvent.ACTION_MOVE -> return maybeStartDrag(ev)
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    activePointerId = MotionEvent.INVALID_POINTER_ID
                    touchInDetailHeader = false
                    recycleTracker()
                    return false
                }
            }
            return false
        }

        private fun recordTouchDown(ev: MotionEvent) {
            activePointerId = ev.getPointerId(0)
            downX = ev.rawX
            downY = ev.rawY
            touchInGrab = (detail == null || expandProgress < 0.5f) && landscapeT4 == null && isInDragHandle(ev)
            touchInDetailHeader = !isLandscape && detail != null && expandProgress >= 0.5f &&
                (isInDetailHeader(ev) || isInDragHandle(ev))
            recycleTracker()
            tracker = VelocityTracker.obtain().apply { addMovement(ev) }
        }

        private fun maybeStartDrag(ev: MotionEvent): Boolean {
            if (activePointerId == MotionEvent.INVALID_POINTER_ID) return false
            tracker?.addMovement(ev)
            val dx = ev.rawX - downX
            val dy = ev.rawY - downY
            if (abs(dy) <= touchSlop || abs(dy) <= abs(dx)) return false
            if (isLandscape) {
                val canClose = dy > 0f && if (landscapeT4 != null) !canDetailScrollUp() else !sheet.canScrollVertically(-1)
                if (!canClose) return false
            } else if (detail == null || expandProgress < 0.5f) {
                val canMove = touchInGrab || !sheet.canScrollVertically(if (dy > 0f) -1 else 1)
                if (!canMove) return false
            } else if (dy <= 0f || !touchInDetailHeader) {
                return false
            }
            beginDrag(ev)
            return true
        }

        override fun onTouchEvent(ev: MotionEvent): Boolean {
            if (dismissing) return true
            if (dragMode == DragMode.IDLE) {
                when (ev.actionMasked) {
                    MotionEvent.ACTION_DOWN -> {
                        recordTouchDown(ev)
                        return true
                    }
                    MotionEvent.ACTION_MOVE -> {
                        if (maybeStartDrag(ev)) return true
                    }
                    MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                        activePointerId = MotionEvent.INVALID_POINTER_ID
                        touchInDetailHeader = false
                        recycleTracker()
                    }
                }
                return super.onTouchEvent(ev)
            }
            tracker?.addMovement(ev)
            when (ev.actionMasked) {
                MotionEvent.ACTION_POINTER_UP -> {
                    val liftedIndex = ev.actionIndex
                    if (ev.getPointerId(liftedIndex) == activePointerId) {
                        val nextIndex = if (liftedIndex == 0) 1 else 0
                        if (nextIndex < ev.pointerCount) {
                            dragTravelAccum += lastMoveRawY - dragAnchorRawY
                            activePointerId = ev.getPointerId(nextIndex)
                            dragAnchorRawY = ev.rawY
                            lastMoveRawY = ev.rawY
                        }
                    }
                    return true
                }
                MotionEvent.ACTION_MOVE -> {
                    lastMoveRawY = ev.rawY
                    val travel = dragTravelAccum + (ev.rawY - dragAnchorRawY)
                    dismissOffset = travel.coerceAtLeast(0f)
                    openPull = if (canOpenFromCompact()) (-travel).coerceIn(0f, openRange()) else 0f
                    scrim.alpha = (1f - dismissOffset / visibleSheetHeight().coerceAtLeast(1f)).coerceIn(0f, 1f)
                    applyVisualState()
                    return true
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    tracker?.computeCurrentVelocity(1000)
                    val vy = tracker?.yVelocity ?: 0f
                    val travel = dragTravelAccum + (ev.rawY - dragAnchorRawY)
                    recycleTracker()
                    dragMode = DragMode.IDLE
                    activePointerId = MotionEvent.INVALID_POINTER_ID
                    touchInDetailHeader = false
                    val decision = if (ev.actionMasked == MotionEvent.ACTION_CANCEL) {
                        HeaderDrag.SPRING_BACK
                    } else {
                        decideHeaderDrag(travel, vy, resources.displayMetrics.density)
                    }
                    when (decision) {
                        HeaderDrag.CLOSE -> dismissSheet()
                        HeaderDrag.OPEN_APP -> openApp()
                        HeaderDrag.SPRING_BACK -> springBack()
                    }
                    return true
                }
            }
            return true
        }

        fun settleInterruptedDrag() {
            if (dragMode == DragMode.IDLE) return
            dragMode = DragMode.IDLE
            activePointerId = MotionEvent.INVALID_POINTER_ID
            touchInDetailHeader = false
            recycleTracker()
            if (!dismissing) springBack()
        }

        private fun beginDrag(ev: MotionEvent) {
            clearPendingExpandLayout()
            entryAnimator?.cancel()
            expandAnimator?.cancel()
            dismissAnimator?.cancel()
            dragMode = DragMode.DRAG
            dragTravelAccum = ev.rawY - downY
            dragAnchorRawY = ev.rawY
            lastMoveRawY = ev.rawY
        }

        private fun isInDragHandle(ev: MotionEvent): Boolean {
            val top = currentSheetTop()
            return ev.y >= top && ev.y <= top + dp(40)
        }

        private fun isInDetailHeader(ev: MotionEvent): Boolean {
            val expanded = detail ?: return false
            return ev.y <= expanded.translationY + expanded.header.bottom
        }

        private fun canDetailScrollUp(): Boolean {
            val t4 = landscapeT4 ?: return false
            for (i in 0 until t4.contentArea.childCount) {
                if (t4.contentArea.getChildAt(i).canScrollVertically(-1)) return true
            }
            return false
        }

        private fun recycleTracker() {
            tracker?.recycle()
            tracker = null
        }
    }

    /** Drag up from the compact sheet only; sub-pages and landscape never open the app. */
    private fun canOpenFromCompact() = !isLandscape && (detail == null || expandProgress < 0.5f)

    private fun openRange(): Float = (sheetShell.height - compactHeight()).coerceAtLeast(0f)

    /** Springs the drag offsets back to rest and keeps the current page. */
    private fun springBack() {
        dismissAnimator?.cancel()
        val startDismiss = dismissOffset
        val startOpen = openPull
        val startScrim = scrim.alpha
        if (reduceMotion || (startDismiss == 0f && startOpen == 0f)) {
            dismissOffset = 0f
            openPull = 0f
            scrim.alpha = 1f
            applyVisualState()
            return
        }
        dismissAnimator = ValueAnimator.ofFloat(1f, 0f).apply {
            duration = 220L
            interpolator = stashEase
            addUpdateListener { anim ->
                val t = anim.animatedValue as Float
                dismissOffset = startDismiss * t
                openPull = startOpen * t
                scrim.alpha = startScrim + (1f - startScrim) * (1f - t)
                applyVisualState(syncAlpha = false)
            }
            start()
        }
    }

    /**
     * Grows the sheet to full height, fades the scrim to the app background, then hands off to
     * MainActivity with no window animation. The queued draft is cleaned up by onDestroy, as on dismiss.
     */
    private fun openApp() {
        if (dismissing || isDestroyed || isFinishing) return
        dismissing = true
        handoff = true
        ui.removeCallbacksAndMessages(null)
        menus.dismiss(immediate = true)
        clearPendingExpandLayout()
        expandAnimator?.cancel()
        dismissAnimator?.cancel()
        // NEW_TASK keeps the app out of this sheet's task, which has no affinity. Home opens with the link.
        val main = Intent(this, HostActivity::class.java)
            .setAction(Intent.ACTION_SEND)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP)
            .putExtra(Intent.EXTRA_TEXT, flow.request.text)
        val noAnimation = ActivityOptions.makeCustomAnimation(this, 0, 0).toBundle()
        val launch = { startActivity(main, noAnimation) }
        val bg = getColor(R.color.bg)
        if (reduceMotion) {
            openPull = openRange()
            scrim.setBackgroundColor(bg)
            scrim.alpha = 1f
            applyVisualState()
            launch()
            return
        }
        val fromOpen = openPull
        val toOpen = openRange()
        openAnimator?.cancel()
        openAnimator = ValueAnimator.ofFloat(0f, 1f).apply {
            duration = 200L
            interpolator = stashEase
            addUpdateListener { anim ->
                val t = anim.animatedValue as Float
                openPull = fromOpen + (toOpen - fromOpen) * t
                scrim.setBackgroundColor(ArgbEvaluator().evaluate(t, 0x9E000000.toInt(), bg) as Int)
                scrim.alpha = 1f
                sheet.alpha = 1f - t
                actionSlot.alpha = 1f - t
                applyVisualState(syncAlpha = false)
            }
            addListener(object : AnimatorListenerAdapter() {
                override fun onAnimationEnd(animation: Animator) = launch()
            })
            start()
        }
    }

    private companion object {
        const val PICK_FOLDER = 1
        const val NOTIFICATIONS = 2
    }
}

internal enum class HeaderDrag { CLOSE, OPEN_APP, SPRING_BACK }

private const val HEADER_DRAG_DP = 120f
private const val HEADER_FLING_MIN_DP = 24f
private const val HEADER_FLING_DP_PER_SEC = 1000f

/** dyPx is finger travel since touch-down, positive when dragging down; velocity uses the same sign. */
internal fun decideHeaderDrag(dyPx: Float, velocityPxPerSec: Float, density: Float): HeaderDrag {
    val dy = dyPx / density
    val vy = velocityPxPerSec / density
    return when {
        dy >= HEADER_DRAG_DP || (dy >= HEADER_FLING_MIN_DP && vy >= HEADER_FLING_DP_PER_SEC) -> HeaderDrag.CLOSE
        dy <= -HEADER_DRAG_DP || (dy <= -HEADER_FLING_MIN_DP && vy <= -HEADER_FLING_DP_PER_SEC) -> HeaderDrag.OPEN_APP
        else -> HeaderDrag.SPRING_BACK
    }
}

internal fun nextDetailBackPage(
    currentPage: ShareSheetPage,
    chooserReturnPage: ShareSheetPage,
    oneItemReturnPage: ShareSheetPage,
): ShareSheetPage = when (currentPage) {
    ShareSheetPage.ONE_ITEM -> oneItemReturnPage
    ShareSheetPage.PART, ShareSheetPage.STOP_AFTER -> ShareSheetPage.CUSTOMIZE
    ShareSheetPage.CHOOSER -> if (chooserReturnPage == ShareSheetPage.CUSTOMIZE) ShareSheetPage.CUSTOMIZE else ShareSheetPage.SHEET
    ShareSheetPage.CUSTOMIZE, ShareSheetPage.SHEET -> ShareSheetPage.SHEET
}

internal fun computePortraitExpandedHeight(
    sheetMaxHeight: Int,
    compactHeight: Int,
    headerHeight: Int,
    contentHeight: Int,
    bottomBarHeight: Int,
    bottomPadding: Int,
    maxRatio: Float = 0.94f,
): Int {
    if (sheetMaxHeight <= 0) return 0
    val maxPortraitH = maxOf(compactHeight, (sheetMaxHeight * maxRatio).roundToInt())
    if (contentHeight <= 0) return maxPortraitH
    val needed = headerHeight + contentHeight + bottomBarHeight + bottomPadding
    return needed.coerceAtMost(maxPortraitH)
}

internal fun computeLandscapeExpandedHeight(
    sheetMaxHeight: Int,
    compactHeight: Int,
    contentHeight: Int,
    bottomPadding: Int,
    maxRatio: Float = 0.94f,
): Int {
    if (sheetMaxHeight <= 0) return 0
    val maxLandscapeH = maxOf(compactHeight, (sheetMaxHeight * maxRatio).roundToInt())
    if (contentHeight <= 0) return maxLandscapeH
    val needed = contentHeight + bottomPadding
    return needed.coerceAtMost(maxLandscapeH)
}
