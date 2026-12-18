package dev.download.app

import android.animation.Animator
import android.animation.AnimatorListenerAdapter
import android.animation.ValueAnimator
import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Rect
import android.text.SpannableStringBuilder
import android.text.Spanned
import android.text.TextPaint
import android.text.TextUtils
import android.text.style.ForegroundColorSpan
import android.text.style.MetricAffectingSpan
import android.text.style.ReplacementSpan
import android.view.Gravity
import android.view.KeyEvent
import android.view.View
import android.view.ViewGroup
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import android.view.animation.DecelerateInterpolator
import android.view.animation.LinearInterpolator
import android.view.animation.PathInterpolator
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

internal val stashEase = PathInterpolator(.2f, .8f, .2f, 1f)
private val caretEase = PathInterpolator(.3f, .7f, .2f, 1f)

internal fun Context.dp(value: Int) = Ui.dp(this, value)

internal fun stashText(
    ctx: Context,
    label: CharSequence,
    size: Int,
    color: Int = R.color.text,
    weight: Int = 400,
    mono: Boolean = false,
) = TextView(ctx).apply {
    text = label
    textSize = size.toFloat()
    typeface = Ui.font(ctx, weight, mono)
    setTextColor(ctx.getColor(color))
    includeFontPadding = false
}

internal fun stashLabel(ctx: Context, label: String) = stashText(ctx, label, 11, R.color.muted, 500, true).apply {
    isAllCaps = true
    letterSpacing = .06f
    ellipsize = TextUtils.TruncateAt.END
    maxLines = 1
}

internal open class StashActionButton(ctx: Context, click: () -> Unit) : FrameLayout(ctx) {
    private val current = labelView(ctx)
    private val outgoing = labelView(ctx).apply {
        visibility = INVISIBLE
        alpha = 0f
    }
    private var lastKey: String? = null
    private var lastAlpha: Float? = null
    private var alphaAnimator: ValueAnimator? = null
    private var dotsAnimator: ValueAnimator? = null
    private val dotsView = DotsView(ctx).apply { visibility = GONE }
    private val reducedMotion get() = !ValueAnimator.areAnimatorsEnabled()
    private var keepOpaque = false
    internal val targetAlpha: Float get() = if (isEnabled || keepOpaque) 1f else .35f

