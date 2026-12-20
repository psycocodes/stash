package dev.download.app

import android.animation.ValueAnimator
import android.app.Activity
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapShader
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.RadialGradient
import android.graphics.Shader
import android.os.Build
import android.os.Bundle
import android.text.SpannableStringBuilder
import android.text.Spanned
import android.text.TextUtils
import android.text.style.ForegroundColorSpan
import android.view.Gravity
import android.view.View
import android.view.WindowInsets
import android.view.animation.PathInterpolator
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import android.window.OnBackInvokedCallback
import android.window.OnBackInvokedDispatcher
import kotlin.math.min

/**
 * The share popup before setup (DESIGN.md, 2026-12-19 and the locked 2026-12-20 decisions): a slim
 * sheet that grows from the bottom.
 *
 * - Checking: the whole sheet is a pulsing skeleton, a ball placeholder where the picture goes and
 *   bars for the text. No shimmer sweep, no frosted halftone.
 * - Valid: the picture is a ball (the marble look); a second ball beside it when there are more
 *   items and a "+N" ball when there are more still; the text reads "title  +N more". Then
 *   "Welcome to stash" and "Set it up →", which opens onboarding carrying the shared links. Setup
 *   comes back to the share sheet with the same links.
 * - Invalid: a ball where the icon was, "Can't stash this link", the reason, the link and Close.
 */
class WelcomeShareActivity : Activity() {
    private class State(val request: ShareRequest) {
        var result: Result<ShareSnapshot>? = null
        val images = arrayOfNulls<Bitmap>(2)
        var update: (() -> Unit)? = null
    }

    private lateinit var state: State
    private lateinit var scrim: View
    private lateinit var sheet: LinearLayout
    private lateinit var content: FrameLayout
    private var pulse: ValueAnimator? = null
    private var shown: String? = null
    private var leaving = false
    private var backCallback: OnBackInvokedCallback? = null
    private val reduceMotion get() = !ValueAnimator.areAnimatorsEnabled()
    private val enter = PathInterpolator(.2f, .8f, .2f, 1f)
    private val leave = PathInterpolator(.4f, 0f, 1f, 1f)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.setWindowAnimations(0)
        window.isNavigationBarContrastEnforced = false
        window.isStatusBarContrastEnforced = false
        if (Build.VERSION.SDK_INT >= 30) window.setDecorFitsSystemWindows(false)
        @Suppress("DEPRECATION")
        state = (lastNonConfigurationInstance as? State) ?: State(ShareProbe.request(intent)).also(::probe)

