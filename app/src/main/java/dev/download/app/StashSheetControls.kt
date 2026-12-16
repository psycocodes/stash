package dev.download.app

import android.animation.ValueAnimator
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Rect
import android.graphics.drawable.ColorDrawable
import android.content.Context
import android.text.SpannableStringBuilder
import android.text.Spanned
import android.text.TextPaint
import android.text.TextUtils
import android.text.style.ForegroundColorSpan
import android.text.style.MetricAffectingSpan
import android.text.style.ReplacementSpan
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.accessibility.AccessibilityNodeInfo
import android.view.animation.PathInterpolator
import android.widget.LinearLayout
import android.widget.PopupWindow
import android.widget.ScrollView
import android.widget.TextView
import kotlin.math.max
import kotlin.math.min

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

internal fun stashAction(ctx: Context, label: String, click: () -> Unit) = Ui.primary(ctx, label).apply {
    typeface = Ui.font(ctx, 600)
    includeFontPadding = false
    minHeight = ctx.dp(54)
    setOnClickListener { click() }
}

internal fun stashGhost(ctx: Context, label: String, click: () -> Unit) = stashText(ctx, label, 16, weight = 600).apply {
    gravity = Gravity.CENTER
    background = Ui.ripple(ctx, Ui.rounded(ctx, 0, 27, 0xFF3A3A3A.toInt()), 27)
    minHeight = ctx.dp(54)
    isFocusable = true
    setOnClickListener { click() }
}

internal fun TextView.stashLabel(label: String, size: String?, enabled: Boolean, live: Boolean = false) {
    val ctx = context
    val content = SpannableStringBuilder()
    if (live) {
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
    text = content
    contentDescription = listOfNotNull(label, size).joinToString(" ")
    isEnabled = enabled
    alpha = if (enabled) 1f else .35f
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
    private var popup: PopupWindow? = null
    private val reducedMotion get() = !ValueAnimator.areAnimatorsEnabled()

    fun dismiss() = popup?.dismiss()

    fun show(anchor: View, setting: StashSetting, caret: View? = null) {
        dismiss()
        val ctx = root.context
        val items = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(ctx.dp(6), ctx.dp(6), ctx.dp(6), ctx.dp(6))
            addView(stashLabel(ctx, setting.label).apply { setPadding(ctx.dp(12), ctx.dp(8), ctx.dp(12), ctx.dp(6)) })
        }
        val dim = View(ctx).apply { setBackgroundColor(0x66000000) }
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
        val position = IntArray(2)
        anchor.getLocationOnScreen(position)
        val margin = ctx.dp(12)
        val gap = ctx.dp(6)
        val width = min(ctx.dp(236), bounds.width() - 2 * margin).coerceAtLeast(1)
        val above = position[1] - bounds.top - gap
        val below = bounds.bottom - position[1] - anchor.height - gap
        val menuContent = ScrollView(ctx).apply {
            isVerticalScrollBarEnabled = false
            clipToOutline = true
            background = Ui.rounded(ctx, ctx.getColor(R.color.menu), 18, ctx.getColor(R.color.outline))
            addView(items)
        }
        items.measure(View.MeasureSpec.makeMeasureSpec(width, View.MeasureSpec.EXACTLY), View.MeasureSpec.UNSPECIFIED)
        val attachAbove = items.measuredHeight <= above || above >= below
        val height = min(items.measuredHeight, if (attachAbove) above else below).coerceAtLeast(1)
        val left = position[0].coerceIn(bounds.left + margin, max(bounds.left + margin, bounds.right - width - margin))
        val top = if (attachAbove) position[1] - height - gap else position[1] + anchor.height + gap
        popup = PopupWindow(menuContent, width, height, true).apply {
            isOutsideTouchable = true
            elevation = ctx.dp(24).toFloat()
            setBackgroundDrawable(ColorDrawable(0))
            setIsLaidOutInScreen(true)
            animationStyle = 0
            inputMethodMode = PopupWindow.INPUT_METHOD_NOT_NEEDED
            setOnDismissListener {
                root.removeView(dim)
                rotateCaret(caret, 0f)
                popup = null
            }
        }
        root.addView(dim, ViewGroup.LayoutParams(-1, -1))
        rotateCaret(caret, 180f)
        popup?.showAtLocation(root, Gravity.TOP or Gravity.LEFT, left, top)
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
            value.setTextColor(context.getColor(if (setting.enabled) R.color.text else R.color.muted))
            value.typeface = Ui.font(context, if (setting.enabled) 500 else 400)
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