    init {
        background = Ui.ripple(ctx, Ui.rounded(ctx, Ui.color(ctx, R.color.accent), 27), 27)
        minimumHeight = ctx.dp(54)
        isClickable = true
        isFocusable = true
        addView(outgoing, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT, Gravity.CENTER))
        addView(current, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT, Gravity.CENTER))
        addView(dotsView, LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT, Gravity.CENTER))
        setOnClickListener {
            pressFeedback()
            click()
        }
    }

    internal fun pressFeedback() {
        if (reducedMotion) return
        animate().cancel()
        animate().scaleX(0.96f).scaleY(0.96f).setDuration(80L).setInterpolator(stashEase)
            .withEndAction {
                animate().scaleX(1f).scaleY(1f).setDuration(140L).setInterpolator(stashEase).start()
            }.start()
    }

    private fun labelView(ctx: Context) = TextView(ctx).apply {
        textSize = 16f
        typeface = Ui.font(ctx, 600)
        setTextColor(Ui.color(ctx, R.color.on_accent))
        includeFontPadding = false
        gravity = Gravity.CENTER
        maxLines = 1
        ellipsize = TextUtils.TruncateAt.END
        setPadding(ctx.dp(20), 0, ctx.dp(20), 0)
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    internal fun setCompactStyle(compact: Boolean) {
        val pad = context.dp(if (compact) 8 else 20)
        val size = if (compact) 14f else 16f
        listOf(current, outgoing).forEach {
            it.setPadding(pad, 0, pad, 0)
            it.textSize = size
        }
    }

    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.className = "android.widget.Button"
    }

    fun setBusyDots(enabled: Boolean = false) {
        keepOpaque = true
        isEnabled = enabled
        contentDescription = "Adding to queue"
        syncTargetAlpha()
        val key = "__dots__"
        if (lastKey == key) return
        lastKey = key
        current.animate().cancel()
        outgoing.animate().cancel()
        outgoing.visibility = INVISIBLE
        current.visibility = INVISIBLE
        dotsView.visibility = VISIBLE
        if (!reducedMotion && dotsAnimator == null) {
            dotsAnimator = ValueAnimator.ofFloat(0f, 1f).apply {
                duration = 900L
                repeatCount = ValueAnimator.INFINITE
                interpolator = LinearInterpolator()
                addUpdateListener {
                    dotsView.phase = it.animatedValue as Float
                }
                start()
            }
        }
    }

    fun setLabel(label: String, size: String?, enabled: Boolean, live: Boolean = false, checked: Boolean = false, opaque: Boolean = false) {
        keepOpaque = opaque || checked
        stopDots()
        current.visibility = VISIBLE
        val ctx = context
        val content = SpannableStringBuilder()
        if (checked) {
            content.append("  ").setSpan(object : ReplacementSpan() {
                private val checkPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
                    color = ctx.getColor(R.color.on_accent)
                    style = Paint.Style.STROKE
                    strokeWidth = ctx.dp(2).toFloat()
                    strokeCap = Paint.Cap.ROUND
                    strokeJoin = Paint.Join.ROUND
                }
                private val checkPath = Path()
                override fun getSize(paint: Paint, text: CharSequence?, start: Int, end: Int, fm: Paint.FontMetricsInt?) = ctx.dp(22)
                override fun draw(canvas: Canvas, text: CharSequence?, start: Int, end: Int, x: Float, top: Int, y: Int, bottom: Int, paint: Paint) {
                    val s = ctx.dp(15).toFloat()
                    val left = x + ctx.dp(1)
                    val cy = (top + bottom) / 2f
                    checkPath.rewind()
                    checkPath.moveTo(left + s * 0.12f, cy + s * 0.03f)
                    checkPath.lineTo(left + s * 0.38f, cy + s * 0.30f)
                    checkPath.lineTo(left + s * 0.88f, cy - s * 0.25f)
                    canvas.drawPath(checkPath, checkPaint)
                }
            }, 0, 2, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
        } else if (live) {
            content.append("  ").setSpan(object : ReplacementSpan() {
                override fun getSize(paint: Paint, text: CharSequence?, start: Int, end: Int, fm: Paint.FontMetricsInt?) = ctx.dp(18)
                override fun draw(canvas: Canvas, text: CharSequence?, start: Int, end: Int, x: Float, top: Int, y: Int, bottom: Int, paint: Paint) {
                    val oldColor = paint.color
                    paint.color = ctx.getColor(R.color.recording)
                    canvas.drawCircle(x + ctx.dp(5), (top + bottom) / 2f, ctx.dp(5).toFloat(), paint)
                    paint.color = oldColor
                }
            }, 0, 2, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
        }
        content.append(label)
        if (size != null) {
            content.append('\u2002')
            val start = content.length
            content.append(size)
            content.setSpan(object : MetricAffectingSpan() {
                override fun updateDrawState(paint: TextPaint) = updateMeasureState(paint)
                override fun updateMeasureState(paint: TextPaint) {
                    paint.typeface = Ui.font(ctx, 500, true)
                    paint.textSize *= 13f / 16f
                }
            }, start, content.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            content.setSpan(ForegroundColorSpan(0x8C0A0A0A.toInt()), start, content.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
        }
        val desc = listOfNotNull(label, size).joinToString(" ")
        contentDescription = desc
        isEnabled = enabled
        syncTargetAlpha()

        val key = "$desc|$live|$checked|${size != null}"
        if (lastKey == key) return
        val hadContent = lastKey != null && lastKey != "__dots__"
        lastKey = key
        current.animate().cancel()
        outgoing.animate().cancel()
        if (isLaidOut && hadContent && visibility == VISIBLE) {
            outgoing.text = current.text
            outgoing.visibility = VISIBLE
            outgoing.alpha = 1f
            outgoing.translationY = 0f
            current.text = content
            current.alpha = 0f
            val shift = if (reducedMotion) 0f else ctx.dp(4).toFloat()
            current.translationY = shift
            val dur = if (reducedMotion) 200L else 180L
            val interp = if (reducedMotion) LinearInterpolator() else stashEase
            outgoing.animate().alpha(0f).translationY(-shift).setDuration(dur).setInterpolator(interp)
                .withEndAction { outgoing.visibility = INVISIBLE }.start()
            current.animate().alpha(1f).translationY(0f).setDuration(dur).setInterpolator(interp).start()
        } else {
            current.text = content
            current.alpha = 1f
            current.translationY = 0f
            outgoing.visibility = INVISIBLE
        }
    }

    private fun syncTargetAlpha() {
        val target = targetAlpha
        if (lastAlpha != target) {
            lastAlpha = target
            cancelAlphaAnimator()
            if (isLaidOut && visibility == VISIBLE) {
                alphaAnimator = ValueAnimator.ofFloat(alpha, target).apply {
                    duration = if (reducedMotion) 200L else 180L
                    interpolator = if (reducedMotion) LinearInterpolator() else stashEase
                    addUpdateListener { alpha = it.animatedValue as Float }
                    start()
                }
            } else {
                alpha = target
            }
        }
    }

    private fun stopDots() {
        dotsAnimator?.cancel()
        dotsAnimator = null
        dotsView.visibility = GONE
    }

    internal fun cancelAlphaAnimator() {
        alphaAnimator?.cancel()
        alphaAnimator = null
    }

    override fun onDetachedFromWindow() {
        cancelAlphaAnimator()
        stopDots()
        super.onDetachedFromWindow()
    }

    private class DotsView(ctx: Context) : View(ctx) {
        private val dotRadius = ctx.dp(3).toFloat()
        private val spacing = ctx.dp(12).toFloat()
        private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = ctx.getColor(R.color.on_accent) }
        var phase = 0f
            set(value) { field = value; invalidate() }

        override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
            setMeasuredDimension(context.dp(40), context.dp(16))
        }

        override fun onDraw(canvas: Canvas) {
            val cx = width / 2f
            val cy = height / 2f
            for (i in 0..2) {
                val offset = (phase - i * 0.16f).let { if (it < 0f) it + 1f else it }
                val pulse = when {
                    offset < 0.4f -> kotlin.math.sin(offset / 0.4f * Math.PI).toFloat()
                    else -> 0f
                }
                paint.alpha = ((0.25f + 0.75f * pulse) * 255).roundToInt()
                canvas.drawCircle(cx + (i - 1) * spacing, cy, dotRadius, paint)
            }
        }
    }
}

internal fun stashAction(ctx: Context, label: String, click: () -> Unit) =
    StashActionButton(ctx, click).apply { setLabel(label, null, true) }

internal fun stashGhost(ctx: Context, label: String, click: () -> Unit) = stashText(ctx, label, 15, weight = 600).apply {
    gravity = Gravity.CENTER
    maxLines = 1
    ellipsize = TextUtils.TruncateAt.END
    setPadding(ctx.dp(8), 0, ctx.dp(8), 0)
    background = Ui.ripple(ctx, Ui.rounded(ctx, 0, 27, 0xFF3A3A3A.toInt()), 27)
    minHeight = ctx.dp(54)
    isFocusable = true
    setOnClickListener { click() }
}

