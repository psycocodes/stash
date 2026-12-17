package dev.download.app

import android.Manifest
import android.animation.Animator
import android.animation.AnimatorListenerAdapter
import android.animation.ValueAnimator
import android.app.Activity
import android.app.ActivityOptions
import android.app.AlertDialog
import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Outline
import android.graphics.Paint
import android.graphics.Path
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
class ShareActivity : Activity() {
    private enum class Page { SHEET, CUSTOMIZE, CHOOSER }
    private enum class Action { STASH, ANYWAY, NOTIFY }

    private class Flow(var request: ShareRequest) {
        var started = SystemClock.elapsedRealtime()
        var preview: Result<ShareSnapshot>? = null
        var settings: ShareSettings? = null
        var selected: Set<Int>? = null
        var page = Page.SHEET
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

    private enum class DragMode { IDLE, FROM_COMPACT, FROM_DETAIL }

    private lateinit var flow: Flow
    private val ui = Handler(Looper.getMainLooper())
    private val reduceMotion get() = !ValueAnimator.areAnimatorsEnabled()
    private lateinit var root: FrameLayout
    private lateinit var host: SheetHost
    private lateinit var sheetShell: SheetShell
    private lateinit var sheet: ScrollView
    private lateinit var pane: LinearLayout
    private lateinit var grab: FrameLayout
    private lateinit var card: StashCard
    private lateinit var strip: StashStrip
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
    private var detail: StashDetail? = null
    private var chooser: StashChooser? = null
    private var customize: StashCustomize? = null
    private var expandAnimator: ValueAnimator? = null
    private var dismissAnimator: ValueAnimator? = null
    private var stripAnimator: ValueAnimator? = null
    private var entryAnimator: ValueAnimator? = null
    private var flyAnimator: ValueAnimator? = null
    private var flyPill: StashFlyPillView? = null
    private var pendingExpandOnLayout: View.OnLayoutChangeListener? = null
    private var expandProgress = 0f
    private var dismissOffset = 0f
    private var stripOffset = 0f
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
    private val flingVelocity by lazy { max(ViewConfiguration.get(this).scaledMinimumFlingVelocity * 4, dp(500)).toFloat() }

    private val snapshot: ShareSnapshot? get() = flow.preview?.getOrNull()
    private val settings: ShareSettings get() = flow.settings ?: ShareSettings()
    private val selected: Set<Int> get() = flow.selected.orEmpty()

    @Suppress("DEPRECATION")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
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
        pane.addView(grab, LinearLayout.LayoutParams(-1, dp(34)))
        card = StashCard(this)
        pane.addView(card, LinearLayout.LayoutParams(-1, -2))
        strip = StashStrip(this, menus)
        formatRow = StashFormatRow(this) { preset ->
            flow.loadingFormat = preset
        }.apply {
            setPreset(flow.loadingFormat)
            visibility = View.GONE
        }
        stripFrame = FrameLayout(this).apply {
            clipChildren = true
            visibility = View.GONE
            addView(strip, FrameLayout.LayoutParams(-1, dp(60), Gravity.BOTTOM))
            addView(formatRow, FrameLayout.LayoutParams(-1, -2, Gravity.BOTTOM))
        }
        pane.addView(stripFrame, LinearLayout.LayoutParams(-1, dp(72)))
        footer = stashText(this, "Looking at the link…", 13, R.color.muted).apply {
            gravity = Gravity.CENTER_VERTICAL
            maxLines = 3
            ellipsize = TextUtils.TruncateAt.END
            accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        }
        customizeButton = stashText(this, "Customize ›", 14, weight = 500).apply {
            setPadding(dp(8), 0, 0, 0)
            gravity = Gravity.CENTER_VERTICAL
            isFocusable = true
            visibility = View.GONE
            setOnClickListener { showDetail(Page.CUSTOMIZE) }
        }
        footerRow = LinearLayout(this).apply {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = dp(48)
            setPadding(dp(4), 0, dp(4), 0)
            addView(footer, LinearLayout.LayoutParams(0, -2, 1f))
            addView(customizeButton, LinearLayout.LayoutParams(-2, dp(48)))
        }
        pane.addView(footerRow, LinearLayout.LayoutParams(-1, -2))
        actionBar = StashSplitActionBar(
            this,
            onSingle = { requestAction(Action.STASH) },
            onLeft = { requestAction(Action.NOTIFY) },
            onRight = { requestAction(Action.ANYWAY) },
        )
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
            addView(actionSlot, FrameLayout.LayoutParams(-1, -2, Gravity.BOTTOM))
            addOnLayoutChangeListener { _, _, top, _, bottom, _, oldTop, _, oldBottom ->
                if (bottom - top != oldBottom - oldTop) applyVisualState()
            }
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
        host.addView(sheetShell, FrameLayout.LayoutParams(-1, -1, Gravity.CENTER_HORIZONTAL))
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
        host.setPadding(left, top, right, 0)
        actionSlot.setPadding(dp(12), 0, dp(12), dp(16) + bottom)
        detail?.setPadding(0, 0, 0, bottom)
        syncActionSlotSpace()
    }

