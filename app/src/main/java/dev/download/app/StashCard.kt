package dev.download.app

import android.animation.ValueAnimator
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapShader
import android.graphics.BlendMode
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Shader
import android.os.SystemClock
import android.text.SpannableString
import android.text.Spanned
import android.text.TextUtils
import android.text.style.ForegroundColorSpan
import android.text.style.RelativeSizeSpan
import android.text.style.TypefaceSpan
import android.view.Gravity
import android.view.View
import android.view.animation.PathInterpolator
import android.widget.FrameLayout
import android.widget.LinearLayout
import java.util.Locale
import kotlin.math.hypot

/** The same silhouette and measured body for loading, clips, collections, files and streams. */
class StashCard(context: Context) : FrameLayout(context) {
    private val surface = context.getColor(R.color.surface)
    private val pictureHeight = Ui.dp(context, 200)
    private val flapOffset = pictureHeight - Ui.dp(context, 50)
    private val inset = Ui.dp(context, 16)
    private val ready = ReadyLayer()
    private val skeleton = SkeletonLayer()
    private var revealed = false
    private var fileSize = false
    private var dissolve: ValueAnimator? = null
    private var reducedFade: Runnable? = null

    init {
        background = Ui.rounded(context, surface, 24)
        clipToOutline = true
        addView(skeleton, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
        addView(ready, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT))
        ready.visibility = INVISIBLE
        skeleton.importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
    }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val spec = if (MeasureSpec.getMode(widthMeasureSpec) == MeasureSpec.EXACTLY) widthMeasureSpec else {
            val available = if (MeasureSpec.getMode(widthMeasureSpec) == MeasureSpec.UNSPECIFIED) Int.MAX_VALUE
                else MeasureSpec.getSize(widthMeasureSpec)
            MeasureSpec.makeMeasureSpec(minOf(Ui.dp(context, 328), available), MeasureSpec.EXACTLY)
        }
        super.onMeasure(spec, heightMeasureSpec)
    }

    fun reveal(
        source: String,
        meta: String,
        title: String,
        label: String,
        number: String,
        image: Bitmap?,
        live: Boolean = false,
        file: Boolean = false,
        links: Boolean = false,
        animate: Boolean = true,
    ) {
        val animateOpening = !revealed && animate
        revealed = true
        fileSize = file
        ready.bind(source, meta, title, label, live, image, file, links)
        updateNumber(number)
        ready.visibility = VISIBLE
        if (!animateOpening) {
            settle()
        } else if (ValueAnimator.areAnimatorsEnabled()) {
            playOpening()
        } else {
            fadeWithoutMotion()
        }
    }

    fun updateNumber(number: String) {
        val unit = if (fileSize) number.lastIndexOf(' ') else -1
        ready.number.text = if (unit > 0) SpannableString(number).apply {
            setSpan(RelativeSizeSpan(14f / 30f), unit + 1, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            setSpan(TypefaceSpan(Ui.font(context, 500)), unit + 1, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            setSpan(ForegroundColorSpan(0xc7ffffff.toInt()), unit + 1, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
        } else number
        ready.stat.visibility = if (number.isBlank()) GONE else VISIBLE
    }

    fun updateThumbnail(bitmap: Bitmap) {
        if (revealed) ready.picture.setBitmap(bitmap)
    }

    private fun playOpening() {
        ready.maskProgress = 0f
        ready.stat.alpha = 0f
        ready.stat.translationY = Ui.dp(context, 4).toFloat()
        skeleton.animate().alpha(0f).setDuration(200).withEndAction { skeleton.visibility = INVISIBLE }.start()
        dissolve = ValueAnimator.ofFloat(0f, 1f).apply {
            duration = 560
            interpolator = PathInterpolator(0.4f, 0f, 0.2f, 1f)
            addUpdateListener { ready.maskProgress = it.animatedValue as Float }
            start()
        }
        ready.stat.animate().alpha(1f).translationY(0f).setStartDelay(380).setDuration(240)
            .setInterpolator(PathInterpolator(0.25f, 0.1f, 0.25f, 1f)).start()
    }

    private fun fadeWithoutMotion() {
        ready.alpha = 0f
        val start = SystemClock.uptimeMillis()
        reducedFade = object : Runnable {
            override fun run() {
                val fraction = ((SystemClock.uptimeMillis() - start) / 200f).coerceAtMost(1f)
                skeleton.alpha = 1f - fraction
                ready.alpha = fraction
                if (fraction < 1f) postOnAnimation(this) else settle()
            }
        }.also { postOnAnimation(it) }
    }

    private fun settle() {
        dissolve?.cancel()
        dissolve = null
        reducedFade?.let { removeCallbacks(it) }
        reducedFade = null
        skeleton.animate().cancel()
        skeleton.visibility = INVISIBLE
        ready.stat.animate().cancel()
        ready.stat.alpha = 1f
        ready.stat.translationY = 0f
        ready.maskProgress = 1f
        ready.alpha = 1f
    }

    override fun onDetachedFromWindow() {
        if (revealed) settle()
        super.onDetachedFromWindow()
    }

    private inner class ReadyLayer : FrameLayout(this@StashCard.context) {
        val picture = FrostedField(context)
        private val source = Ui.text(context, "label").apply {
            typeface = Ui.font(context, 600)
            setSingleLine()
            ellipsize = TextUtils.TruncateAt.END
            compoundDrawablePadding = Ui.dp(context, 8)
            minHeight = Ui.sp(context, 21).toInt()
            gravity = Gravity.CENTER_VERTICAL
        }
        private val meta = Ui.text(context, "meta").apply {
            setSingleLine()
            ellipsize = TextUtils.TruncateAt.END
            minHeight = Ui.sp(context, 18).toInt()
            gravity = Gravity.CENTER_VERTICAL
        }
        private val title = Ui.text(context, "heading").apply {
            textSize = 19f
            letterSpacing = -0.01f
            setLines(2)
            ellipsize = TextUtils.TruncateAt.END
            setLineHeight(Ui.sp(context, 23.75).toInt())
            minHeight = Ui.sp(context, 47.5).toInt()
        }
        private val label = Ui.text(context, "mono").apply {
            setTextColor(0xb3ffffff.toInt())
            letterSpacing = 0.08f
            maxLines = 1
        }
        val number = Ui.text(context, "heading").apply {
            textSize = 30f
            setTextColor(Color.WHITE)
            setSingleLine()
            ellipsize = TextUtils.TruncateAt.END
            fontFeatureSettings = "'tnum'"
            setShadowLayer(Ui.dp(context, 10).toFloat(), 0f, 1f, 0x55000000)
        }
        val stat = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.END
            addView(label, LinearLayout.LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT).apply {
                bottomMargin = Ui.dp(context, 2)
            })
            addView(number)
        }
        private val body = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(inset, Ui.dp(context, 12), inset, inset)
            addView(source, LinearLayout.LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT))
            addView(meta, LinearLayout.LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT).apply {
                topMargin = Ui.dp(context, 2)
            })
            addView(title, LinearLayout.LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT).apply {
                topMargin = Ui.dp(context, 8)
            })
        }
        private val flap = FlapLayer { inset + maxOf(source.width, meta.width) + Ui.dp(context, 60) }
        private val mask by lazy { DotMask(context) }
        var maskProgress = 1f
            set(value) {
                field = value
                invalidate()
            }

        init {
            addView(picture, LayoutParams(LayoutParams.MATCH_PARENT, pictureHeight))
            addView(flap, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
            addView(body, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT).apply { topMargin = flapOffset })
            addView(stat, LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT, Gravity.TOP or Gravity.RIGHT).apply {
                topMargin = Ui.dp(context, 14)
                rightMargin = inset
                leftMargin = inset
            })
        }

        override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
            val textLimit = (MeasureSpec.getSize(widthMeasureSpec) - Ui.dp(context, 100)).coerceAtLeast(inset)
            if (source.maxWidth != textLimit) source.maxWidth = textLimit
            if (meta.maxWidth != textLimit) meta.maxWidth = textLimit
            super.onMeasure(widthMeasureSpec, heightMeasureSpec)
        }

        fun bind(sourceName: String, detail: String, name: String, key: String, live: Boolean, image: Bitmap?, file: Boolean, links: Boolean) {
            source.text = sourceName
            meta.text = detail
            title.text = name
            label.text = key.uppercase(Locale.ROOT)
            label.visibility = if (file || key.isBlank()) GONE else VISIBLE
            val hint = "$sourceName $detail".lowercase(Locale.ROOT)
            val icon = when {
                live -> R.drawable.ic_source_radio
                links || file -> R.drawable.ic_source_link
                "youtube" in hint || "youtu.be" in hint -> R.drawable.ic_source_youtube
                "instagram" in hint -> R.drawable.ic_source_instagram
                else -> R.drawable.ic_source_link
            }
            source.setCompoundDrawablesRelativeWithIntrinsicBounds(icon, 0, 0, 0)
            val liveDot = if (live) Ui.rounded(context, context.getColor(R.color.error), 5).apply {
                val size = Ui.dp(context, 9)
                setBounds(0, 0, size, size)
            } else null
            number.setCompoundDrawables(liveDot, null, null, null)
            number.compoundDrawablePadding = Ui.dp(context, 5)
            picture.setField(name.ifBlank { sourceName }, live, image)
            flap.invalidate()
        }

        override fun dispatchDraw(canvas: Canvas) {
            if (maskProgress == 1f) {
                super.dispatchDraw(canvas)
                return
            }
            if (maskProgress <= 0f) return
            val layer = canvas.saveLayer(0f, 0f, width.toFloat(), height.toFloat(), null)
            super.dispatchDraw(canvas)
            mask.apply(canvas, width, height, maskProgress)
            canvas.restoreToCount(layer)
        }
    }

    private inner class SkeletonLayer : FrameLayout(this@StashCard.context) {
        private val placeholders = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = 0xff262626.toInt() }

        init {
            addView(FrostedField(context, skeleton = true), LayoutParams(LayoutParams.MATCH_PARENT, pictureHeight))
            addView(FlapLayer { Ui.dp(context, 180) }, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
        }

        override fun dispatchDraw(canvas: Canvas) {
            super.dispatchDraw(canvas)
            val radius = Ui.dp(context, 6).toFloat()
            fun line(top: Int, length: Int, lineHeight: Int) {
                val left = inset.toFloat()
                val y = (flapOffset + Ui.dp(context, top)).toFloat()
                val right = minOf(left + Ui.dp(context, length), width - left)
                canvas.drawRoundRect(left, y, right, y + Ui.dp(context, lineHeight), radius, radius, placeholders)
            }
            line(12, 120, 14)
            line(34, 84, 10)
            line(60, 270, 16)
            line(84, 190, 16)
        }
    }

    private inner class FlapLayer(private val tabWidth: () -> Int) : View(this@StashCard.context) {
        private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = surface }
        private val path = Path()

        override fun onDraw(canvas: Canvas) {
            val w = width.toFloat()
            val top = flapOffset.toFloat()
            fun d(dp: Int) = Ui.dp(context, dp).toFloat()
            val x2 = tabWidth().toFloat().coerceIn(0f, (w - d(40)).coerceAtLeast(0f))
            val x1 = (x2 - d(46)).coerceAtLeast(d(18))
            path.rewind()
            path.moveTo(0f, height.toFloat())
            path.lineTo(0f, top + d(18))
            path.quadTo(0f, top, d(18), top)
            path.lineTo(x1, top)
            path.cubicTo(x1 + d(28), top, x2 - d(28), top + d(26), x2, top + d(26))
            path.lineTo(w - d(20), top + d(26))
            path.quadTo(w, top + d(26), w, top + d(46))
            path.lineTo(w, height.toFloat())
            path.close()
            canvas.drawPath(path, paint)
        }
    }

    /** Reuses one 48px alpha tile in an 8dp grid while the radius grows over the live view. */
    private class DotMask(context: Context) {
        private val size = 48
        private val pitch = Ui.dp(context, 8).toFloat()
        private val tile = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888)
        private val tileCanvas = Canvas(tile)
        private val circle = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.WHITE }
        private val paint = Paint(Paint.FILTER_BITMAP_FLAG).apply {
            shader = BitmapShader(tile, Shader.TileMode.REPEAT, Shader.TileMode.REPEAT).apply {
                setLocalMatrix(Matrix().apply { setScale(pitch / size, pitch / size) })
            }
            blendMode = BlendMode.DST_IN
        }

        fun apply(canvas: Canvas, width: Int, height: Int, progress: Float) {
            // Draw neighbour centres as soon as circles cross the edge to avoid seams in the tile.
            tile.eraseColor(Color.TRANSPARENT)
            val half = size / 2f
            val radius = hypot(half, half) * progress
            tileCanvas.drawCircle(half, half, radius, circle)
            if (radius > half) {
                for (y in -1..1) for (x in -1..1) {
                    if (x != 0 || y != 0) tileCanvas.drawCircle(half + x * size, half + y * size, radius, circle)
                }
            }
            canvas.drawRect(0f, 0f, width.toFloat(), height.toFloat(), paint)
        }
    }
}