/** Single pill that pinches/splits in the middle into two halves (D1: 360 ms, decelerate) and merges back. */
internal class StashSplitActionBar(
    ctx: Context,
    onSingle: () -> Unit,
    onLeft: () -> Unit,
    onRight: () -> Unit,
) : FrameLayout(ctx) {
    val single = StashActionButton(ctx, onSingle)
    val left = stashGhost(ctx, "Notify me", onLeft).apply {
        visibility = INVISIBLE
        alpha = 0f
    }
    val right = StashActionButton(ctx, onRight).apply {
        setCompactStyle(true)
        visibility = INVISIBLE
        alpha = 0f
    }
    var maxWidthDp = 328
        set(value) {
            if (field != value) {
                field = value
                requestLayout()
            }
        }
    private val singleBg = single.background
    private val leftBg = left.background
    private val rightBg = right.background
    private val gapPx = ctx.dp(8)
    private val splitEase = DecelerateInterpolator()
    private val reducedMotion get() = !ValueAnimator.areAnimatorsEnabled()
    private val accentColor = ctx.getColor(R.color.accent)
    private val bgColor = ctx.getColor(R.color.bg)
    private val shapePaint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val strokePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = 0xFF3A3A3A.toInt()
        style = Paint.Style.STROKE
        strokeWidth = ctx.dp(1).toFloat()
    }
    private val pinchPath = Path()
    private val capsuleRect = android.graphics.RectF()
    private var splitProgress = 0f
    private var targetSplit = false
    private var splitAnimator: ValueAnimator? = null
    private var onMergedCallback: (() -> Unit)? = null

    val isSplit: Boolean get() = targetSplit

    init {
        setWillNotDraw(false)
        clipChildren = false
        clipToPadding = false
        addView(left, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT, Gravity.CENTER_VERTICAL))
        addView(right, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT, Gravity.CENTER_VERTICAL))
        addView(single, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT, Gravity.CENTER_VERTICAL))
    }

    fun activeButton(): View = if (targetSplit && splitProgress >= 0.5f) right else single

    fun setBusyDots(mergeFromSplit: Boolean = true) {
        single.setBusyDots(enabled = false)
        right.setBusyDots(enabled = false)
        left.isEnabled = false
        if (targetSplit && mergeFromSplit) {
            setSplit(false, animate = true)
        } else {
            syncVisibility()
        }
    }

    fun setAdded(label: String) {
        single.setLabel(label, null, enabled = false, checked = true, opaque = true)
        right.setLabel(label, null, enabled = false, checked = true, opaque = true)
        left.isEnabled = false
        if (targetSplit) {
            setSplit(false, animate = true)
        } else {
            syncVisibility()
        }
    }

    fun setState(
        singleLabel: String,
        singleSize: String?,
        singleEnabled: Boolean,
        singleLive: Boolean,
        split: Boolean,
        leftLabel: String,
        rightLabel: String,
        splitEnabled: Boolean,
        animate: Boolean = true,
        onMerged: (() -> Unit)? = null,
    ) {
        single.setLabel(singleLabel, singleSize, singleEnabled, live = singleLive)
        left.text = leftLabel
        left.isEnabled = splitEnabled
        right.setLabel(rightLabel, null, splitEnabled)
        if (targetSplit != split) {
            setSplit(split, animate, onMerged)
        } else {
            syncVisibility()
            if (!split && splitProgress == 0f) {
                onMerged?.invoke()
            }
        }
    }

    fun setSplit(split: Boolean, animate: Boolean = true, onMerged: (() -> Unit)? = null) {
        targetSplit = split
        onMergedCallback = if (!split) onMerged else null
        splitAnimator?.cancel()
        splitAnimator = null
        val target = if (split) 1f else 0f
        if (!animate || reducedMotion || splitProgress == target) {
            splitProgress = target
            syncVisibility()
            requestLayout()
            invalidate()
            if (!split) onMergedCallback?.also { onMergedCallback = null }?.invoke()
            return
        }
        val start = splitProgress
        splitAnimator = ValueAnimator.ofFloat(start, target).apply {
            duration = 360L
            interpolator = splitEase
            addUpdateListener { anim ->
                splitProgress = anim.animatedValue as Float
                syncVisibility()
                requestLayout()
                invalidate()
            }
            addListener(object : AnimatorListenerAdapter() {
                private var cancelled = false
                override fun onAnimationCancel(animation: Animator) { cancelled = true }
                override fun onAnimationEnd(animation: Animator) {
                    if (!cancelled) {
                        splitProgress = target
                        syncVisibility()
                        requestLayout()
                        invalidate()
                        if (!split) onMergedCallback?.also { onMergedCallback = null }?.invoke()
                    }
                }
            })
            start()
        }
    }

    private fun syncVisibility() {
        val t = splitProgress
        val leftTargetAlpha = if (left.isEnabled) 1f else 0.35f
        when {
            t <= 0f -> {
                if (single.background !== singleBg) single.background = singleBg
                if (left.background !== leftBg) left.background = leftBg
                if (right.background !== rightBg) right.background = rightBg
                single.visibility = VISIBLE
                single.alpha = single.targetAlpha
                left.visibility = INVISIBLE
                left.alpha = 0f
                right.visibility = INVISIBLE
                right.alpha = 0f
            }
            t >= 1f -> {
                if (single.background !== singleBg) single.background = singleBg
                if (left.background !== leftBg) left.background = leftBg
                if (right.background !== rightBg) right.background = rightBg
                single.visibility = INVISIBLE
                single.alpha = 0f
                left.visibility = VISIBLE
                left.alpha = leftTargetAlpha
                right.visibility = VISIBLE
                right.alpha = right.targetAlpha
            }
            else -> {
                single.cancelAlphaAnimator()
                right.cancelAlphaAnimator()
                if (single.background != null) single.background = null
                if (left.background != null) left.background = null
                if (right.background != null) right.background = null
                val pinch = (t / 0.45f).coerceIn(0f, 1f)
                val sep = ((t - 0.45f) / 0.55f).coerceIn(0f, 1f)
                val dress = ((sep - 0.25f) / 0.75f).coerceIn(0f, 1f)
                single.visibility = VISIBLE
                single.alpha = (1f - pinch) * single.targetAlpha
                left.visibility = VISIBLE
                left.alpha = dress * leftTargetAlpha
                right.visibility = VISIBLE
                right.alpha = dress * right.targetAlpha
            }
        }
    }

    override fun onDraw(canvas: Canvas) {
        val t = splitProgress
        if (t <= 0f || t >= 1f || width <= 0 || height <= 0) return
        val w = width.toFloat()
        val h = height.toFloat()
        val r = h / 2f
        val m = w / 2f
        val pinch = (t / 0.45f).coerceIn(0f, 1f)
        val sep = ((t - 0.45f) / 0.55f).coerceIn(0f, 1f)
        val dress = ((sep - 0.25f) / 0.75f).coerceIn(0f, 1f)
        val leftTargetAlpha = if (left.isEnabled) 1f else 0.35f
        val activeRightAlpha = right.targetAlpha

        if (sep <= 0f) {
            val fillAlpha = single.targetAlpha + (activeRightAlpha - single.targetAlpha) * pinch
            shapePaint.color = accentColor
            shapePaint.alpha = (fillAlpha * 255f).roundToInt().coerceIn(0, 255)
            buildJoinedPinchPath(w, h, r, m, pinch)
            canvas.drawPath(pinchPath, shapePaint)
            return
        }

        val halfGap = (gapPx * sep) / 2f
        val leftRight = (m - halfGap).coerceAtLeast(h)
        val rightLeft = (m + halfGap).coerceAtMost(w - h)

        // Left half transitions from accent capsule to outlined ghost capsule
        val accentFrac = ((1f - dress) * activeRightAlpha).coerceIn(0f, 1f)
        if (dress > 0f) {
            capsuleRect.set(0f, 0f, leftRight, h)
            shapePaint.color = bgColor
            shapePaint.alpha = (dress * leftTargetAlpha * 255f).roundToInt().coerceIn(0, 255)
            canvas.drawRoundRect(capsuleRect, r, r, shapePaint)
        }
        if (accentFrac > 0f) {
            capsuleRect.set(0f, 0f, leftRight, h)
            shapePaint.color = accentColor
            shapePaint.alpha = (accentFrac * 255f).roundToInt().coerceIn(0, 255)
            canvas.drawRoundRect(capsuleRect, r, r, shapePaint)
        }
        if (dress > 0f) {
            val inset = strokePaint.strokeWidth / 2f
            capsuleRect.set(inset, inset, leftRight - inset, h - inset)
            strokePaint.alpha = (dress * leftTargetAlpha * 255f).roundToInt().coerceIn(0, 255)
            canvas.drawRoundRect(capsuleRect, r - inset, r - inset, strokePaint)
        }

        // Right half stays accent capsule
        capsuleRect.set(rightLeft, 0f, w, h)
        shapePaint.color = accentColor
        shapePaint.alpha = (activeRightAlpha * 255f).roundToInt().coerceIn(0, 255)
        canvas.drawRoundRect(capsuleRect, r, r, shapePaint)
    }

    private fun buildJoinedPinchPath(w: Float, h: Float, r: Float, m: Float, p: Float) {
        val d = p * r
        val k = 0.552f * r
        val c2x = (1f - p) * 0.35f * r
        val topMidY = d
        val botMidY = h - d
        pinchPath.rewind()
        pinchPath.moveTo(r, 0f)
        pinchPath.lineTo(m - r, 0f)
        pinchPath.cubicTo(m - r + k, 0f, m - c2x, d * (1f - 0.448f), m, topMidY)
        pinchPath.cubicTo(m + c2x, d * (1f - 0.448f), m + r - k, 0f, m + r, 0f)
        pinchPath.lineTo(w - r, 0f)
        pinchPath.arcTo(w - 2f * r, 0f, w, h, -90f, 180f, false)
        pinchPath.lineTo(m + r, h)
        pinchPath.cubicTo(m + r - k, h, m + c2x, h - d * (1f - 0.448f), m, botMidY)
        pinchPath.cubicTo(m - c2x, h - d * (1f - 0.448f), m - r + k, h, m - r, h)
        pinchPath.lineTo(r, h)
        pinchPath.arcTo(0f, 0f, 2f * r, h, 90f, 180f, false)
        pinchPath.close()
    }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val available = (MeasureSpec.getSize(widthMeasureSpec) - context.dp(8)).coerceAtLeast(0)
        val width = min(available, context.dp(maxWidthDp))
        val halfW = ((width - gapPx) / 2).coerceAtLeast(1)
        val compact = width < context.dp(240)
        left.textSize = if (compact) 13.5f else 15f
        single.setCompactStyle(compact)
        right.setCompactStyle(true)
        val hSpec = MeasureSpec.makeMeasureSpec(context.dp(54), MeasureSpec.EXACTLY)
        single.measure(MeasureSpec.makeMeasureSpec(width, MeasureSpec.EXACTLY), hSpec)
        left.measure(MeasureSpec.makeMeasureSpec(halfW, MeasureSpec.EXACTLY), hSpec)
        right.measure(MeasureSpec.makeMeasureSpec(halfW, MeasureSpec.EXACTLY), hSpec)
        setMeasuredDimension(width, single.measuredHeight)
    }

    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) {
        val w = r - l
        val h = b - t
        val halfW = ((w - gapPx) / 2).coerceAtLeast(1)
        val sep = ((splitProgress - 0.45f) / 0.55f).coerceIn(0f, 1f)
        val shift = ((gapPx / 2f) * (1f - sep)).roundToInt()
        single.layout(0, 0, w, h)
        left.layout(shift, 0, shift + halfW, h)
        right.layout(w - halfW - shift, 0, w - shift, h)
    }

    override fun onDetachedFromWindow() {
        splitAnimator?.cancel()
        splitAnimator = null
        super.onDetachedFromWindow()
    }
}