        val root = FrameLayout(this)
        scrim = View(this).apply {
            setBackgroundColor(0x9E000000.toInt())
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            setOnClickListener { close() }
        }
        root.addView(scrim, FrameLayout.LayoutParams(-1, -1))
        content = FrameLayout(this)
        sheet = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            isClickable = true
            background = topRounded(getColor(R.color.bg))
            addView(FrameLayout(context).apply {
                addView(View(context).apply { background = Ui.rounded(context, 0xFF3A3A3A.toInt(), 2) },
                    FrameLayout.LayoutParams(dp(36), dp(4), Gravity.CENTER))
            }, LinearLayout.LayoutParams(-1, dp(28)))
            addView(content, LinearLayout.LayoutParams(-1, -2))
        }
        val maxWidth = dp(480)
        root.addView(sheet, FrameLayout.LayoutParams(-1, -2, Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL))
        root.setOnApplyWindowInsetsListener { _, insets ->
            val bottom = if (Build.VERSION.SDK_INT >= 30) insets.getInsets(WindowInsets.Type.systemBars()).bottom else {
                @Suppress("DEPRECATION") insets.systemWindowInsetBottom
            }
            sheet.setPadding(dp(20), 0, dp(20), dp(20) + bottom)
            insets
        }
        root.addOnLayoutChangeListener { _, l, _, r, _, _, _, _, _ ->
            val w = min(r - l, maxWidth)
            val lp = sheet.layoutParams
            if (lp.width != w) {
                lp.width = w
                sheet.layoutParams = lp
            }
        }
        setContentView(root)
        root.requestApplyInsets()

        state.update = ::render
        render()
        if (savedInstanceState == null && lastNonConfigurationInstance == null) growIn()

        if (Build.VERSION.SDK_INT >= 33) {
            backCallback = OnBackInvokedCallback { close() }.also {
                onBackInvokedDispatcher.registerOnBackInvokedCallback(OnBackInvokedDispatcher.PRIORITY_DEFAULT, it)
            }
        }
    }

    private fun probe(s: State) {
        if (s.request.text.isBlank() && !s.request.hasAttachments) {
            s.result = Result.failure(CoreError("There is no link in what was shared"))
            return
        }
        ShareProbe.start(applicationContext, s.request) { result ->
            s.result = result
            result.getOrNull()?.items?.take(2)?.forEachIndexed { i, item ->
                item.thumbnail?.takeIf { it.startsWith("https://") }?.let { url ->
                    StashThumbnails.load(url) { image ->
                        s.images[i] = image
                        s.update?.invoke()
                    }
                }
            }
            s.update?.invoke()
        }
    }

    // States ------------------------------------------------------------------------------------

    private fun render() {
        if (isDestroyed || leaving) return
        val result = state.result
        val key = when {
            result == null -> "checking"
            result.isSuccess -> "valid:" + state.images.count { it != null }
            else -> "invalid"
        }
        if (key == shown) return
        val first = shown == null
        val wasChecking = shown == "checking"
        shown = key
        val view = when {
            result == null -> checking()
            result.isSuccess -> valid(result.getOrThrow())
            else -> invalid(result.exceptionOrNull())
        }
        content.removeAllViews()
        content.addView(view, FrameLayout.LayoutParams(-1, -2))
        if (result == null) startPulse() else stopPulse()
        if (!first && wasChecking && !reduceMotion) {
            view.alpha = 0f
            view.animate().alpha(1f).setDuration(220).setInterpolator(enter).start()
        }
    }

    private fun checking(): View = column().apply {
        contentDescription = "Checking the link"
        addView(row().apply {
            addView(MarbleBall(context).apply { placeholder = true }, LinearLayout.LayoutParams(dp(BALL), dp(BALL)))
            addView(column().apply {
                addView(bar(), gap(0, dp(176), dp(14)))
                addView(bar(), gap(10, dp(96), dp(10)))
            }, LinearLayout.LayoutParams(0, -2, 1f).apply { marginStart = dp(14) })
        })
        addView(bar(), gap(26, dp(148), dp(20)))
        addView(bar(), gap(10, dp(232), dp(12)))
        addView(bar(radius = 26), gap(22, -1, dp(52)))
    }

    private fun valid(s: ShareSnapshot): View {
        val items = s.items.ifEmpty { listOf(ShareItem(s.title, s.thumbnail, null, null, true, null)) }
        val count = items.size
        val title = if (s.kind == ShareKind.LINKS) items.first().title else s.title
        val site = s.site.ifEmpty { s.host }
        return column().apply {
            addView(row().apply {
                addView(balls(count, items.first().title), LinearLayout.LayoutParams(-2, dp(BALL)))
                addView(column().apply {
                    addView(stashText(context, titleLine(title, count - 1), 15, weight = 500).apply {
                        maxLines = 1
                        ellipsize = TextUtils.TruncateAt.END
                    })
                    addView(stashText(context, site, 12, R.color.muted, mono = true).apply {
                        maxLines = 1
                        ellipsize = TextUtils.TruncateAt.END
                    }, gap(6))
                }, LinearLayout.LayoutParams(0, -2, 1f).apply { marginStart = dp(14) })
            })
            addView(stashText(context, "Welcome to stash", 22, weight = 600).apply {
                isAccessibilityHeading = true
            }, gap(26))
            addView(stashText(context, "Set it up once, then everything you share lands in your Vault.", 14, R.color.text_2).apply {
                setLineSpacing(0f, 1.25f)
            }, gap(8))
            addView(button("Set it up →", primary = true) { setUp() }, gap(22, -1))
        }
    }

    private fun invalid(error: Throwable?): View {
        val link = extractShareUrls(state.request.text).firstOrNull() ?: state.request.text.trim().lineSequence().firstOrNull().orEmpty()
        val reason = error?.message?.takeIf { it.isNotBlank() } ?: "stash couldn't read this link"
        return column().apply {
            addView(MarbleBall(context).apply { seed = link.ifEmpty { reason }; muted = true }, LinearLayout.LayoutParams(dp(BALL), dp(BALL)))
            addView(stashText(context, "Can't stash this link", 22, weight = 600).apply { isAccessibilityHeading = true }, gap(20))
            addView(stashText(context, reason, 14, R.color.text_2).apply { setLineSpacing(0f, 1.25f) }, gap(8))
            if (link.isNotEmpty()) addView(stashText(context, link, 12, R.color.muted, mono = true).apply {
                maxLines = 2
                ellipsize = TextUtils.TruncateAt.END
            }, gap(12))
            addView(button("Close", primary = false) { close() }, gap(22, -1))
        }
    }

    private fun titleLine(title: String, more: Int): CharSequence {
        if (more <= 0) return title
        val tail = "  +$more more"
        // Keep "+N more" visible: shorten the title, never the count.
        val shortTitle = if (title.length > 40) title.take(39).trimEnd() + "…" else title
        return SpannableStringBuilder(shortTitle).append(tail).apply {
            setSpan(ForegroundColorSpan(getColor(R.color.muted)), shortTitle.length, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
        }
    }

    /** One ball per item, a second beside it, then a "+N" ball for the rest. */
    private fun balls(count: Int, seed: String): View = FrameLayout(this).apply {
        val size = dp(BALL)
        val step = dp(BALL - 14)
        val shown = min(count, 2)
        val plus = count - shown
        val total = shown + if (plus > 0) 1 else 0
        for (i in total - 1 downTo 0) {
            val ball = MarbleBall(context).apply {
                when {
                    i < shown -> {
                        this.seed = "$seed#$i"
                        image = state.images[i]
                    }
                    else -> label = "+$plus"
                }
                ring = getColor(R.color.bg)
            }
            addView(ball, FrameLayout.LayoutParams(size, size).apply { marginStart = step * i })
        }
        minimumWidth = size + step * (total - 1)
        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
    }

    // Actions -----------------------------------------------------------------------------------

    private fun setUp() {
        if (leaving) return
        leaving = true
        stopPulse()
        startActivity(HostActivity.setupIntent(this, state.request.text))
        finish()
    }

    private fun close() {
        if (leaving) return
        leaving = true
        stopPulse()
        if (reduceMotion) {
            finish()
            return
        }
        scrim.animate().alpha(0f).setDuration(200).setInterpolator(leave).start()
        sheet.animate().translationY(sheet.height.toFloat()).setDuration(220).setInterpolator(leave)
            .withEndAction { finish() }.start()
    }

    private fun growIn() {
        if (reduceMotion) return
        scrim.alpha = 0f
        sheet.visibility = View.INVISIBLE
        sheet.post {
            sheet.translationY = sheet.height.toFloat()
            sheet.visibility = View.VISIBLE
            scrim.animate().alpha(1f).setDuration(300).setInterpolator(enter).start()
            sheet.animate().translationY(0f).setDuration(340).setInterpolator(enter).start()
        }
    }

    /** The checking skeleton blinks slowly: opacity only, and not at all under reduced motion. */
    private fun startPulse() {
        if (pulse != null) return
        if (reduceMotion) {
            content.alpha = .7f
            return
        }
        pulse = ValueAnimator.ofFloat(1f, .45f).apply {
            duration = 650
            repeatMode = ValueAnimator.REVERSE
            repeatCount = ValueAnimator.INFINITE
            interpolator = PathInterpolator(.4f, 0f, .6f, 1f)
            addUpdateListener { content.alpha = it.animatedValue as Float }
            start()
        }
    }

    private fun stopPulse() {
        pulse?.cancel()
        pulse = null
        content.alpha = 1f
    }

    override fun finish() {
        super.finish()
        if (Build.VERSION.SDK_INT >= 34) overrideActivityTransition(OVERRIDE_TRANSITION_CLOSE, 0, 0) else {
            @Suppress("DEPRECATION")
            overridePendingTransition(0, 0)
        }
    }

    @Deprecated("Platform Back API on Android 12 and below")
    override fun onBackPressed() = close()

    @Deprecated("Keep the probe across configuration changes")
    override fun onRetainNonConfigurationInstance(): Any = state

    override fun onDestroy() {
        stopPulse()
        state.update = null
        if (Build.VERSION.SDK_INT >= 33) backCallback?.let { onBackInvokedDispatcher.unregisterOnBackInvokedCallback(it) }
        super.onDestroy()
    }

    // Views ---------------------------------------------------------------------------------------

    private fun dp(v: Int) = Ui.dp(this, v)

    private fun column() = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }

    private fun row() = LinearLayout(this).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
    }

    private fun gap(top: Int, width: Int = -2, height: Int = -2) =
        LinearLayout.LayoutParams(width, height).apply { topMargin = dp(top) }

    /** A skeleton bar; its size comes from the layout params it is added with. */
    private fun bar(radius: Int = 6) = View(this).apply {
        background = Ui.rounded(context, SKELETON, radius)
    }

    private fun button(label: String, primary: Boolean, click: () -> Unit): View = stashText(this, label, 16, weight = 600).apply {
        gravity = Gravity.CENTER
        minHeight = dp(52)
        if (primary) {
            setTextColor(getColor(R.color.on_accent))
            background = Ui.ripple(context, Ui.rounded(context, getColor(R.color.accent), 26), 26)
        } else {
            setTextColor(getColor(R.color.text))
            background = Ui.ripple(context, Ui.rounded(context, 0x00000000, 26, 0xFF2C2C2C.toInt()), 26)
        }
        isClickable = true
        isFocusable = true
        setOnClickListener { click() }
    }

    private fun topRounded(color: Int) = android.graphics.drawable.GradientDrawable().apply {
        setColor(color)
        val r = dp(28).toFloat()
        cornerRadii = floatArrayOf(r, r, r, r, 0f, 0f, 0f, 0f)
    }

    companion object {
        private const val BALL = 52
        private const val SKELETON = 0xFF1C1C1C.toInt()
    }
}

