package dev.download.app

import android.Manifest
import android.animation.ValueAnimator
import android.app.Activity
import android.app.ActivityOptions
import android.app.AlertDialog
import android.app.NotificationManager
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.drawable.GradientDrawable
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.provider.Settings
import android.text.InputType
import android.text.TextUtils
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.WindowInsets
import android.view.WindowManager
import android.view.accessibility.AccessibilityManager
import android.view.animation.AlphaAnimation
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.window.OnBackInvokedDispatcher
import kotlin.math.min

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
        var deferred = false
        var thumbnail: Bitmap? = null
        var thumbnailPending = false
        var waitingForFolder: Action? = null
        var waitingForNotifications: Action? = null
        var askedForNotifications = false
        var update: (() -> Unit)? = null

        fun accept(result: Result<ShareSnapshot>) {
            if (preview != null) return
            preview = result
            result.getOrNull()?.let { snapshot ->
                if (settings == null) settings = snapshot.settings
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

    private lateinit var flow: Flow
    private val ui = Handler(Looper.getMainLooper())
    private val reduceMotion get() = !ValueAnimator.areAnimatorsEnabled()
    private lateinit var root: FrameLayout
    private lateinit var host: FrameLayout
    private lateinit var sheet: ScrollView
    private lateinit var pane: LinearLayout
    private lateinit var card: StashCard
    private lateinit var strip: StashStrip
    private lateinit var stripFrame: FrameLayout
    private lateinit var footer: TextView
    private lateinit var customizeButton: TextView
    private lateinit var action: TextView
    private lateinit var lateActions: LinearLayout
    private lateinit var menus: StashMenus
    private lateinit var scrim: View
    private var detail: StashDetail? = null
    private var chooser: StashChooser? = null
    private var customize: StashCustomize? = null
    private var expansion: ValueAnimator? = null
    private var previewDrawn = false
    private var lateDrawn = false
    private var shownCompletion = false
    private var drawnThumbnail: Bitmap? = null
    private var waitForThumbnailUntil = 0L
    private var bottomInset = 0
    private var handoff = false
    private var animateReady = false
    private var firstLayoutCompleted = false
    private var pendingReadyEntry = false

    private val snapshot: ShareSnapshot? get() = flow.preview?.getOrNull()
    private val settings: ShareSettings get() = flow.settings ?: ShareSettings()
    private val selected: Set<Int> get() = flow.selected.orEmpty()

    @Suppress("DEPRECATION")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.clearFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
        window.setWindowAnimations(0)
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
        buildSheet()
        flow.update = ::render
        if (Build.VERSION.SDK_INT >= 33) {
            onBackInvokedDispatcher.registerOnBackInvokedCallback(OnBackInvokedDispatcher.PRIORITY_DEFAULT, ::back)
        }
        if (retained == null) {
            if (intent.action == ShareProbe.READY) {
                pendingReadyEntry = true
                sheet.visibility = View.INVISIBLE
                scrim.alpha = 0f
                firstLayoutCompleted = true
            } else enter()
            startProbe(flow)
        } else {
            firstLayoutCompleted = true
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
        host = FrameLayout(this)
        root.addView(host, FrameLayout.LayoutParams(-1, -1))
        menus = StashMenus(root)
        pane = object : LinearLayout(this) {
            override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
                val capped = min(MeasureSpec.getSize(widthMeasureSpec), dp(328))
                super.onMeasure(MeasureSpec.makeMeasureSpec(capped, MeasureSpec.EXACTLY), heightMeasureSpec)
            }
        }.apply { orientation = LinearLayout.VERTICAL }
        val grab = FrameLayout(this).apply {
            addView(View(context).apply { background = Ui.rounded(context, 0xFF6A6A6A.toInt(), 2) },
                FrameLayout.LayoutParams(dp(36), dp(4), Gravity.CENTER))
        }
        pane.addView(grab, LinearLayout.LayoutParams(-1, dp(34)))
        card = StashCard(this)
        pane.addView(card, LinearLayout.LayoutParams(-1, -2))
        strip = StashStrip(this, menus)
        stripFrame = FrameLayout(this).apply {
            clipChildren = true
            visibility = View.GONE
            addView(strip, FrameLayout.LayoutParams(-1, dp(60), Gravity.BOTTOM))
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
        pane.addView(LinearLayout(this).apply {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = dp(48)
            setPadding(dp(4), 0, dp(4), 0)
            addView(footer, LinearLayout.LayoutParams(0, -2, 1f))
            addView(customizeButton, LinearLayout.LayoutParams(-2, dp(48)))
        }, LinearLayout.LayoutParams(-1, -2))
        action = stashAction(this, "Stash") { requestAction(Action.STASH) }.apply { stashLabel("Stash", null, false) }
        pane.addView(action, LinearLayout.LayoutParams(-1, -2))
        lateActions = LinearLayout(this).apply {
            gravity = Gravity.CENTER_VERTICAL
            addView(stashGhost(context, "Notify me") { requestAction(Action.NOTIFY) }, LinearLayout.LayoutParams(0, -2, 1f))
            addView(stashAction(context, "Stash anyway") { requestAction(Action.ANYWAY) }, LinearLayout.LayoutParams(0, -2, 1f).apply { marginStart = dp(8) })
            visibility = View.GONE
        }
        pane.addView(lateActions, LinearLayout.LayoutParams(-1, -2))
        sheet = ScrollView(this).apply {
            isClickable = true
            isFillViewport = false
            isVerticalScrollBarEnabled = false
            background = sheetBackground()
            setPadding(dp(16), 0, dp(16), dp(16))
            addView(pane, FrameLayout.LayoutParams(-1, -2, Gravity.CENTER_HORIZONTAL))
        }
        host.addView(sheet, FrameLayout.LayoutParams(-1, -2, Gravity.BOTTOM))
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

    private fun sheetBackground(): GradientDrawable = GradientDrawable().apply {
        setColor(getColor(R.color.bg))
        val radius = dp(28).toFloat()
        cornerRadii = floatArrayOf(radius, radius, radius, radius, 0f, 0f, 0f, 0f)
    }

    private fun applyInsets(left: Int, top: Int, right: Int, bottom: Int) {
        bottomInset = bottom
        host.setPadding(left, top, right, 0)
        sheet.setPadding(dp(16), 0, dp(16), dp(16) + bottom)
        detail?.setPadding(0, 0, 0, bottom)
    }

    private fun enter() {
        sheet.visibility = View.INVISIBLE
        scrim.alpha = 0f
        slideSheetIn {
            firstLayoutCompleted = true
            animateReady = true
            render()
        }
    }

    private fun slideSheetIn(onSettled: (() -> Unit)? = null) {
        val run = {
            sheet.visibility = View.VISIBLE
            if (reduceMotion) {
                fadeIn(sheet)
                scrim.alpha = 1f
                fadeIn(scrim)
            } else {
                sheet.translationY = sheet.height.toFloat()
                sheet.animate().translationY(0f).setDuration(300).setInterpolator(stashEase).start()
                scrim.animate().alpha(1f).setDuration(300).start()
            }
            if (onSettled != null) ui.postDelayed(onSettled, if (reduceMotion) 200 else 300)
        }
        if (sheet.height > 0) run() else sheet.addOnLayoutChangeListener(object : View.OnLayoutChangeListener {
            override fun onLayoutChange(view: View, l: Int, t: Int, r: Int, b: Int, oldL: Int, oldT: Int, oldR: Int, oldB: Int) {
                if (view.height == 0) return
                sheet.removeOnLayoutChangeListener(this)
                run()
            }
        })
    }

    private fun showPendingReadySheet() {
        if (pendingReadyEntry) {
            pendingReadyEntry = false
            slideSheetIn()
        } else if (detail == null) {
            sheet.visibility = View.VISIBLE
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
        if (isDestroyed || isFinishing) return
        if (!firstLayoutCompleted) return
        if (flow.deferred) {
            finish()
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
            footer.text = flow.error ?: when {
                flow.busy -> "Getting it ready"
                late -> "Taking longer than usual"
                flow.request.hasAttachments -> "Looking at the shared file…"
                else -> "Looking at the link…"
            }
            footer.setTextColor(getColor(if (flow.error != null) R.color.error else R.color.muted))
            action.visibility = if (late) View.GONE else View.VISIBLE
            lateActions.visibility = if (late) View.VISIBLE else View.GONE
            if (late && !lateDrawn) {
                lateDrawn = true
                if (reduceMotion) fadeIn(lateActions) else {
                    lateActions.alpha = 0f
                    lateActions.translationY = dp(6).toFloat()
                    lateActions.animate().alpha(1f).translationY(0f).setDuration(240).setInterpolator(stashEase).start()
                }
            }
            for (i in 0 until lateActions.childCount) lateActions.getChildAt(i).isEnabled = enabled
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
        if (data.kind == ShareKind.PLAYLIST || data.kind == ShareKind.LINKS) card.updateNumber(cardNumber(data))
        footer.text = flow.error ?: if (Store.needsShareFolder(this)) "Choose a folder" else "Saves to ${Store.shareFolderName(this)}"
        footer.setTextColor(getColor(if (flow.error == null) R.color.muted else R.color.error))
        customizeButton.visibility = View.VISIBLE
        customizeButton.isEnabled = enabled
        lateActions.visibility = View.GONE
        if (lateDrawn) {
            lateDrawn = false
            action.visibility = View.VISIBLE
            if (reduceMotion) fadeIn(action) else {
                action.alpha = 0f
                action.animate().alpha(1f).setDuration(200).start()
            }
        } else {
            action.visibility = View.VISIBLE
        }
        updateAction(action, data, enabled)
        detail?.let { expanded ->
            updateAction(expanded.action, data, enabled)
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
            ShareKind.PLAYLIST -> "Videos" to cardNumber(data)
            ShareKind.LINKS -> "Links" to cardNumber(data)
            ShareKind.FILE -> "" to stashSize(data.bytes(settings)).orEmpty()
            ShareKind.LIVE -> "Stream" to "Live"
        }
        drawnThumbnail = flow.thumbnail
        card.reveal(source(data), meta(data), title(data), label, number, drawnThumbnail,
            live = data.kind == ShareKind.LIVE, file = data.kind == ShareKind.FILE, links = data.kind == ShareKind.LINKS, animate = animateReady)
        if (stripSettings(data).isNotEmpty()) {
            stripFrame.visibility = View.VISIBLE
            if (animateReady && !reduceMotion) {
                stripFrame.alpha = 0f
                ValueAnimator.ofInt(0, dp(72)).apply {
                    duration = 280
                    interpolator = stashEase
                    addUpdateListener { setStripHeight(it.animatedValue as Int) }
                    setStripHeight(0)
                    start()
                }
                stripFrame.animate().alpha(1f).setDuration(200).setStartDelay(80).start()
            } else if (animateReady) fadeIn(stripFrame)
        }
    }

    private fun renderProbeError(failure: Throwable) {
        showPendingReadySheet()
        lateActions.visibility = View.GONE
        action.visibility = View.VISIBLE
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
        customizeButton.setOnClickListener { if (retryable) retry() else finish() }
    }

    private fun retry() {
        flow.request = ShareProbe.request(intent)
        flow.preview = null
        flow.started = SystemClock.elapsedRealtime()
        flow.slow = false
        flow.error = null
        lateDrawn = false
        waitForThumbnailUntil = 0L
        previewDrawn = false
        stripFrame.visibility = View.GONE
        action.stashLabel("Stash", null, false)
        customizeButton.text = "Customize ›"
        customizeButton.visibility = View.GONE
        customizeButton.setOnClickListener { showDetail(Page.CUSTOMIZE) }
        pane.removeView(card)
        card = StashCard(this).also { pane.addView(it, 1, LinearLayout.LayoutParams(-1, -2)) }
        render()
        scheduleSlowState()
        startProbe(flow)
    }

    private fun title(data: ShareSnapshot): String {
        if (data.kind != ShareKind.LINKS) return data.title
        val titles = data.items.take(2).joinToString(", ") { it.title }
        return if (data.items.size <= 2) titles else "$titles and ${data.items.size - 2} more"
    }

    private fun setStripHeight(height: Int) {
        stripFrame.layoutParams = stripFrame.layoutParams.apply { this.height = height }
    }

    private fun source(data: ShareSnapshot): String = when (data.kind) {
        ShareKind.LINKS -> "${data.items.size} ${if (flow.request.hasAttachments) "files" else "links"}"
        ShareKind.FILE -> if (flow.request.hasAttachments) "Shared file" else "Direct file"
        ShareKind.LIVE -> data.site
        else -> data.uploader ?: data.site
    }

    private fun meta(data: ShareSnapshot): String = when (data.kind) {
        ShareKind.PLAYLIST -> listOf(data.host, "playlist").filter(String::isNotBlank).joinToString(" · ")
        ShareKind.LINKS -> data.host.takeIf(String::isNotBlank)?.let { "$it and ${data.items.size - 1} more" }.orEmpty()
        ShareKind.VIDEO -> if (data.isReel) "Reel · ${data.host}" else data.host
        else -> data.host
    }

    private fun miniMeta(data: ShareSnapshot) = listOf(source(data), meta(data)).filter(String::isNotBlank).distinct().joinToString(" · ")

    private fun cardNumber(data: ShareSnapshot) = if (selected == data.selected) "${data.items.size}" else "${selected.size}/${data.items.size}"

    private fun updateAction(button: TextView, data: ShareSnapshot, enabled: Boolean) {
        val size = stashSize(data.bytes(settings, selected))
        val n = selected.size
        val label = when {
            flow.busy -> "Stashing…"
            n == 0 -> "Stash"
            data.kind == ShareKind.PLAYLIST -> if (n == 1) "Stash 1 video" else "Stash $n videos"
            data.kind == ShareKind.LINKS || data.kind == ShareKind.FILE && n > 1 -> if (n == 1) "Stash 1 item" else "Stash $n items"
            data.kind == ShareKind.LIVE -> "Stash live"
            else -> "Stash"
        }
        button.stashLabel(label, size.takeUnless { flow.busy }, enabled && n > 0, live = data.kind == ShareKind.LIVE && !flow.busy)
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

    private fun hasConfigurableMedia(data: ShareSnapshot) = data.rows.any { it.available && !it.fixed }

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

    private fun setSettings(value: ShareSettings) {
        if (flow.busy) return
        flow.settings = if (value.embedThumbnail && snapshot?.canEmbedThumbnail(value) != true) value.copy(embedThumbnail = false) else value
        flow.error = null
        render()
    }

    private fun showDetail(page: Page, animate: Boolean = true) {
        val data = snapshot ?: return
        if (flow.busy || flow.receipt != null || detail != null) return
        menus.dismiss()
        flow.page = page
        val full = StashDetail(this, when {
            page == Page.CUSTOMIZE -> "Customize"
            data.kind == ShareKind.PLAYLIST -> "Choose videos"
            flow.request.hasAttachments -> "Choose files"
            else -> "Choose links"
        }, back = ::back) { requestAction(Action.STASH) }.apply {
            setPadding(0, 0, 0, bottomInset)
            background = sheetBackground()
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
                    render()
                }
            }.also { full.body.addView(it, LinearLayout.LayoutParams(-1, -1)) }
        }
        host.addView(full, FrameLayout.LayoutParams(-1, -1, Gravity.BOTTOM))
        sheet.importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
        if (animate && !reduceMotion) {
            animateDetail(full, sheet.height, host.height - host.paddingTop) { sheet.visibility = View.INVISIBLE }
        } else {
            sheet.visibility = View.INVISIBLE
            if (animate) fadeIn(full)
        }
        render()
    }

    private fun animateDetail(full: View, from: Int, to: Int, end: () -> Unit) {
        expansion?.cancel()
        full.layoutParams = full.layoutParams.apply { height = from }
        expansion = ValueAnimator.ofInt(from, to).apply {
            duration = 300
            interpolator = stashEase
            addUpdateListener { anim -> full.layoutParams = full.layoutParams.apply { height = anim.animatedValue as Int } }
            addListener(object : android.animation.AnimatorListenerAdapter() {
                private var cancelled = false
                override fun onAnimationCancel(animation: android.animation.Animator) { cancelled = true }
                override fun onAnimationEnd(animation: android.animation.Animator) {
                    if (!cancelled) {
                        full.layoutParams = full.layoutParams.apply { height = ViewGroup.LayoutParams.MATCH_PARENT }
                        end()
                    }
                }
            })
            start()
        }
    }

    private fun closeDetail(animate: Boolean = true) {
        val full = detail ?: return
        menus.dismiss()
        flow.page = Page.SHEET
        detail = null
        chooser = null
        customize = null
        sheet.visibility = View.VISIBLE
        sheet.importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_AUTO
        if (animate && !reduceMotion) animateDetail(full, full.height, sheet.height) { host.removeView(full) } else {
            expansion?.cancel()
            host.removeView(full)
            if (animate) fadeIn(sheet)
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

    private fun requestAction(request: Action) {
        if (flow.busy || flow.receipt != null || flow.waitingForFolder != null || flow.waitingForNotifications != null) return
        if (request == Action.STASH && (snapshot == null || selected.isEmpty())) return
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
        if (channelBlocked) settings.putExtra(Settings.EXTRA_CHANNEL_ID, DownloadWorker.CHANNEL)
        startActivity(settings)
    }

    private fun perform(request: Action) {
        if (request == Action.NOTIFY) {
            val notifications = getSystemService(NotificationManager::class.java)
            val blocked = notifications.getNotificationChannel(DownloadWorker.CHANNEL)?.importance == NotificationManager.IMPORTANCE_NONE
            if (!notifications.areNotificationsEnabled() || blocked) {
                openNotificationSettings(channelBlocked = notifications.areNotificationsEnabled() && blocked)
                return
            }
        }
        val app = applicationContext
        val state = flow
        if (request != Action.STASH) {
            state.busy = true
            render()
            Thread {
                val result = runCatching { ShareProbe.defer(app, state.request, stash = request == Action.ANYWAY) }
                Handler(Looper.getMainLooper()).post {
                    state.busy = false
                    result.fold(onSuccess = { state.deferred = true },
                        onFailure = { state.error = it.message ?: "Could not start background work" })
                    state.update?.invoke()
                }
            }.start()
            return
        }
        val data = snapshot ?: return
        val selection = selected.toSet()
        val options = settings
        state.busy = true
        render()
        Thread {
            val result = runCatching { ShareProbe.stash(app, data, options, selection) }
            Handler(Looper.getMainLooper()).post {
                state.busy = false
                result.fold(onSuccess = { state.receipt = it }, onFailure = { state.error = it.message ?: "Could not stash" })
                state.update?.invoke()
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
        closeDetail(animate = false)
        val attachments = flow.request.hasAttachments
        action.stashLabel(if (attachments && receipt.failed == 0) "Stashed" else if (attachments) "Stash" else "Stashing…", null, false)
        footer.text = when {
            !attachments -> "Added to queue"
            receipt.failed == 0 -> "Saved to ${Store.shareFolderName(this)}"
            receipt.imported == 0 -> if (receipt.failed == 1) "Could not save the file" else "Could not save the files"
            else -> "Saved ${receipt.imported} of ${receipt.imported + receipt.failed} files"
        }
        footer.setTextColor(getColor(if (receipt.failed == 0) R.color.muted else R.color.error))
        customizeButton.text = "View ›"
        customizeButton.visibility = View.VISIBLE
        customizeButton.isEnabled = true
        customizeButton.setOnClickListener { viewQueue() }
        val accessibility = getSystemService(AccessibilityManager::class.java)
        val timeout = accessibility.getRecommendedTimeoutMillis(4200, AccessibilityManager.FLAG_CONTENT_TEXT or AccessibilityManager.FLAG_CONTENT_CONTROLS)
        ui.postDelayed({ if (!handoff) finish() }, timeout.toLong())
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

    private fun fadeIn(view: View) {
        view.startAnimation(AlphaAnimation(0f, 1f).apply { duration = 200 })
    }

    private fun back() {
        when {
            flow.busy -> Unit
            detail != null -> closeDetail()
            else -> finish()
        }
    }

    @Deprecated("Platform Back API on Android 12 and below")
    override fun onBackPressed() = back()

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
    }

    override fun onDestroy() {
        flow.update = null
        ui.removeCallbacksAndMessages(null)
        menus.dismiss()
        expansion?.cancel()
        super.onDestroy()
    }

    private companion object {
        const val PICK_FOLDER = 1
        const val NOTIFICATIONS = 2
    }
}