/** Format O1: "FORMAT FOR ALL" mono label + single-line 4-part segmented bar while loading. */
internal class StashFormatRow(
    ctx: Context,
    private val onSelect: (LoadingFormatPreset) -> Unit,
) : LinearLayout(ctx) {
    private val bar: LinearLayout
    private val buttons = mutableMapOf<LoadingFormatPreset, TextView>()
    private var selected = LoadingFormatPreset.DEFAULT

    init {
        orientation = VERTICAL
        addView(stashLabel(ctx, "Format for all"), LayoutParams(-1, -2).apply {
            setMargins(ctx.dp(4), 0, ctx.dp(4), ctx.dp(5))
        })
        bar = LinearLayout(ctx).apply {
            orientation = HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            background = Ui.rounded(ctx, ctx.getColor(R.color.surface), 20, ctx.getColor(R.color.outline))
            val pad = ctx.dp(3)
            setPadding(pad, pad, pad, pad)
        }
        LoadingFormatPreset.entries.forEach { preset ->
            val btn = stashText(ctx, preset.label, 12, R.color.text_2, 400).apply {
                gravity = Gravity.CENTER
                maxLines = 1
                ellipsize = TextUtils.TruncateAt.END
                isFocusable = true
                setOnClickListener {
                    if (selected != preset) {
                        setPreset(preset)
                        onSelect(preset)
                    }
                }
            }
            buttons[preset] = btn
            bar.addView(btn, LayoutParams(0, ctx.dp(34), 1f))
        }
        addView(bar, LayoutParams(-1, -2))
        setPreset(LoadingFormatPreset.DEFAULT)
    }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val w = MeasureSpec.getSize(widthMeasureSpec)
        val size = if (w in 1 until context.dp(260)) 11f else 12.5f
        val targetPx = Ui.sp(context, size)
        buttons.values.forEach { if (kotlin.math.abs(it.textSize - targetPx) > 0.5f) it.textSize = size }
        super.onMeasure(widthMeasureSpec, heightMeasureSpec)
    }

    fun setPreset(preset: LoadingFormatPreset) {
        selected = preset
        buttons.forEach { (p, btn) ->
            val on = p == preset
            btn.typeface = Ui.font(context, if (on) 600 else 400)
            btn.setTextColor(context.getColor(if (on) R.color.on_accent else R.color.text_2))
            btn.background = if (on) Ui.rounded(context, context.getColor(R.color.accent), 16) else null
        }
    }
}