    private fun actionSlotHeight(): Int = max(dp(70) + bottomInset, actionSlot.height)

    private fun syncActionSlotSpace() {
        if (!::sheet.isInitialized || !::actionSlot.isInitialized) return
        val actionSpace = actionSlotHeight()
        sheet.setPadding(dp(12), 0, dp(12), actionSpace)
        detail?.bottomBar?.setPadding(0, 0, 0, max(dp(80), actionSpace - bottomInset))
        updateCardMaxHeight()
    }

    private fun updateCardMaxHeight() {
        if (!::host.isInitialized || !::card.isInitialized) return
        val hostH = if (host.height > 0) host.height else resources.displayMetrics.heightPixels
        val usable = (hostH - host.paddingTop - host.paddingBottom).coerceAtLeast(0)
        if (usable == 0) return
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
                if (stripFrame.visibility != View.VISIBLE || formatRow.visibility != View.VISIBLE) {
                    stripFrame.visibility = View.VISIBLE
                    formatRow.visibility = View.VISIBLE
                    strip.visibility = View.GONE
                    formatRow.setPreset(flow.loadingFormat)
                    updateCardMaxHeight()
                }
            } else {
                card.setLoadingInfo("Reading the file…", "")
                if (stripFrame.visibility == View.VISIBLE) {
                    stripFrame.visibility = View.GONE
                    formatRow.visibility = View.GONE
                    strip.visibility = View.GONE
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
        if (detail == null) showPendingReadySheet()
        if (settings.embedThumbnail && !data.canEmbedThumbnail(settings)) flow.settings = settings.copy(embedThumbnail = false)
        if (settings.fileName != null && !nameable(data)) flow.settings = settings.copy(fileName = null)
        if (!previewDrawn) reveal(data)
        if (flow.thumbnail != null && drawnThumbnail !== flow.thumbnail) {
            drawnThumbnail = flow.thumbnail
            drawnThumbnail?.let(card::updateThumbnail)
            customize?.preview(title(data), miniMeta(data), drawnThumbnail)
        }
        if (flow.page != Page.SHEET && detail == null) showDetail(flow.page, animate = false)
        val visibleSettings = stripSettings(data)
        if (visibleSettings.isNotEmpty()) strip.setSettings(visibleSettings)
        when (data.kind) {
            ShareKind.PLAYLIST -> card.updateNumber(cardNumber(data), data.playlistLabels(selected).cardLabel)
            ShareKind.LINKS -> card.updateNumber(cardNumber(data))
            else -> Unit
        }
        footer.text = flow.error ?: if (Store.needsShareFolder(this)) "Choose a folder" else "Saves to ${Store.shareFolderName(this)}"
        footer.setTextColor(getColor(if (flow.error == null) R.color.muted else R.color.error))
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
        detail?.let { expanded ->
            expanded.status.text = flow.error.orEmpty()
            expanded.status.visibility = if (flow.error != null) View.VISIBLE else View.GONE
            if (flow.page == Page.CHOOSER) {
                val total = if (data.kind == ShareKind.PLAYLIST) data.selected.size else data.items.size
                expanded.count.text = "${selected.size} of $total"
                chooser?.update(selected)
            } else {
                val download = downloadSettings(data)
                val embed = when {
                    data.canEmbedThumbnail(settings) -> StashToggle("Embed thumbnail", settings.embedThumbnail) {
                        setSettings(settings.copy(embedThumbnail = it))
                    }
                    download.isNotEmpty() && data.kind != ShareKind.LIVE -> StashToggle("Embed thumbnail", false,
                        "Available for one video with a thumbnail in MP4 or M4A")
                    else -> null
                }
                val rememberHost = data.rows.firstOrNull { it.available && !it.fixed }?.data?.str("host") ?: data.host
                customize?.update(download, savingSettings(data),
                    embed = embed,
                    remember = rememberHost.takeIf { it.isNotBlank() && download.isNotEmpty() && data.kind != ShareKind.LIVE }
                        ?.let { host -> StashToggle("Remember for $host", settings.remember) { setSettings(settings.copy(remember = it)) } })
            }
        }
    }

    private fun reveal(data: ShareSnapshot) {
        previewDrawn = true
        val (label, number) = when (data.kind) {
            ShareKind.VIDEO -> (if (data.duration != null) "Length" else "") to stashDuration(data.duration).orEmpty()
            ShareKind.PLAYLIST -> data.playlistLabels(selected).cardLabel to cardNumber(data)
            ShareKind.LINKS -> "Links" to cardNumber(data)
            ShareKind.FILE -> "" to stashSize(data.bytes(settings)).orEmpty()
            ShareKind.LIVE -> "Stream" to "Live"
        }
        drawnThumbnail = flow.thumbnail
        card.reveal(source(data), meta(data), title(data), label, number, drawnThumbnail,
            live = data.kind == ShareKind.LIVE, file = data.kind == ShareKind.FILE, links = data.kind == ShareKind.LINKS, animate = animateReady)
        syncDraft()
        formatRow.visibility = View.GONE
        if (stripSettings(data).isNotEmpty()) {
            val beforeHeight = sheet.height
            stripFrame.visibility = View.VISIBLE
            strip.visibility = View.VISIBLE
            updateCardMaxHeight()
            if (animateReady && !reduceMotion && beforeHeight > 0) {
                strip.alpha = 0f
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
                            strip.animate().cancel()
                            strip.animate().alpha(1f).setStartDelay(80).setDuration(200).setInterpolator(stashEase).start()
                        } else {
                            strip.alpha = 1f
                        }
                        return true
                    }
                })
            } else if (animateReady) {
                strip.alpha = 0f
                strip.animate().cancel()
                strip.animate().alpha(1f).setDuration(200).setInterpolator(LinearInterpolator()).start()
            } else {
                strip.alpha = 1f
            }
        } else {
            strip.visibility = View.GONE
            stripFrame.visibility = View.GONE
            updateCardMaxHeight()
        }
    }

    private fun renderProbeError(failure: Throwable) {
        showPendingReadySheet()
        formatRow.visibility = View.GONE
        strip.visibility = View.GONE
        stripFrame.visibility = View.GONE
        updateCardMaxHeight()
        actionBar.setState(
            singleLabel = "Stash",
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
        waitForThumbnailUntil = 0L
        previewDrawn = false
        stripFrame.animate().cancel()
        strip.animate().cancel()
        strip.alpha = 1f
        stripFrame.alpha = 1f
        strip.visibility = View.GONE
        formatRow.visibility = View.GONE
        stripFrame.visibility = View.GONE
        updateCardMaxHeight()
        actionBar.setState("Stash", null, false, false, false, "", "", false, animate = false)
        customizeButton.animate().cancel()
        customizeButton.text = "Customize ›"
        customizeButton.visibility = View.GONE
        customizeButton.setOnClickListener { showDetail(Page.CUSTOMIZE) }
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
        val size = stashSize(data.bytes(settings, selected))
        val n = selected.size
        val label = if (flow.busy) {
            "Stashing…"
        } else {
            stashActionLabel(
                kind = data.kind,
                allKinds = data.rows.map { it.mediaKind },
                selectedKinds = selected.sorted().mapNotNull { data.rows.getOrNull(it)?.mediaKind },
                selectedCount = n,
                hasAttachments = flow.request.hasAttachments,
            )
        }
        button.setLabel(label, size.takeUnless { flow.busy }, enabled && n > 0, live = data.kind == ShareKind.LIVE && !flow.busy)
    }

    private fun stripSettings(data: ShareSnapshot): List<StashSetting> = when (data.kind) {
        ShareKind.PLAYLIST, ShareKind.LINKS -> {
            val total = data.items.size
            val label = when {
                data.kind == ShareKind.PLAYLIST && selected == data.selected -> "All ${selected.size}"
                selected.size == total -> "All $total"
                else -> "${selected.size} of $total"
            }
            val items = StashSetting("Items", label, open = { showDetail(Page.CHOOSER) })
            if (hasConfigurableMedia(data)) listOf(items, format(data), quality(data)) else listOf(items)
        }
        ShareKind.VIDEO -> downloadSettings(data)
        ShareKind.LIVE -> downloadSettings(data)
        ShareKind.FILE -> emptyList()
    }

    private fun downloadSettings(data: ShareSnapshot): List<StashSetting> = when (data.kind) {
        ShareKind.LIVE -> listOf(
            StashSetting("Stop after", "I stop it", listOf(StashChoice("I stop it", null, true) {})),
            StashSetting("Format", data.liveFormat?.uppercase()?.let { "$it · as aired" } ?: "As aired"),
        )
        ShareKind.FILE -> emptyList()
        else -> if (hasConfigurableMedia(data)) listOf(format(data), quality(data), subtitles(data)) else emptyList()
    }

    private fun hasConfigurableMedia(data: ShareSnapshot) = data.rows.any { it.available && !it.fixed } &&
        (data.kind != ShareKind.PLAYLIST || data.playlistLabels(selected).hasMediaChoices)

    private fun formatLabel(mode: String, compat: Boolean) = when {
        mode == "audio" && compat -> "Audio · M4A"
        mode == "audio" -> "Audio only"
        compat -> "Video · MP4"
        else -> "Video"
    }

    private fun format(data: ShareSnapshot): StashSetting {
        val choices = data.choices.groupBy { it.mode to it.compat }.map { (kind, group) ->
            val preferred = group.firstOrNull { it.maxHeight == settings.maxHeight } ?: group.first()
            val options = preferred.applyTo(settings)
            StashChoice(formatLabel(kind.first, kind.second), stashSize(data.bytes(options, selected)),
                kind.first == settings.mode && kind.second == settings.compat) { setSettings(options) }
        }
        return StashSetting("Format", formatLabel(settings.mode, settings.compat), choices)
    }

    private fun quality(data: ShareSnapshot): StashSetting {
        val candidates = data.choices.filter { it.mode == settings.mode && it.compat == settings.compat }
            .sortedByDescending { it.maxHeight ?: Int.MAX_VALUE }
        val current = candidates.firstOrNull { it.matches(settings) }
        val choices = candidates.distinctBy { qualityVariant(data, it) }.map { choice ->
            val options = choice.applyTo(settings)
            val height = qualityHeight(data, choice)
            val size = stashSize(data.bytes(options, selected))
            val detail = if (height != null && choice.maxHeight == null) listOfNotNull("Best", size).joinToString(" · ") else size
            val selectedQuality = current != null && qualityVariant(data, choice) == qualityVariant(data, current)
            StashChoice(height?.let { "${it}p" } ?: "Best available", detail, selectedQuality) { setSettings(options) }
        }
        val value = current?.let { qualityHeight(data, it) }?.let { "${it}p" } ?: "Best"
        return StashSetting("Quality", value, choices.takeIf { it.size > 1 }.orEmpty())
    }

    private fun qualityHeight(data: ShareSnapshot, choice: ShareChoice): Int? =
        choice.height.takeIf { data.kind == ShareKind.VIDEO } ?: choice.maxHeight

    private fun qualityVariant(data: ShareSnapshot, choice: ShareChoice) = Triple(qualityHeight(data, choice), choice.ext, choice.bytes)

    private fun subtitles(data: ShareSnapshot): StashSetting {
        val supported = data.hasSubtitles || data.kind == ShareKind.PLAYLIST || data.kind == ShareKind.LINKS
        return StashSetting("Subtitles", if (settings.subtitles && supported) "On" else "Off", if (!supported) emptyList() else {
            listOf(false, true).map { on ->
                val options = settings.copy(subtitles = on)
                StashChoice(if (on) "On" else "Off", stashSize(data.bytes(options, selected)), settings.subtitles == on) { setSettings(options) }
            }
        })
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

    private fun canExpandToCustomize() = snapshot != null && !flow.busy && flow.receipt == null

    private fun prepareDetail(page: Page): StashDetail {
        val data = checkNotNull(snapshot)
        detail?.let { existing ->
            if (existing.parent === sheetShell) sheetShell.removeView(existing)
            detail = null
            chooser = null
            customize = null
        }
        val full = StashDetail(this, when {
            page == Page.CUSTOMIZE -> "Customize"
            data.kind == ShareKind.PLAYLIST -> data.playlistLabels().chooserTitle
            flow.request.hasAttachments -> "Choose files"
            else -> "Choose links"
        }, back = ::back).apply {
            setPadding(0, 0, 0, bottomInset)
            bottomBar.setPadding(0, 0, 0, max(dp(80), actionSlotHeight() - bottomInset))
            alpha = 0f
        }
        detail = full
        if (page == Page.CUSTOMIZE) {
            customize = StashCustomize(this, menus).also {
                it.preview(title(data), miniMeta(data), drawnThumbnail)
                full.body.addView(it, LinearLayout.LayoutParams(-1, -1))
            }
        } else {
            chooser = StashChooser(this, data.items, bytesAt = { index -> data.bytes(settings, setOf(index)) }) { items ->
                if (!flow.busy) {
                    flow.selected = items
                    flow.error = null
                    syncDraft()
                    render()
                }
            }.also { full.body.addView(it, LinearLayout.LayoutParams(-1, -1)) }
        }
        val actionIndex = sheetShell.indexOfChild(actionSlot).let { if (it >= 0) it else sheetShell.childCount }
        sheetShell.addView(full, actionIndex, FrameLayout.LayoutParams(-1, -1))
        applyVisualState()
        return full
    }

    private fun clearPendingExpandLayout() {
        pendingExpandOnLayout?.let { listener ->
            if (::sheetShell.isInitialized) sheetShell.removeOnLayoutChangeListener(listener)
            pendingExpandOnLayout = null
        }
    }

    private fun ensureCustomizePrepared() {
        if (detail != null || !canExpandToCustomize()) return
        prepareDetail(Page.CUSTOMIZE)
        render()
    }

    private fun showDetail(page: Page, animate: Boolean = true) {
        if (snapshot == null || flow.busy || flow.receipt != null || dismissing) return
        if (detail != null && flow.page == page && expandProgress == 1f && expandAnimator?.isRunning != true) return
        menus.dismiss()
        clearPendingExpandLayout()
        entryAnimator?.cancel()
        dismissOffset = 0f
        scrim.alpha = 1f
        expandAnimator?.cancel()
        val full = if (detail != null && flow.page == page) detail!! else prepareDetail(page)
        flow.page = page
        sheet.importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
        render()
        if (!animate) {
            expandProgress = 1f
            applyVisualState()
            return
        }
        if (reduceMotion) {
            expandProgress = 1f
            applyVisualState(syncAlpha = false)
            sheet.animate().cancel()
            full.animate().cancel()
            sheet.alpha = 0f
            full.alpha = 0f
            full.animate().alpha(1f).setDuration(200).setInterpolator(LinearInterpolator()).start()
        } else if (sheetShell.height > 0) {
            animateExpandTo(1f, 300L)
        } else {
            val listener = object : View.OnLayoutChangeListener {
                override fun onLayoutChange(v: View, l: Int, t: Int, r: Int, b: Int, ol: Int, ot: Int, or: Int, ob: Int) {
                    if (sheetShell.height == 0) return
                    sheetShell.removeOnLayoutChangeListener(this)
                    if (pendingExpandOnLayout === this) pendingExpandOnLayout = null
                    animateExpandTo(1f, 300L)
                }
            }
            pendingExpandOnLayout = listener
            sheetShell.addOnLayoutChangeListener(listener)
        }
    }

    private fun closeDetail(animate: Boolean = true) {
        val full = detail ?: return
        menus.dismiss()
        clearPendingExpandLayout()
        expandAnimator?.cancel()
        flow.page = Page.SHEET
        sheet.importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_AUTO
        if (!animate) {
            expandProgress = 0f
            removeDetailView()
            applyVisualState()
            return
        }
        if (reduceMotion) {
            expandProgress = 0f
            grab.alpha = 1f
            card.alpha = 1f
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
            animateExpandTo(0f, 300L) { removeDetailIfSettled() }
        }
    }

    private fun settleToExpanded() {
        val data = snapshot ?: return springToCompact()
        if (detail == null) {
            prepareDetail(Page.CUSTOMIZE)
            flow.page = Page.CUSTOMIZE
            render()
        } else if (flow.page == Page.SHEET) {
            flow.page = if (chooser != null) Page.CHOOSER else Page.CUSTOMIZE
            render()
        }
        sheet.importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
        when (data.kind) {
            ShareKind.PLAYLIST -> card.updateNumber(cardNumber(data), data.playlistLabels(selected).cardLabel)
            ShareKind.LINKS -> card.updateNumber(cardNumber(data))
            else -> Unit
        }
        val remaining = (1f - expandProgress).coerceIn(0.25f, 1f)
        animateExpandTo(1f, (280L * remaining).roundToLong().coerceIn(140L, 280L))
    }

    private fun springToCompact() {
        expandAnimator?.cancel()
        dismissAnimator?.cancel()
        val hasExpand = expandProgress > 0f
        val hasDismiss = dismissOffset > 0f
        if (!hasExpand && !hasDismiss) {
            scrim.alpha = 1f
            removeDetailIfSettled()
            return
        }
        if (reduceMotion) {
            expandProgress = 0f
            dismissOffset = 0f
            scrim.alpha = 1f
            removeDetailIfSettled()
            applyVisualState()
            return
        }
        val startExpand = expandProgress
        val startDismiss = dismissOffset
        val startScrim = scrim.alpha
        expandAnimator = ValueAnimator.ofFloat(0f, 1f).apply {
            duration = 260
            interpolator = stashEase
            addUpdateListener { anim ->
                val t = anim.animatedValue as Float
                expandProgress = startExpand * (1f - t)
                dismissOffset = startDismiss * (1f - t)
                scrim.alpha = startScrim + (1f - startScrim) * t
                applyVisualState()
            }
            addListener(object : AnimatorListenerAdapter() {
                private var cancelled = false
                override fun onAnimationCancel(animation: Animator) { cancelled = true }
                override fun onAnimationEnd(animation: Animator) {
                    if (!cancelled) {
                        expandProgress = 0f
                        dismissOffset = 0f
                        scrim.alpha = 1f
                        removeDetailIfSettled()
                        applyVisualState()
                    }
                }
            })
            start()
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
            interpolator = stashEase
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
        }
    }

    private fun removeDetailView() {
        detail?.let { if (it.parent === sheetShell) sheetShell.removeView(it) }
        detail = null
        chooser = null
        customize = null
    }

    private fun compactHeight(): Float {
        val h = (sheet.height - stripOffset).coerceAtLeast(0f)
        val full = sheetShell.height.toFloat()
        return if (full > 0f) min(h, full) else h
    }

    private fun visibleSheetHeight(): Float {
        val full = sheetShell.height.toFloat()
        val compact = compactHeight()
        return if (full > 0f) compact + (full - compact) * expandProgress else compact
    }

    private fun currentSheetTop(): Float {
        val full = sheetShell.height.toFloat()
        if (full <= 0f) return 0f
        return (full - visibleSheetHeight()).coerceIn(0f, full)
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
        if (syncAlpha) {
            sheet.alpha = 1f
            grab.alpha = (1f - p / 0.2f).coerceIn(0f, 1f)
            val compactAlpha = (1f - p / 0.35f).coerceIn(0f, 1f)
            card.alpha = compactAlpha
            if (stripFrame.visibility == View.VISIBLE) stripFrame.alpha = compactAlpha
            footerRow.alpha = compactAlpha
            sheet.translationY = -(p / 0.35f).coerceIn(0f, 1f) * dp(16)
        }
        detail?.let { expanded ->
            val detailFraction = ((p - 0.5f) / 0.5f).coerceIn(0f, 1f)
            val rise = if (reduceMotion || !syncAlpha) 0f else (1f - detailFraction) * dp(16)
            if (syncAlpha) expanded.alpha = detailFraction
            expanded.translationY = top
            expanded.header.translationY = rise
            expanded.body.translationY = rise
            expanded.bottomBar.translationY = -top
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
        if (channelBlocked) settings.putExtra(Settings.EXTRA_CHANNEL_ID, StashNotifications.ALERT_CHANNEL)
        startActivity(settings)
    }

    private fun perform(request: Action) {
        if (request == Action.NOTIFY) {
            StashNotifications.ensureChannels(this)
            val notifications = getSystemService(NotificationManager::class.java)
            val blocked = notifications.getNotificationChannel(StashNotifications.ALERT_CHANNEL)?.importance == NotificationManager.IMPORTANCE_NONE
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
            actionBar.setState("Stash", null, false, false, false, "", "", false, animate = false)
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
        val queue = ShareProbe.queueIntent(this, job)
        if (job == null || reduceMotion) {
            startActivity(queue)
            finish()
        } else {
            handoff = true
            card.transitionName = "stash-card-$job"
            // A new activity instance is needed for the enter transition when Main is already below this sheet.
            queue.removeFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP)
            queue.putExtra(MainActivity.EXTRA_CARD_TRANSITION, true)
            val options = ActivityOptions.makeSceneTransitionAnimation(this, card, card.transitionName)
            startActivity(queue, options.toBundle())
        }
    }

    private fun back() {
        when {
            menus.isShowing -> menus.dismiss()
            flow.busy -> Unit
            detail != null -> closeDetail()
            else -> dismissSheet()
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
        if (::sheetShell.isInitialized) sheetShell.settleInterruptedDrag()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (!hasFocus && ::sheetShell.isInitialized) sheetShell.settleInterruptedDrag()
    }

    override fun onStop() {
        super.onStop()
        if (handoff && !isFinishing) finish()
    }

    @Deprecated("Preserve an in-flight share across configuration changes")
    override fun onRetainNonConfigurationInstance(): Any = flow

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("screen", flow.page.name)
        flow.settings?.let { s ->
            outState.putString("mode", s.mode)
            outState.putInt("quality", s.maxHeight ?: 0)
            outState.putBoolean("compat", s.compat)
            outState.putBoolean("subtitles", s.subtitles)
            outState.putString("fileName", s.fileName)
            outState.putBoolean("remember", s.remember)
            outState.putBoolean("embedThumbnail", s.embedThumbnail)
        }
        flow.selected?.let { outState.putIntArray("selected", it.toIntArray()) }
        outState.putString("waitingForFolder", flow.waitingForFolder?.name)
        outState.putString("waitingForNotifications", flow.waitingForNotifications?.name)
        outState.putBoolean("askedForNotifications", flow.askedForNotifications)
        outState.putString("loadingFormat", flow.loadingFormat.name)
    }

    private fun restore(state: Flow, saved: Bundle?) {
        if (saved == null) return
        saved.getString("screen")?.let { state.page = Page.valueOf(it) }
        saved.getString("mode")?.let { mode ->
            state.settings = ShareSettings(mode, saved.getInt("quality").takeIf { it > 0 }, saved.getBoolean("compat"),
                saved.getBoolean("subtitles"), saved.getString("fileName"), saved.getBoolean("remember"), saved.getBoolean("embedThumbnail"))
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
        ShareProbe.markFlowInactive(flow.request.id)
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
        private var dragStartExpand = 0f
        private var dragStartDismiss = 0f
        private var touchInGrab = false
        private var tracker: VelocityTracker? = null

        override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
            val available = MeasureSpec.getSize(widthMeasureSpec)
            val capped = min(available, dp(460))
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
                    activePointerId = ev.getPointerId(0)
                    downX = ev.rawX
                    downY = ev.rawY
                    touchInGrab = detail == null && isInDragHandle(ev)
                    recycleTracker()
                    tracker = VelocityTracker.obtain().apply { addMovement(ev) }
                    return false
                }
                MotionEvent.ACTION_MOVE -> return maybeStartDrag(ev)
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    activePointerId = MotionEvent.INVALID_POINTER_ID
                    recycleTracker()
                    return false
                }
            }
            return false
        }

        private fun maybeStartDrag(ev: MotionEvent): Boolean {
            if (activePointerId == MotionEvent.INVALID_POINTER_ID) return false
            tracker?.addMovement(ev)
            val dx = ev.rawX - downX
            val dy = ev.rawY - downY
            if (abs(dy) > touchSlop && abs(dy) > abs(dx)) {
                if (detail == null || expandProgress < 0.5f) {
                    val canDragDown = dy > 0f && (touchInGrab || !sheet.canScrollVertically(-1))
                    val canDragUp = dy < 0f && canExpandToCustomize() && (touchInGrab || !sheet.canScrollVertically(1))
                    if (canDragDown || canDragUp) {
                        beginDrag(DragMode.FROM_COMPACT, ev)
                        if (canDragUp) ensureCustomizePrepared()
                        return true
                    }
                } else if (dy > 0f && (isInDetailHeader(ev) || !canDetailScrollUp())) {
                    beginDrag(DragMode.FROM_DETAIL, ev)
                    return true
                }
            }
            return false
        }

        override fun onTouchEvent(ev: MotionEvent): Boolean {
            if (dismissing) return true
            if (dragMode == DragMode.IDLE) {
                when (ev.actionMasked) {
                    MotionEvent.ACTION_DOWN -> {
                        activePointerId = ev.getPointerId(0)
                        downX = ev.rawX
                        downY = ev.rawY
                        touchInGrab = detail == null && isInDragHandle(ev)
                        recycleTracker()
                        tracker = VelocityTracker.obtain().apply { addMovement(ev) }
                        return true
                    }
                    MotionEvent.ACTION_MOVE -> {
                        if (maybeStartDrag(ev)) return true
                    }
                    MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                        activePointerId = MotionEvent.INVALID_POINTER_ID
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
                            activePointerId = ev.getPointerId(nextIndex)
                            dragStartExpand = expandProgress
                            dragStartDismiss = dismissOffset
                            dragAnchorRawY = ev.rawY
                        }
                    }
                    return true
                }
                MotionEvent.ACTION_MOVE -> {
                    val dy = ev.rawY - dragAnchorRawY
                    val compact = compactHeight().coerceAtLeast(1f)
                    val full = height.toFloat().coerceAtLeast(compact)
                    val expandRange = (full - compact).coerceAtLeast(1f)
                    if (dragMode == DragMode.FROM_COMPACT) {
                        val startDelta = dragStartExpand * expandRange - dragStartDismiss
                        val targetDelta = startDelta - dy
                        if (targetDelta >= 0f) {
                            dismissOffset = 0f
                            scrim.alpha = 1f
                            if (canExpandToCustomize()) {
                                ensureCustomizePrepared()
                                expandProgress = (targetDelta / expandRange).coerceIn(0f, 1f)
                            } else {
                                expandProgress = 0f
                                dismissOffset = 0f
                            }
                        } else {
                            expandProgress = 0f
                            dismissOffset = -targetDelta
                            scrim.alpha = (1f - dismissOffset / compact).coerceIn(0f, 1f)
                        }
                    } else {
                        expandProgress = (dragStartExpand - dy / expandRange).coerceIn(0f, 1f)
                        dismissOffset = 0f
                        scrim.alpha = 1f
                    }
                    applyVisualState()
                    return true
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    tracker?.computeCurrentVelocity(1000)
                    val vy = tracker?.yVelocity ?: 0f
                    recycleTracker()
                    val mode = dragMode
                    dragMode = DragMode.IDLE
                    activePointerId = MotionEvent.INVALID_POINTER_ID
                    if (ev.actionMasked == MotionEvent.ACTION_CANCEL) {
                        if (mode == DragMode.FROM_DETAIL) settleToExpanded() else springToCompact()
                        return true
                    }
                    if (mode == DragMode.FROM_COMPACT) {
                        val compact = compactHeight().coerceAtLeast(1f)
                        when {
                            dismissOffset > compact * 0.30f || (dismissOffset > 0f && vy > flingVelocity) -> dismissSheet()
                            (expandProgress > 0.30f && vy <= flingVelocity) || (expandProgress > 0f && vy < -flingVelocity) -> settleToExpanded()
                            else -> springToCompact()
                        }
                    } else {
                        if (expandProgress < 0.70f || vy > flingVelocity) collapseDetailAfterDrag()
                        else settleToExpanded()
                    }
                    return true
                }
            }
            return true
        }

        fun settleInterruptedDrag() {
            if (dragMode == DragMode.IDLE) return
            val mode = dragMode
            dragMode = DragMode.IDLE
            activePointerId = MotionEvent.INVALID_POINTER_ID
            recycleTracker()
            if (dismissing) return
            if (mode == DragMode.FROM_DETAIL) settleToExpanded() else springToCompact()
        }

        private fun beginDrag(mode: DragMode, ev: MotionEvent) {
            clearPendingExpandLayout()
            entryAnimator?.cancel()
            expandAnimator?.cancel()
            dismissAnimator?.cancel()
            dragMode = mode
            dragStartExpand = expandProgress
            dragStartDismiss = dismissOffset
            dragAnchorRawY = ev.rawY
        }

        private fun isInDragHandle(ev: MotionEvent): Boolean {
            val top = currentSheetTop()
            return ev.y >= top && ev.y <= top + dp(40)
        }

        private fun isInDetailHeader(ev: MotionEvent): Boolean {
            val expanded = detail ?: return false
            return ev.y <= expanded.translationY + expanded.header.bottom
        }

        private fun canDetailScrollUp(): Boolean = when (flow.page) {
            Page.CUSTOMIZE -> customize?.canScrollVertically(-1) == true
            Page.CHOOSER -> chooser?.list?.canScrollVertically(-1) == true
            else -> false
        }

        private fun recycleTracker() {
            tracker?.recycle()
            tracker = null
        }
    }

    private fun collapseDetailAfterDrag() {
        flow.page = Page.SHEET
        sheet.importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_AUTO
        val remaining = expandProgress.coerceIn(0.25f, 1f)
        animateExpandTo(0f, (280L * remaining).roundToLong().coerceIn(140L, 280L)) { removeDetailIfSettled() }
    }

    private companion object {
        const val PICK_FOLDER = 1
        const val NOTIFICATIONS = 2
    }
}
