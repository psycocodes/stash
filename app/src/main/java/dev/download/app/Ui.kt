package dev.download.app

import android.content.Context
import android.content.res.ColorStateList
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.RippleDrawable
import android.os.Build
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.WindowInsets
import android.widget.LinearLayout
import android.widget.TextView

/** Shared view vocabulary: one type scale, one shape language, one set of colour roles. */
object Ui {
    fun dp(ctx: Context, v: Number): Int = (v.toFloat() * ctx.resources.displayMetrics.density + 0.5f).toInt()
    fun color(ctx: Context, id: Int): Int = ctx.getColor(id)

    fun rounded(ctx: Context, fill: Int, radiusDp: Int, stroke: Int? = null): GradientDrawable = GradientDrawable().apply {
        setColor(fill)
        cornerRadius = dp(ctx, radiusDp).toFloat()
        if (stroke != null) setStroke(dp(ctx, 1), stroke)
    }

    fun ripple(ctx: Context, content: GradientDrawable?, radiusDp: Int): RippleDrawable {
        val mask = rounded(ctx, 0xFFFFFFFF.toInt(), radiusDp)
        val tint = (color(ctx, R.color.text) and 0x00FFFFFF) or 0x1F000000
        return RippleDrawable(ColorStateList.valueOf(tint), content, mask)
    }

    /** Type roles, in sp so system font scaling applies. */
    fun text(ctx: Context, role: String, s: CharSequence = ""): TextView = TextView(ctx).apply {
        text = s
        val (size, weight, colorId) = when (role) {
            "title" -> Triple(22f, Typeface.create(Typeface.DEFAULT, 500, false), R.color.text)
            "heading" -> Triple(14f, Typeface.create(Typeface.DEFAULT, 500, false), R.color.text_2)
            "label" -> Triple(15f, Typeface.create(Typeface.DEFAULT, 500, false), R.color.text)
            "meta" -> Triple(13f, Typeface.DEFAULT, R.color.text_2)
            else -> Triple(16f, Typeface.DEFAULT, R.color.text)
        }
        setTextSize(TypedValue.COMPLEX_UNIT_SP, size)
        typeface = weight
        setTextColor(color(ctx, colorId))
    }

    /** Filled pill: the one primary action on a screen. */
    fun primary(ctx: Context, label: String): TextView = text(ctx, "label", label).apply {
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 16f)
        setTextColor(color(ctx, R.color.on_accent))
        gravity = Gravity.CENTER
        minHeight = dp(ctx, 52)
        background = ripple(ctx, rounded(ctx, color(ctx, R.color.accent), 26), 26)
        isClickable = true
        isFocusable = true
    }

    /** Low-emphasis text button with a 48dp target. */
    fun textButton(ctx: Context, label: String): TextView = text(ctx, "label", label).apply {
        setTextColor(color(ctx, R.color.accent))
        gravity = Gravity.CENTER
        minHeight = dp(ctx, 48)
        val p = dp(ctx, 12)
        setPadding(p, 0, p, 0)
        background = ripple(ctx, null, 24)
        isClickable = true
        isFocusable = true
    }

    /** Toggle chip; selection shown by fill and accent text. */
    fun chip(ctx: Context, label: String, onClick: (TextView) -> Unit): TextView = text(ctx, "label", label).apply {
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f)
        gravity = Gravity.CENTER
        minHeight = dp(ctx, 40)
        val p = dp(ctx, 14)
        setPadding(p, 0, p, 0)
        isClickable = true
        isFocusable = true
        setOnClickListener { onClick(this) }
        refreshChip(this)
    }

    fun refreshChip(v: TextView) {
        val ctx = v.context
        v.background = ripple(
            ctx,
            if (v.isSelected) rounded(ctx, color(ctx, R.color.surface_2), 20, color(ctx, R.color.accent))
            else rounded(ctx, 0, 20, color(ctx, R.color.outline)),
            20,
        )
        v.setTextColor(color(ctx, if (v.isSelected) R.color.accent else R.color.text_2))
    }

    fun row(ctx: Context, vararg views: View, gapDp: Int = 8): LinearLayout = LinearLayout(ctx).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        views.forEachIndexed { i, v ->
            addView(v, LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT).apply {
                if (i > 0) marginStart = dp(ctx, gapDp)
            })
        }
    }

    /** Pad `v` by the system bars and keyboard (edge-to-edge on Android 15+). */
    fun applyInsets(v: View, extraDp: Int = 0) {
        val e = dp(v.context, extraDp)
        v.setOnApplyWindowInsetsListener { view, insets ->
            if (Build.VERSION.SDK_INT >= 30) {
                val b = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.ime() or WindowInsets.Type.displayCutout())
                view.setPadding(b.left + e, b.top + e, b.right + e, b.bottom + e)
            } else {
                @Suppress("DEPRECATION")
                view.setPadding(insets.systemWindowInsetLeft + e, insets.systemWindowInsetTop + e, insets.systemWindowInsetRight + e, insets.systemWindowInsetBottom + e)
            }
            insets
        }
    }
}

/**
 * The signature detail: each queue row's bottom hairline is its progress rule.
 * Accent for progress, error colour on failure, plain outline otherwise.
 */
class ProgressRule(ctx: Context) : View(ctx) {
    var fraction: Float? = null
        set(v) { field = v; invalidate() }
    var failed = false
        set(v) { field = v; invalidate() }
    private val track = Paint().apply { color = ctx.getColor(R.color.outline) }
    private val fill = Paint()

    override fun onDraw(canvas: Canvas) {
        canvas.drawRect(0f, 0f, width.toFloat(), height.toFloat(), track)
        val f = if (failed) 1f else fraction ?: return
        fill.color = context.getColor(if (failed) R.color.error else R.color.accent)
        val w = width * f.coerceIn(0f, 1f)
        if (layoutDirection == LAYOUT_DIRECTION_RTL) canvas.drawRect(width - w, 0f, width.toFloat(), height.toFloat(), fill)
        else canvas.drawRect(0f, 0f, w, height.toFloat(), fill)
    }
}