/** X3 exit: button lifts off, shrinks into a ~56x20dp pill at the top center status bar. */
internal class StashFlyPillView(
    ctx: Context,
    private val label: String,
    private val startX: Float,
    private val startY: Float,
    private val startW: Float,
    private val startH: Float,
    private val endX: Float,
    private val endY: Float,
    private val endW: Float,
    private val endH: Float,
) : View(ctx) {
    private val bgPaint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val textPaint = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
        color = ctx.getColor(R.color.on_accent)
        typeface = Ui.font(ctx, 600)
        textSize = Ui.sp(ctx, 16)
    }
    private val checkPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = ctx.getColor(R.color.on_accent)
        style = Paint.Style.STROKE
        strokeWidth = ctx.dp(2).toFloat()
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }
    private val checkPath = Path()
    private val yEase = PathInterpolator(0.3f, 0f, 0.2f, 1f)
    private val argb = android.animation.ArgbEvaluator()
    private val startColor = ctx.getColor(R.color.accent)
    private val endColor = 0xFF2A2A2E.toInt()
    private val rect = android.graphics.RectF()
    var progress = 0f
        set(value) {
            field = value.coerceIn(0f, 1f)
            invalidate()
        }

    override fun onDraw(canvas: Canvas) {
        val e = stashEase.getInterpolation(progress)
        val ye = yEase.getInterpolation(progress)
        val x = startX + (endX - startX) * e
        val y = startY + (endY - startY) * ye
        val w = startW + (endW - startW) * e
        val h = startH + (endH - startH) * e
        val r = h / 2f
        val colorFrac = (progress / 0.75f).coerceIn(0f, 1f)
        bgPaint.color = argb.evaluate(colorFrac, startColor, endColor) as Int
        val viewAlpha = if (progress > 0.88f) ((1f - progress) / 0.12f).coerceIn(0f, 1f) else 1f
        bgPaint.alpha = ((bgPaint.alpha) * viewAlpha).roundToInt()
        rect.set(x, y, x + w, y + h)
        canvas.drawRoundRect(rect, r, r, bgPaint)

        val labelAlpha = ((1f - progress / 0.35f).coerceIn(0f, 1f) * 255).roundToInt()
        if (labelAlpha > 0) {
            val checkSize = context.dp(15).toFloat()
            val gap = context.dp(6).toFloat()
            val textW = textPaint.measureText(label)
            val totalW = checkSize + gap + textW
            val cx = x + (w - totalW) / 2f
            val cy = y + h / 2f
            checkPaint.alpha = labelAlpha
            checkPath.rewind()
            checkPath.moveTo(cx + checkSize * 0.12f, cy + checkSize * 0.03f)
            checkPath.lineTo(cx + checkSize * 0.38f, cy + checkSize * 0.30f)
            checkPath.lineTo(cx + checkSize * 0.88f, cy - checkSize * 0.25f)
            canvas.drawPath(checkPath, checkPaint)

            textPaint.alpha = labelAlpha
            val baseline = cy - (textPaint.descent() + textPaint.ascent()) / 2f
            canvas.drawText(label, cx + checkSize + gap, baseline, textPaint)
        }
    }
}