/**
 * A ball with the marble look: the item's picture clipped to a circle under a soft highlight and an
 * edge shade, or, without a picture, a quiet two-tone marble picked from a seed. A placeholder is a
 * flat skeleton circle; a label ball shows "+N".
 */
internal class MarbleBall(ctx: Context) : View(ctx) {
    var image: Bitmap? = null
        set(value) { field = value; invalidate() }
    var seed: String = ""
        set(value) { field = value; invalidate() }
    var label: String? = null
        set(value) { field = value; invalidate() }
    var placeholder = false
        set(value) { field = value; invalidate() }
    var muted = false
        set(value) { field = value; invalidate() }
    /** A ring in the sheet colour, so overlapping balls read as separate. */
    var ring: Int? = null
        set(value) { field = value; invalidate() }

    private val fill = Paint(Paint.ANTI_ALIAS_FLAG)
    private val shade = Paint(Paint.ANTI_ALIAS_FLAG)
    private val ringPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE }
    private val text = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = ctx.getColor(R.color.text)
        typeface = Ui.font(ctx, 500, mono = true)
        textAlign = Paint.Align.CENTER
    }

    override fun onDraw(canvas: Canvas) {
        val w = width.toFloat()
        val h = height.toFloat()
        val r = min(w, h) / 2f
        val cx = w / 2f
        val cy = h / 2f
        if (placeholder) {
            fill.shader = null
            fill.color = 0xFF1C1C1C.toInt()
            canvas.drawCircle(cx, cy, r, fill)
            return
        }
        val stroke = r * .08f
        val inner = if (ring != null) r - stroke else r
        val img = image
        when {
            label != null -> {
                fill.shader = null
                fill.color = 0xFF1B1B1B.toInt()
                canvas.drawCircle(cx, cy, inner, fill)
            }
            img != null -> {
                val shader = BitmapShader(img, Shader.TileMode.CLAMP, Shader.TileMode.CLAMP)
                val scale = (2 * inner) / min(img.width, img.height).toFloat()
                shader.setLocalMatrix(Matrix().apply {
                    setScale(scale, scale)
                    postTranslate(cx - img.width * scale / 2f, cy - img.height * scale / 2f)
                })
                fill.shader = shader
                canvas.drawCircle(cx, cy, inner, fill)
            }
            else -> {
                val (a, b) = palette()
                fill.shader = LinearGradient(cx - inner, cy - inner, cx + inner, cy + inner, a, b, Shader.TileMode.CLAMP)
                canvas.drawCircle(cx, cy, inner, fill)
                // A soft vein of the lighter tone across the ball.
                shade.shader = RadialGradient(cx + inner * .35f, cy + inner * .25f, inner * .9f,
                    intArrayOf(withAlpha(b, 150), withAlpha(b, 0)), null, Shader.TileMode.CLAMP)
                canvas.drawCircle(cx, cy, inner, shade)
            }
        }
        if (label == null) {
            // Marble finish: a highlight up and to the left, darker towards the lower edge.
            shade.shader = RadialGradient(cx - inner * .38f, cy - inner * .42f, inner * .75f,
                intArrayOf(0x66FFFFFF, 0x00FFFFFF), null, Shader.TileMode.CLAMP)
            canvas.drawCircle(cx, cy, inner, shade)
            shade.shader = RadialGradient(cx, cy, inner, intArrayOf(0x00000000, 0x00000000, 0x73000000),
                floatArrayOf(0f, .62f, 1f), Shader.TileMode.CLAMP)
            canvas.drawCircle(cx, cy, inner, shade)
        } else {
            text.textSize = inner * .62f
            canvas.drawText(label!!, cx, cy - (text.descent() + text.ascent()) / 2f, text)
        }
        ring?.let {
            ringPaint.color = it
            ringPaint.strokeWidth = stroke * 2
            canvas.drawCircle(cx, cy, r - stroke, ringPaint.apply { alpha = 255 })
            ringPaint.color = 0x14FFFFFF
            ringPaint.strokeWidth = 1f
            canvas.drawCircle(cx, cy, inner, ringPaint)
        }
    }

    private fun withAlpha(c: Int, a: Int) = Color.argb(a, Color.red(c), Color.green(c), Color.blue(c))

    /** Two tones from the type colours in DESIGN.md, chosen by the seed; greys when muted. */
    private fun palette(): Pair<Int, Int> {
        if (muted) return 0xFF3A3A3A.toInt() to 0xFF8A8A86.toInt()
        val tones = intArrayOf(0xFFFF6B5E.toInt(), 0xFF5FD39A.toInt(), 0xFF7FA8FF.toInt(), 0xFFFFC466.toInt(), 0xFFB08CFF.toInt(), 0xFFD8D2C4.toInt())
        val h = seed.hashCode().let { if (it == Int.MIN_VALUE) 0 else kotlin.math.abs(it) }
        val a = tones[h % tones.size]
        val b = tones[(h / tones.size + 1 + h % tones.size) % tones.size].let { if (it == a) tones[(h + 1) % tones.size] else it }
        // Darken the base so the ball sits quietly on the dark sheet.
        val dark = Color.rgb(Color.red(a) * 45 / 100, Color.green(a) * 45 / 100, Color.blue(a) * 45 / 100)
        return dark to b
    }
}
