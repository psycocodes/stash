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
import android.text.Layout
import android.text.SpannableString
import android.text.Spanned
import android.text.TextUtils
import android.text.style.ForegroundColorSpan
import android.text.style.RelativeSizeSpan
import android.text.style.TypefaceSpan
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.animation.PathInterpolator
import android.widget.FrameLayout
import android.widget.LinearLayout
import java.util.Locale
import kotlin.math.hypot
import kotlin.math.roundToInt

/** The same silhouette and measured body for loading, clips, collections, files and streams. */
class StashCard(context: Context) : FrameLayout(context) {
    private val surface = context.getColor(R.color.surface)
    private val outlineColor = context.getColor(R.color.outline)
    private val baseWidth = Ui.dp(context, 328)
    private val basePictureHeight = Ui.dp(context, 200)
    private val minPictureHeight = Ui.dp(context, 60)
    private val flapOverlap = Ui.dp(context, 50)
    private val deckGap = Ui.dp(context, 14)
    private var pictureHeight = basePictureHeight
    private var flapOffset = pictureHeight - flapOverlap
    var maxPictureHeight: Int = Int.MAX_VALUE
        set(value) {
            if (field != value) {
                field = value
                requestLayout()
            }
        }
    var deck: Boolean = false
        set(value) {
            if (field != value) {
                field = value
                setPadding(0, 0, 0, if (value) deckGap else 0)
                requestLayout()
                invalidate()
            }
        }
    var compactLandscape: Boolean = false
        set(value) {
            if (field != value) {
                field = value
                val radius = if (value) 20 else 24
                ready.background = Ui.rounded(context, surface, radius)
                skeleton.background = Ui.rounded(context, surface, radius)
                ready.applyMetrics()
                skeleton.applyMetrics()
                requestLayout()
                invalidate()
            }
        }
    private val inset = Ui.dp(context, 16)
    private val ready = ReadyLayer()
    private val skeleton = SkeletonLayer()
    private val deckFill = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = surface }
    private val deckStroke = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = outlineColor
        style = Paint.Style.STROKE
        strokeWidth = Ui.dp(context, 1).toFloat()
    }
    private val deckRect = android.graphics.RectF()
    private var revealed = false
    private var fileSize = false
    private var dissolve: ValueAnimator? = null
    private var reducedFade: Runnable? = null

    init {
        setWillNotDraw(false)
        clipChildren = false
        clipToPadding = false
        ready.background = Ui.rounded(context, surface, 24)
        ready.clipToOutline = true
        skeleton.background = Ui.rounded(context, surface, 24)
        skeleton.clipToOutline = true
        addView(skeleton, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
        addView(ready, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT))
        ready.visibility = INVISIBLE
        skeleton.importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        if (!deck || width <= 0 || height <= 0) return
        val cardW = width.toFloat()
        val frontH = (height - paddingBottom).toFloat().coerceAtLeast(0f)
        if (frontH <= 0f) return
        val r = Ui.dp(context, if (compactLandscape) 20 else 24).toFloat()
        val layers = listOf(
            Triple(0.90f, Ui.dp(context, 14).toFloat(), 0.40f),
            Triple(0.95f, Ui.dp(context, 7).toFloat(), 0.70f),
        )
        for ((scale, yShift, alphaFrac) in layers) {
            val w = cardW * scale
            val left = (cardW - w) / 2f
            val top = yShift
            val bottom = frontH + yShift
            deckRect.set(left, top, left + w, bottom)
            deckFill.alpha = (255 * alphaFrac).roundToInt()
            deckStroke.alpha = (255 * alphaFrac).roundToInt()
            canvas.drawRoundRect(deckRect, r, r, deckFill)
            canvas.drawRoundRect(deckRect, r, r, deckStroke)
        }
    }

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val spec = if (MeasureSpec.getMode(widthMeasureSpec) == MeasureSpec.EXACTLY) widthMeasureSpec else {
            val available = if (MeasureSpec.getMode(widthMeasureSpec) == MeasureSpec.UNSPECIFIED) Int.MAX_VALUE
                else MeasureSpec.getSize(widthMeasureSpec)
            MeasureSpec.makeMeasureSpec(minOf(baseWidth, available), MeasureSpec.EXACTLY)
        }
        val cardWidth = MeasureSpec.getSize(spec)
        if (cardWidth > 0) {
            val heightMode = MeasureSpec.getMode(heightMeasureSpec)
            val deckPad = if (deck) deckGap else 0
            val newPictureHeight = if (heightMode == MeasureSpec.EXACTLY) {
                val targetTotal = MeasureSpec.getSize(heightMeasureSpec) - deckPad
                val bodyH = if (ready.bodyHeight() > 0) ready.bodyHeight() else Ui.dp(context, 102)
                (targetTotal - (bodyH - flapOverlap)).coerceAtLeast(minPictureHeight)
            } else {
                val scaled = scaleCardPictureHeight(cardWidth, baseWidth, basePictureHeight)
                capCardPictureHeight(scaled, maxPictureHeight.coerceAtLeast(0), minPictureHeight)
            }
            if (newPictureHeight != pictureHeight) {
                pictureHeight = newPictureHeight
                flapOffset = (pictureHeight - flapOverlap).coerceAtLeast(0)
                ready.applyMetrics()
                skeleton.applyMetrics()
            }
        }
        super.onMeasure(spec, heightMeasureSpec)
    }

    fun currentPictureHeight(): Int = pictureHeight
    fun cardBottomDeckOffset(): Int = if (deck) deckGap else 0
    fun cardCornerRadiusDp(): Int = if (compactLandscape) 20 else 24
    fun cardFlapOverlapPx(): Int = flapOverlap

    fun setContentFade(alpha: Float) {
        val a = alpha.coerceIn(0f, 1f)
        ready.setContentFade(a)
        skeleton.setContentFade(a)
    }

    fun nonPictureHeight(): Int {
        val bodyH = if (ready.bodyHeight() > 0) ready.bodyHeight() else Ui.dp(context, 102)
        return (bodyH - flapOverlap).coerceAtLeast(Ui.dp(context, 48)) + (if (deck) deckGap else 0)
    }

    fun reset() {
        settle()
        revealed = false
        fileSize = false
        ready.visibility = INVISIBLE
        ready.alpha = 1f
        skeleton.visibility = VISIBLE
        skeleton.alpha = 1f
        skeleton.invalidate()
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

    fun updateNumber(number: String, keyLabel: String? = null) {
        if (keyLabel != null) {
            ready.setKeyLabel(keyLabel, fileSize)
        }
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

    fun setLoadingInfo(headline: String, detail: String, statLabel: String = "", statNumber: String = "") {
        skeleton.bind(headline, detail, statLabel, statNumber)
    }

    private fun playOpening() {
        dissolve?.cancel()
        dissolve = null
        reducedFade?.let { removeCallbacks(it) }
        reducedFade = null
        skeleton.animate().cancel()
        ready.stat.animate().cancel()
        ready.alpha = 1f
        ready.maskProgress = 0f
        ready.stat.alpha = 0f
        ready.stat.translationY = Ui.dp(context, 4).toFloat()
        skeleton.visibility = VISIBLE
        skeleton.alpha = 1f
        skeleton.animate().alpha(0f).setStartDelay(80).setDuration(260).setInterpolator(stashEase)
            .withEndAction { skeleton.visibility = INVISIBLE }.start()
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
            maxLines = 2
            ellipsize = TextUtils.TruncateAt.END
            setLineHeight(Ui.sp(context, 23.75).toInt())
        }
        private val label = Ui.text(context, "mono").apply {
            setTextColor(0xb3ffffff.toInt())
            letterSpacing = 0.08f
            maxLines = 1
            ellipsize = null
        }
        val number = Ui.text(context, "heading").apply {
            textSize = 30f
            setTextColor(Color.WHITE)
            maxLines = 1
            ellipsize = null
            fontFeatureSettings = "'tnum'"
            setShadowLayer(Ui.dp(context, 10).toFloat(), 0f, 1f, 0x55000000)
        }
        val stat = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.END
            addView(label, LinearLayout.LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT).apply {
                bottomMargin = Ui.dp(context, 2)
            })
            addView(number, LinearLayout.LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT))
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
            body.addOnLayoutChangeListener { _, _, _, _, _, _, _, _, _ -> flap.invalidate() }
        }

        fun bodyHeight(): Int = body.measuredHeight

        fun setContentFade(alpha: Float) {
            body.alpha = alpha
            stat.alpha = alpha
        }

        fun setKeyLabel(key: String, file: Boolean) {
            label.text = key.uppercase(Locale.ROOT)
            label.visibility = if (file || key.isBlank()) GONE else VISIBLE
        }

        fun applyMetrics() {
            val padH = if (compactLandscape) Ui.dp(context, 14) else inset
            val padB = if (compactLandscape) Ui.dp(context, 12) else inset
            body.setPadding(padH, Ui.dp(context, if (compactLandscape) 10 else 12), padH, padB)
            source.textSize = if (compactLandscape) 14f else 15f
            meta.textSize = if (compactLandscape) 12f else 13f
            title.textSize = if (compactLandscape) 15f else 19f
            val lh = if (compactLandscape) 18.75 else 23.75
            title.setLineHeight(Ui.sp(context, lh).toInt())
            title.minHeight = 0
            picture.layoutParams = (picture.layoutParams as LayoutParams).apply { height = pictureHeight }
            body.layoutParams = (body.layoutParams as LayoutParams).apply { topMargin = flapOffset }
            stat.layoutParams = (stat.layoutParams as LayoutParams).apply {
                topMargin = Ui.dp(context, if (pictureHeight < Ui.dp(context, 120) || compactLandscape) 10 else 14)
                rightMargin = padH
                leftMargin = padH
            }
            flap.invalidate()
        }

        override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
            val cardW = MeasureSpec.getSize(widthMeasureSpec)
            val textLimit = (cardW - Ui.dp(context, if (compactLandscape) 72 else 100)).coerceAtLeast(inset)
            if (source.maxWidth != textLimit) source.maxWidth = textLimit
            if (meta.maxWidth != textLimit) meta.maxWidth = textLimit
            fitNumber(cardW)
            super.onMeasure(widthMeasureSpec, heightMeasureSpec)
        }

        private fun fitNumber(cardW: Int) {
            val content = number.text
            if (content.isNullOrEmpty() || cardW <= 0) return
            val baseSp = if (compactLandscape) 25f else 30f
            val maxWidth = (cardW - 2 * inset).coerceAtLeast(Ui.dp(context, 96)).toFloat()
            number.setTextSize(TypedValue.COMPLEX_UNIT_SP, baseSp)
            val drawableWidth = number.compoundDrawables.firstOrNull()?.bounds?.width()?.let {
                it + number.compoundDrawablePadding
            } ?: 0
            val desired = Layout.getDesiredWidth(content, number.paint) + drawableWidth
            if (desired > maxWidth && desired > 0f) {
                val scaled = (baseSp * (maxWidth / desired)).coerceIn(16f, baseSp)
                number.setTextSize(TypedValue.COMPLEX_UNIT_SP, scaled)
            }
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
        private val field = FrostedField(context, skeleton = true)
        private val flap = FlapLayer { (width * 180f / 328f).roundToInt() }
        private val placeholderRadius = Ui.dp(context, 6).toFloat()
        private val headlineView = Ui.text(context, "heading").apply {
            textSize = 17f
            setTextColor(context.getColor(R.color.muted))
            maxLines = 2
            ellipsize = TextUtils.TruncateAt.END
        }
        private val detailView = Ui.text(context, "meta").apply {
            setTextColor(context.getColor(R.color.muted))
            maxLines = 1
            ellipsize = TextUtils.TruncateAt.END
        }
        private val body = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(inset, Ui.dp(context, 14), inset, inset)
            addView(headlineView, LinearLayout.LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT))
            addView(detailView, LinearLayout.LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT).apply {
                topMargin = Ui.dp(context, 4)
            })
        }
        private val statLabelView = Ui.text(context, "mono").apply {
            setTextColor(0xb3ffffff.toInt())
            letterSpacing = 0.08f
            maxLines = 1
        }
        private val statNumberView = Ui.text(context, "heading").apply {
            textSize = 30f
            setTextColor(Color.WHITE)
            maxLines = 1
            fontFeatureSettings = "'tnum'"
            setShadowLayer(Ui.dp(context, 10).toFloat(), 0f, 1f, 0x55000000)
        }
        private val stat = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.END
            visibility = GONE
            addView(statLabelView, LinearLayout.LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT).apply {
                bottomMargin = Ui.dp(context, 2)
            })
            addView(statNumberView, LinearLayout.LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT))
        }
        private var hasTextInfo = false

        init {
            addView(field, LayoutParams(LayoutParams.MATCH_PARENT, pictureHeight))
            addView(flap, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
            addView(body, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT).apply { topMargin = flapOffset })
            addView(stat, LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT, Gravity.TOP or Gravity.RIGHT).apply {
                topMargin = Ui.dp(context, 14)
                rightMargin = inset
                leftMargin = inset
            })
        }

        fun bind(headline: String, detail: String, statLabel: String, statNumber: String) {
            hasTextInfo = headline.isNotBlank() || detail.isNotBlank()
            headlineView.text = headline
            detailView.text = detail
            detailView.visibility = if (detail.isBlank()) GONE else VISIBLE
            body.visibility = if (hasTextInfo) VISIBLE else GONE
            statLabelView.text = statLabel.uppercase(Locale.ROOT)
            statLabelView.visibility = if (statLabel.isBlank()) GONE else VISIBLE
            statNumberView.text = statNumber
            stat.visibility = if (statNumber.isBlank()) GONE else VISIBLE
            invalidate()
        }

        fun setContentFade(alpha: Float) {
            body.alpha = alpha
            stat.alpha = alpha
        }

        fun applyMetrics() {
            val padH = if (compactLandscape) Ui.dp(context, 14) else inset
            body.setPadding(padH, Ui.dp(context, if (compactLandscape) 10 else 14), padH, padH)
            headlineView.textSize = if (compactLandscape) 14f else 17f
            detailView.textSize = if (compactLandscape) 11.5f else 13f
            field.layoutParams = (field.layoutParams as LayoutParams).apply { height = pictureHeight }
            body.layoutParams = (body.layoutParams as LayoutParams).apply { topMargin = flapOffset }
            stat.layoutParams = (stat.layoutParams as LayoutParams).apply {
                topMargin = Ui.dp(context, if (pictureHeight < Ui.dp(context, 120) || compactLandscape) 10 else 14)
                rightMargin = padH
                leftMargin = padH
            }
            flap.invalidate()
        }

        override fun dispatchDraw(canvas: Canvas) {
            super.dispatchDraw(canvas)
            if (!hasTextInfo) {
                drawLine(canvas, 12, 120, 14)
                drawLine(canvas, 34, 84, 10)
                drawLine(canvas, 60, 270, 16)
                drawLine(canvas, 84, 190, 16)
            }
        }

        private fun drawLine(canvas: Canvas, top: Int, length: Int, lineHeight: Int) {
            val left = inset.toFloat()
            val y = (flapOffset + Ui.dp(context, top)).toFloat()
            val right = minOf(left + Ui.dp(context, length), width - left)
            canvas.drawRoundRect(left, y, right, y + Ui.dp(context, lineHeight), placeholderRadius, placeholderRadius, placeholders)
        }
    }

    private inner class FlapLayer(private val tabWidth: () -> Int) : View(this@StashCard.context) {
        private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = surface }
        private val path = Path()
        private val d18 = Ui.dp(context, 18).toFloat()
        private val d20 = Ui.dp(context, 20).toFloat()
        private val d26 = Ui.dp(context, 26).toFloat()
        private val d28 = Ui.dp(context, 28).toFloat()
        private val d40 = Ui.dp(context, 40).toFloat()
        private val d46 = Ui.dp(context, 46).toFloat()
        private val d64 = Ui.dp(context, 64).toFloat()

        override fun onDraw(canvas: Canvas) {
            val w = width.toFloat()
            if (w <= 0f) return
            val top = flapOffset.toFloat()
            val maxX2 = (w - d40).coerceAtLeast(0f)
            val minX2 = d64.coerceAtMost(maxX2)
            val x2 = tabWidth().toFloat().coerceIn(minX2, maxX2)
            val x1 = (x2 - d46).coerceAtLeast(d18)
            path.rewind()
            path.moveTo(0f, height.toFloat())
            path.lineTo(0f, top + d18)
            path.quadTo(0f, top, d18, top)
            path.lineTo(x1, top)
            path.cubicTo(x1 + d28, top, x2 - d28, top + d26, x2, top + d26)
            path.lineTo(w - d20, top + d26)
            path.quadTo(w, top + d26, w, top + d46)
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

internal fun scaleCardPictureHeight(cardWidth: Int, baseWidth: Int, baseHeight: Int): Int =
    (cardWidth.toDouble() * baseHeight / baseWidth.coerceAtLeast(1)).roundToInt()

internal fun capCardPictureHeight(scaledHeight: Int, maxHeight: Int, minHeight: Int): Int =
    scaledHeight.coerceAtMost(maxOf(maxHeight, minHeight))

internal fun cardBodyHeightForLines(
    titleLines: Int,
    baseNonTitleBodyHeight: Int,
    singleLineHeight: Int,
): Int = baseNonTitleBodyHeight + titleLines.coerceIn(1, 2) * singleLineHeight

internal fun computeCardTotalHeight(
    pictureHeight: Int,
    bodyHeight: Int,
    flapOverlap: Int,
    deckGap: Int,
    isDeck: Boolean,
): Int = pictureHeight + (bodyHeight - flapOverlap).coerceAtLeast(0) + (if (isDeck) deckGap else 0)