/** P1/M2 morph proxy: shrinks the big card into the small Customize preview row/chip. */
internal class StashMorphProxyView(ctx: Context) : View(ctx) {
    private val cardPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = ctx.getColor(R.color.surface) }
    private val picBgPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = 0xFF26262A.toInt() }
    private val bitmapPaint = Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
    private val frostPaint = Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
    private val titlePaint = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
        color = ctx.getColor(R.color.text)
        typeface = Ui.font(ctx, 500)
        textSize = Ui.sp(ctx, 14f)
    }
    private val metaPaint = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
        color = ctx.getColor(R.color.muted)
        typeface = Ui.font(ctx, 400)
        textSize = Ui.sp(ctx, 12f)
    }
    private val cardClip = Path()
    private val picClip = Path()
    private val cardRect = android.graphics.RectF()
    private val picRect = android.graphics.RectF()
    private val flapRect = android.graphics.RectF()
    private val srcRect = android.graphics.Rect()
    private val dstRect = android.graphics.RectF()
    private var frostedSource: Bitmap? = null
    private var frostedBitmap: Bitmap? = null

    var startCard = android.graphics.RectF()
    var endCard = android.graphics.RectF()
    var startPic = android.graphics.RectF()
    var endPic = android.graphics.RectF()
    var startCardRadius = 0f
    var endCardRadius = 0f
    var startPicRadius = 0f
    var endPicRadius = 0f
    var startFlapOverlap = 0f
    var landscape = false
        set(value) {
            if (field != value) {
                field = value
                titlePaint.textSize = Ui.sp(context, if (value) 13f else 14f)
                metaPaint.textSize = Ui.sp(context, if (value) 11.5f else 12f)
            }
        }
    var bitmap: Bitmap? = null
        set(value) {
            if (field !== value) {
                field = value
                frostedBitmap = value?.let(::makeFrosted)
                frostedSource = value
            }
        }
    var title: String = ""
    var meta: String = ""
    var progress: Float = 0f
        set(value) {
            field = value.coerceIn(0f, 1f)
            invalidate()
        }

    private fun makeFrosted(source: Bitmap): Bitmap {
        val longSide = max(source.width, source.height).toFloat().coerceAtLeast(1f)
        val w = (source.width * 40 / longSide).roundToInt().coerceIn(1, source.width)
        val h = (source.height * 40 / longSide).roundToInt().coerceIn(1, source.height)
        val scaled = Bitmap.createScaledBitmap(source, w, h, true)
        val from = IntArray(w * h)
        val to = IntArray(w * h)
        scaled.getPixels(from, 0, w, 0, 0, w, h)
        if (scaled !== source) scaled.recycle()
        val dim = 0.62f
        for (y in 0 until h) for (x in 0 until w) {
            var r = 0
            var g = 0
            var b = 0
            for (dy in -2..2) for (dx in -2..2) {
                val p = from[(y + dy).coerceIn(0, h - 1) * w + (x + dx).coerceIn(0, w - 1)]
                r += android.graphics.Color.red(p)
                g += android.graphics.Color.green(p)
                b += android.graphics.Color.blue(p)
            }
            to[y * w + x] = android.graphics.Color.rgb(
                (r / 25f * dim).roundToInt().coerceIn(0, 255),
                (g / 25f * dim).roundToInt().coerceIn(0, 255),
                (b / 25f * dim).roundToInt().coerceIn(0, 255),
            )
        }
        return Bitmap.createBitmap(to, w, h, Bitmap.Config.ARGB_8888)
    }

    private fun lerp(a: Float, b: Float, t: Float) = a + (b - a) * t

    private fun lerpRect(out: android.graphics.RectF, a: android.graphics.RectF, b: android.graphics.RectF, t: Float) {
        out.set(lerp(a.left, b.left, t), lerp(a.top, b.top, t), lerp(a.right, b.right, t), lerp(a.bottom, b.bottom, t))
    }

    private fun drawCenterCrop(canvas: Canvas, bmp: Bitmap, alphaInt: Int, paint: Paint) {
        if (alphaInt <= 0) return
        val scale = max(picRect.width() / bmp.width, picRect.height() / bmp.height)
        val dw = bmp.width * scale
        val dh = bmp.height * scale
        val dx = picRect.centerX() - dw / 2f
        val dy = picRect.centerY() - dh / 2f
        srcRect.set(0, 0, bmp.width, bmp.height)
        dstRect.set(dx, dy, dx + dw, dy + dh)
        paint.alpha = alphaInt
        canvas.drawBitmap(bmp, srcRect, dstRect, paint)
    }

    override fun onDraw(canvas: Canvas) {
        if (startCard.isEmpty || endCard.isEmpty) return
        val t = progress
        lerpRect(cardRect, startCard, endCard, t)
        lerpRect(picRect, startPic, endPic, t)
        val cardR = lerp(startCardRadius, endCardRadius, t)
        val picR = lerp(startPicRadius, endPicRadius, t)

        cardPaint.alpha = 255
        canvas.drawRoundRect(cardRect, cardR, cardR, cardPaint)
        val savedCard = canvas.save()
        cardClip.rewind()
        cardClip.addRoundRect(cardRect, cardR, cardR, Path.Direction.CW)
        canvas.clipPath(cardClip)

        val savedPic = canvas.save()
        picClip.rewind()
        picClip.addRoundRect(picRect, picR, picR, Path.Direction.CW)
        canvas.clipPath(picClip)
        val bmp = bitmap
        if (bmp != null) {
            val cropReveal = (t / 0.65f).coerceIn(0f, 1f)
            val frosted = if (frostedSource === bmp) frostedBitmap else null
            if (frosted != null && cropReveal < 1f) {
                drawCenterCrop(canvas, frosted, ((1f - cropReveal) * 255f).roundToInt(), frostPaint)
            }
            if (cropReveal > 0f || frosted == null) {
                val sharpAlpha = if (frosted != null) (cropReveal * 255f).roundToInt() else (lerp(0.58f, 1f, t) * 255f).roundToInt()
                drawCenterCrop(canvas, bmp, sharpAlpha, bitmapPaint)
            }
        } else {
            canvas.drawRect(picRect, picBgPaint)
        }
        canvas.restoreToCount(savedPic)

        val flapFade = (1f - t / 0.45f).coerceIn(0f, 1f)
        if (flapFade > 0f && startFlapOverlap > 0f) {
            val flapTop = (picRect.bottom - startFlapOverlap * flapFade).coerceAtLeast(cardRect.top)
            if (cardRect.bottom > flapTop) {
                flapRect.set(cardRect.left, flapTop, cardRect.right, cardRect.bottom)
                cardPaint.alpha = (flapFade * 255f).roundToInt()
                canvas.drawRect(flapRect, cardPaint)
            }
        }

        val textFrac = ((t - 0.62f) / 0.38f).coerceIn(0f, 1f)
        if (textFrac > 0f && cardRect.right > picRect.right + context.dp(24)) {
            val textGap = context.dp(if (landscape) 10 else 12)
            val textLeft = picRect.right + textGap
            val availW = (cardRect.right - context.dp(12) - textLeft).coerceAtLeast(0f)
            if (availW > 0f) {
                titlePaint.alpha = (textFrac * 255).roundToInt()
                metaPaint.alpha = (textFrac * 255).roundToInt()
                val tText = TextUtils.ellipsize(title, titlePaint, availW, TextUtils.TruncateAt.END).toString()
                val mText = TextUtils.ellipsize(meta, metaPaint, availW, TextUtils.TruncateAt.END).toString()
                val cy = cardRect.centerY()
                val titleBase = cy - context.dp(if (landscape) 2 else 3)
                val metaBase = cy + context.dp(if (landscape) 13 else 15)
                canvas.drawText(tText, textLeft, titleBase, titlePaint)
                if (mText.isNotEmpty()) canvas.drawText(mText, textLeft, metaBase, metaPaint)
            }
        }
        canvas.restoreToCount(savedCard)
    }
}

internal data class StashChoice(val label: String, val detail: String?, val selected: Boolean, val choose: () -> Unit)
internal data class StashSetting(
    val label: String,
    val value: String,
    val choices: List<StashChoice> = emptyList(),
    val open: (() -> Unit)? = null,
) {
    val enabled: Boolean get() = choices.isNotEmpty() || open != null
}

internal class StashMenus(private val root: ViewGroup) {
    private class ActiveMenu(
        val overlay: FrameLayout,
        val dim: View,
        val content: View,
        val caret: View?,
        val attachAbove: Boolean,
        var dismissing: Boolean = false,
    )

    private var active: ActiveMenu? = null
    private val reducedMotion get() = !ValueAnimator.areAnimatorsEnabled()

    val isShowing: Boolean get() = active != null

    fun dismiss(immediate: Boolean = false) {
        val menu = active ?: return
        if (immediate) {
            removeMenu(menu)
            return
        }
        if (menu.dismissing) return
        menu.dismissing = true
        menu.dim.animate().cancel()
        menu.content.animate().cancel()
        rotateCaret(menu.caret, 0f)
        if (reducedMotion) {
            menu.dim.animate().alpha(0f).setDuration(200).setInterpolator(LinearInterpolator()).start()
            menu.content.animate().alpha(0f).setDuration(200).setInterpolator(LinearInterpolator())
                .withEndAction { removeMenu(menu) }.start()
        } else {
            val shift = (if (menu.attachAbove) root.context.dp(6) else -root.context.dp(6)).toFloat()
            menu.dim.animate().alpha(0f).setDuration(170).setInterpolator(stashEase).start()
            menu.content.animate().alpha(0f).scaleX(0.95f).scaleY(0.95f).translationY(shift)
                .setDuration(170).setInterpolator(stashEase)
                .withEndAction { removeMenu(menu) }.start()
        }
    }

    private fun removeMenu(menu: ActiveMenu) {
        menu.dim.animate().cancel()
        menu.content.animate().cancel()
        if (menu.overlay.parent === root) root.removeView(menu.overlay)
        if (active === menu) active = null
    }

    fun show(anchor: View, setting: StashSetting, caret: View? = null) {
        dismiss(immediate = true)
        val ctx = root.context
        val items = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(ctx.dp(6), ctx.dp(6), ctx.dp(6), ctx.dp(6))
            addView(stashLabel(ctx, setting.label).apply { setPadding(ctx.dp(12), ctx.dp(8), ctx.dp(12), ctx.dp(6)) })
        }
        val dim = View(ctx).apply {
            setBackgroundColor(0x66000000)
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            setOnClickListener { dismiss() }
        }
        setting.choices.forEach { choice ->
            val row = object : LinearLayout(ctx) {
                override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
                    super.onInitializeAccessibilityNodeInfo(info)
                    info.className = "android.widget.RadioButton"
                    info.isCheckable = true
                    info.isChecked = choice.selected
                }
            }.apply {
                gravity = Gravity.CENTER_VERTICAL
                setPadding(ctx.dp(12), 0, ctx.dp(12), 0)
                background = Ui.ripple(ctx, Ui.rounded(ctx, if (choice.selected) 0xFF262626.toInt() else 0, 12), 12)
                isFocusable = true
                contentDescription = listOfNotNull(choice.label, choice.detail).joinToString(", ")
                addView(StashMark(ctx, radio = true).apply { checked = choice.selected }, LinearLayout.LayoutParams(ctx.dp(18), ctx.dp(18)))
                addView(stashText(ctx, choice.label, 15).apply { maxLines = 2 }, LinearLayout.LayoutParams(0, -2, 1f).apply { marginStart = ctx.dp(10) })
                choice.detail?.let { detail ->
                    addView(stashText(ctx, detail, 12, R.color.muted, 500, true), LinearLayout.LayoutParams(-2, -2).apply { marginStart = ctx.dp(6) })
                }
                setOnClickListener {
                    dismiss()
                    choice.choose()
                }
            }
            items.addView(row, LinearLayout.LayoutParams(-1, ctx.dp(48)))
        }
        val bounds = Rect()
        root.getWindowVisibleDisplayFrame(bounds)
        if (bounds.isEmpty) return
        val rootPos = IntArray(2)
        val anchorPos = IntArray(2)
        root.getLocationOnScreen(rootPos)
        anchor.getLocationOnScreen(anchorPos)
        val margin = ctx.dp(12)
        val gap = ctx.dp(6)
        val width = min(ctx.dp(236), bounds.width() - 2 * margin).coerceAtLeast(1)
        val above = anchorPos[1] - bounds.top - gap
        val below = bounds.bottom - anchorPos[1] - anchor.height - gap
        val menuContent = ScrollView(ctx).apply {
            isVerticalScrollBarEnabled = false
            clipToOutline = true
            elevation = ctx.dp(24).toFloat()
            background = Ui.rounded(ctx, ctx.getColor(R.color.menu), 18, ctx.getColor(R.color.outline))
            isClickable = true
            addView(items)
        }
        items.measure(View.MeasureSpec.makeMeasureSpec(width, View.MeasureSpec.EXACTLY), View.MeasureSpec.UNSPECIFIED)
        val attachAbove = items.measuredHeight <= above || above >= below
        val height = min(items.measuredHeight, if (attachAbove) above else below).coerceAtLeast(1)
        val minLeft = bounds.left - rootPos[0] + margin
        val maxLeft = max(minLeft, bounds.right - rootPos[0] - width - margin)
        val left = (anchorPos[0] - rootPos[0]).coerceIn(minLeft, maxLeft)
        val anchorTop = anchorPos[1] - rootPos[1]
        val top = if (attachAbove) anchorTop - height - gap else anchorTop + anchor.height + gap
        val overlay = FrameLayout(ctx).apply {
            isClickable = true
            isFocusableInTouchMode = true
            setOnKeyListener { _, keyCode, event ->
                if (keyCode == KeyEvent.KEYCODE_BACK && event.action == KeyEvent.ACTION_UP) {
                    dismiss()
                    true
                } else false
            }
            addView(dim, FrameLayout.LayoutParams(-1, -1))
            addView(menuContent, FrameLayout.LayoutParams(width, height).apply {
                leftMargin = left
                topMargin = top
            })
        }
        val menu = ActiveMenu(overlay, dim, menuContent, caret, attachAbove)
        active = menu
        root.addView(overlay, ViewGroup.LayoutParams(-1, -1))
        overlay.requestFocus()
        rotateCaret(caret, 180f)
        if (reducedMotion) {
            dim.alpha = 0f
            dim.animate().alpha(1f).setDuration(200).setInterpolator(LinearInterpolator()).start()
            menuContent.alpha = 0f
            menuContent.animate().alpha(1f).setDuration(200).setInterpolator(LinearInterpolator()).start()
        } else {
            dim.alpha = 0f
            dim.animate().alpha(1f).setDuration(220).setInterpolator(stashEase).start()
            val anchorCenterX = (anchorPos[0] - rootPos[0]) + anchor.width / 2f
            menuContent.pivotX = (anchorCenterX - left).coerceIn(0f, width.toFloat())
            menuContent.pivotY = if (attachAbove) height.toFloat() else 0f
            menuContent.alpha = 0f
            menuContent.scaleX = 0.94f
            menuContent.scaleY = 0.94f
            menuContent.translationY = (if (attachAbove) ctx.dp(8) else -ctx.dp(8)).toFloat()
            menuContent.animate().alpha(1f).scaleX(1f).scaleY(1f).translationY(0f)
                .setDuration(220).setInterpolator(stashEase).start()
        }
        menuContent.sendAccessibilityEvent(AccessibilityEvent.TYPE_VIEW_FOCUSED)
    }

    private fun rotateCaret(caret: View?, rotation: Float) {
        if (caret == null) return
        caret.animate().cancel()
        if (reducedMotion) caret.rotation = rotation else {
            caret.animate().rotation(rotation).setDuration(260).setInterpolator(caretEase).start()
        }
    }
}

internal class StashStrip(ctx: Context, private val menus: StashMenus) : LinearLayout(ctx) {
    private val segments = mutableListOf<Segment>()

    init {
        orientation = HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        clipToOutline = true
        background = Ui.rounded(ctx, ctx.getColor(R.color.bg), 18, ctx.getColor(R.color.outline))
    }

    fun setSettings(settings: List<StashSetting>) {
        if (segments.size != settings.size) {
            removeAllViews()
            segments.clear()
            repeat(settings.size) { index ->
                if (index > 0) addView(View(context).apply { setBackgroundColor(context.getColor(R.color.outline)) }, LayoutParams(context.dp(1), -1))
                segments += Segment().also { addView(it, LayoutParams(0, -1, 1f)) }
            }
        }
        segments.zip(settings).forEach { (segment, setting) -> segment.bind(setting) }
    }

    private inner class Segment : LinearLayout(this@StashStrip.context) {
        private val label = stashLabel(context, "")
        private val value = stashText(context, "", 15).apply {
            maxLines = 1
            ellipsize = TextUtils.TruncateAt.END
        }
        private val caret = StashGlyph(context, StashGlyph.Kind.CARET, R.color.muted)

        init {
            orientation = VERTICAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(context.dp(12), 0, context.dp(12), 0)
            addView(label, LayoutParams(-1, -2))
            addView(LinearLayout(context).apply {
                gravity = Gravity.CENTER_VERTICAL
                addView(value, LayoutParams(-2, -2).apply { weight = 1f })
                addView(caret, LayoutParams(context.dp(12), context.dp(12)).apply { marginStart = context.dp(4) })
            }, LayoutParams(-2, -2).apply { topMargin = context.dp(3) })
        }

        fun bind(setting: StashSetting) {
            label.text = setting.label
            value.text = setting.value
            val isCustom = setting.value == "Custom"
            value.setTextColor(context.getColor(if (setting.enabled || isCustom) R.color.text else R.color.muted))
            value.typeface = Ui.font(context, when {
                isCustom -> 600
                setting.enabled -> 500
                else -> 400
            })
            caret.visibility = if (setting.enabled) VISIBLE else GONE
            background = if (setting.enabled) Ui.ripple(context, null, 0) else null
            isFocusable = setting.enabled
            contentDescription = if (setting.enabled) "${setting.label}, ${setting.value}" else null
            if (setting.enabled) {
                setOnClickListener {
                    if (setting.open != null) setting.open.invoke() else menus.show(this, setting, caret)
                }
            } else {
                setOnClickListener(null)
                isClickable = false
            }
        }
    }
}

internal class StashGlyph(ctx: Context, private val kind: Kind, color: Int) : View(ctx) {
    enum class Kind { BACK, CHEVRON, CARET }
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        this.color = ctx.getColor(color)
        style = Paint.Style.STROKE
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }
    private val path = Path()

    override fun onDraw(canvas: Canvas) {
        val side = min(width, height).toFloat()
        val cx = width / 2f
        val cy = height / 2f
        paint.strokeWidth = side * .11f
        path.rewind()
        when (kind) {
            Kind.BACK -> {
                path.moveTo(cx + .16f * side, cy - .26f * side)
                path.lineTo(cx - .11f * side, cy)
                path.lineTo(cx + .16f * side, cy + .26f * side)
            }
            Kind.CHEVRON -> {
                path.moveTo(cx - .12f * side, cy - .25f * side)
                path.lineTo(cx + .15f * side, cy)
                path.lineTo(cx - .12f * side, cy + .25f * side)
            }
            Kind.CARET -> {
                path.moveTo(cx - .25f * side, cy - .11f * side)
                path.lineTo(cx, cy + .14f * side)
                path.lineTo(cx + .25f * side, cy - .11f * side)
            }
        }
        canvas.drawPath(path, paint)
    }
}

internal class StashMark(ctx: Context, private val radio: Boolean = false) : View(ctx) {
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val tick = Path()
    var checked = false
        set(value) { field = value; invalidate() }
    var available = true
        set(value) { field = value; invalidate() }

    override fun onDraw(canvas: Canvas) {
        val x = width / 2f
        val y = height / 2f
        val radius = min(x, y)
        val outline = radius * .13f
        paint.color = when {
            checked -> context.getColor(R.color.text)
            !available -> 0xFF333333.toInt()
            radio -> context.getColor(R.color.muted)
            else -> 0xFF555555.toInt()
        }
        paint.style = if (checked && !radio) Paint.Style.FILL else Paint.Style.STROKE
        paint.strokeWidth = outline
        canvas.drawCircle(x, y, radius - outline / 2f, paint)
        if (!checked) return
        if (radio) {
            paint.style = Paint.Style.FILL
            canvas.drawCircle(x, y, radius * .44f, paint)
        } else {
            paint.color = context.getColor(R.color.on_accent)
            paint.style = Paint.Style.STROKE
            paint.strokeCap = Paint.Cap.ROUND
            paint.strokeJoin = Paint.Join.ROUND
            paint.strokeWidth = radius * .18f
            tick.rewind()
            tick.moveTo(x - radius * .37f, y + radius * .05f)
            tick.lineTo(x - radius * .11f, y + radius * .32f)
            tick.lineTo(x + radius * .42f, y - radius * .27f)
            canvas.drawPath(tick, paint)
        }
    }
}
