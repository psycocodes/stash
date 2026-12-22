package dev.stash.app

import android.animation.ValueAnimator
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BlendMode
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Outline
import android.graphics.Paint
import android.graphics.Path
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
import android.view.ViewOutlineProvider
import android.view.animation.LinearInterpolator
import android.widget.FrameLayout
import android.widget.LinearLayout
import java.util.Locale
import kotlin.math.roundToInt
import kotlin.math.roundToLong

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
                ready.invalidateOutline()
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
    private var skeletonShown = false
    private var fileSize = false
    private var targetNumber = ""
    private var partRange: String? = null
    private var statTickActive = false
    private var dissolve: ValueAnimator? = null
    private var reducedFade: Runnable? = null
    private val pendingOpeningCallbacks = mutableListOf<Runnable>()

    init {
        setWillNotDraw(false)
        clipChildren = false
        clipToPadding = false
        ready.outlineProvider = object : ViewOutlineProvider() {
            override fun getOutline(view: View, outline: Outline) {
                if (view.width > 0 && view.height > 0) {
                    outline.setRoundRect(0, 0, view.width, view.height, Ui.dp(context, cardCornerRadiusDp()).toFloat())
                }
            }
        }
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
        skeletonShown = false
        fileSize = false
        targetNumber = ""
        partRange = null
        ready.visibility = INVISIBLE
        ready.alpha = 1f
        skeleton.visibility = VISIBLE
        skeleton.alpha = 1f
        skeleton.setContentFade(1f)
        skeleton.setTextFade(1f)
        skeleton.setStatAlpha(1f)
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
        val animateOpening = !revealed && animate && skeletonShown
        revealed = true
        fileSize = file
        targetNumber = number
        ready.bind(source, meta, title, label, live, image, file, links)
        updateNumber(number)
        ready.visibility = VISIBLE
        if (!animateOpening) {
            settle()
        } else if (!AppSettings.reducedMotion(context)) {
            playOpening(number)
        } else {
            fadeWithoutMotion()
        }
    }

    fun updateNumber(number: String, keyLabel: String? = null) {
        if (keyLabel != null) {
            ready.setKeyLabel(keyLabel, fileSize)
        }
        val changed = number != targetNumber
        targetNumber = number
        if (statTickActive && !changed) return
        if (statTickActive && changed) {
            cancelOpeningCallbacks()
            statTickActive = false
        }
        applyRenderedNumber(number)
    }

    fun updatePartRange(range: String?) {
        if (partRange == range) return
        partRange = range
        if (revealed && !statTickActive) applyRenderedNumber(targetNumber)
    }

    private fun applyRenderedNumber(number: String) {
        val range = partRange?.takeIf { !fileSize && number.isNotBlank() }
        ready.setStat(number, range, fileSize)
        ready.stat.visibility = if (number.isBlank()) GONE else VISIBLE
    }

    fun updateThumbnail(bitmap: Bitmap) {
        if (revealed) ready.picture.setBitmap(bitmap)
    }

    fun setLoadingInfo(headline: String, detail: String, statLabel: String = "", statNumber: String = "") {
        skeleton.bind(headline, detail, statLabel, statNumber)
    }

    private fun cancelOpeningCallbacks() {
        pendingOpeningCallbacks.forEach { removeCallbacks(it) }
        pendingOpeningCallbacks.clear()
    }

    private fun cancelOpeningAnimators() {
        dissolve?.cancel()
        dissolve = null
        reducedFade?.let { removeCallbacks(it) }
        reducedFade = null
        cancelOpeningCallbacks()
        statTickActive = false
        skeleton.animate().cancel()
        skeleton.cancelTextFade()
        skeleton.cancelStatFade()
        ready.animate().cancel()
        ready.flap.animate().cancel()
        ready.source.animate().cancel()
        ready.meta.animate().cancel()
        ready.title.animate().cancel()
        ready.cancelStatFade()
    }

    private fun playOpening(finalNumber: String) {
        cancelOpeningAnimators()
        val risePx = Ui.dp(context, 8).toFloat()
        val wipeDuration = 480L
        val textDelay = (wipeDuration * 0.55f).roundToLong()
        val titleDelay = textDelay + 50L
        val textDuration = 220L

        ready.alpha = 1f
        ready.maskProgress = 0f
        ready.flap.alpha = 0f
        ready.source.alpha = 0f
        ready.source.translationY = risePx
        ready.meta.alpha = 0f
        ready.meta.translationY = risePx
        ready.title.alpha = 0f
        ready.title.translationY = risePx
        ready.setStatRevealAlpha(0f)
        ready.stat.translationY = 0f

        skeleton.visibility = VISIBLE
        skeleton.alpha = 1f
        skeleton.setTextFade(1f)
        skeleton.setStatAlpha(1f)

        dissolve = ValueAnimator.ofFloat(0f, 1f).apply {
            duration = wipeDuration
            interpolator = LinearInterpolator()
            addUpdateListener { ready.maskProgress = it.animatedValue as Float }
            start()
        }

        skeleton.fadeTextOut(startDelay = textDelay, duration = textDuration)
        ready.flap.animate().alpha(1f).setStartDelay(textDelay).setDuration(textDuration).setInterpolator(stashEase).start()
        ready.source.animate().alpha(1f).translationY(0f).setStartDelay(textDelay).setDuration(textDuration).setInterpolator(stashEase).start()
        ready.meta.animate().alpha(1f).translationY(0f).setStartDelay(textDelay).setDuration(textDuration).setInterpolator(stashEase).start()
        ready.title.animate().alpha(1f).translationY(0f).setStartDelay(titleDelay).setDuration(textDuration).setInterpolator(stashEase).start()

        val picW = (ready.picture.width.takeIf { it > 0 } ?: width.takeIf { it > 0 } ?: baseWidth).toFloat()
        val picH = (ready.picture.height.takeIf { it > 0 } ?: pictureHeight).toFloat()
        val statTargetX = (picW - inset - (ready.stat.width.takeIf { it > 0 } ?: Ui.dp(context, 48)) / 2f).coerceIn(0f, picW)
        val statTargetY = (Ui.dp(context, 14) + (ready.stat.height.takeIf { it > 0 } ?: Ui.dp(context, 36)) / 2f).coerceIn(0f, picH)
        val reachDelay = wipeReachDelayMs(picW, picH, statTargetX, statTargetY, wipeDuration)

        val steps = statRevealSteps(finalNumber)
        var settleAt = maxOf(wipeDuration, titleDelay + textDuration)
        if (finalNumber.isNotBlank()) {
            if (steps.size > 1) {
                statTickActive = true
                applyRenderedNumber(steps.first())
                val tickStart = Runnable {
                    skeleton.fadeStatOut(80L)
                    ready.fadeStatIn(80L)
                }
                pendingOpeningCallbacks += tickStart
                postDelayed(tickStart, reachDelay)
                steps.forEachIndexed { index, value ->
                    val stepDelay = reachDelay + index * 60L
                    val stepRun = Runnable {
                        applyRenderedNumber(value)
                        if (index == steps.lastIndex) {
                            statTickActive = false
                        }
                    }
                    pendingOpeningCallbacks += stepRun
                    postDelayed(stepRun, stepDelay)
                }
                settleAt = maxOf(settleAt, reachDelay + (steps.size - 1) * 60L)
            } else {
                val statShow = Runnable {
                    skeleton.fadeStatOut(120L)
                    ready.fadeStatIn(150L)
                }
                pendingOpeningCallbacks += statShow
                postDelayed(statShow, reachDelay)
                settleAt = maxOf(settleAt, reachDelay + 150L)
            }
        }
        val finishRun = Runnable { settle() }
        pendingOpeningCallbacks += finishRun
        postDelayed(finishRun, settleAt + 16L)
    }

    private fun fadeWithoutMotion() {
        cancelOpeningAnimators()
        ready.maskProgress = 1f
        ready.flap.alpha = 1f
        ready.source.alpha = 1f
        ready.source.translationY = 0f
        ready.meta.alpha = 1f
        ready.meta.translationY = 0f
        ready.title.alpha = 1f
        ready.title.translationY = 0f
        ready.setStatRevealAlpha(1f)
        ready.stat.translationY = 0f
        applyRenderedNumber(targetNumber)
        ready.alpha = 0f
        skeleton.visibility = VISIBLE
        skeleton.alpha = 1f
        val start = SystemClock.uptimeMillis()
        reducedFade = object : Runnable {
            override fun run() {
                val fraction = ((SystemClock.uptimeMillis() - start) / 150f).coerceAtMost(1f)
                skeleton.alpha = 1f - fraction
                ready.alpha = fraction
                if (fraction < 1f) postOnAnimation(this) else settle()
            }
        }.also { postOnAnimation(it) }
    }

    private fun settle() {
        cancelOpeningAnimators()
        skeleton.visibility = INVISIBLE
        skeleton.setTextFade(1f)
        skeleton.setStatAlpha(1f)
        ready.flap.alpha = 1f
        ready.source.alpha = 1f
        ready.source.translationY = 0f
        ready.meta.alpha = 1f
        ready.meta.translationY = 0f
        ready.title.alpha = 1f
        ready.title.translationY = 0f
        ready.setStatRevealAlpha(1f)
        ready.stat.translationY = 0f
        applyRenderedNumber(targetNumber)
        ready.maskProgress = 1f
        ready.alpha = 1f
    }

    override fun onDetachedFromWindow() {
        if (revealed) settle()
        super.onDetachedFromWindow()
    }

    private inner class ReadyLayer : FrameLayout(this@StashCard.context) {
        val picture = FrostedField(context)
        val source = Ui.text(context, "label").apply {
            typeface = Ui.font(context, 600)
            setSingleLine()
            ellipsize = TextUtils.TruncateAt.END
            compoundDrawablePadding = Ui.dp(context, 8)
            minHeight = Ui.sp(context, 21).toInt()
            gravity = Gravity.CENTER_VERTICAL
        }
        val meta = Ui.text(context, "meta").apply {
            setSingleLine()
            ellipsize = TextUtils.TruncateAt.END
            minHeight = Ui.sp(context, 18).toInt()
            gravity = Gravity.CENTER_VERTICAL
        }
        val title = Ui.text(context, "heading").apply {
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
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }
        val number = Ui.text(context, "heading").apply {
            textSize = 30f
            setTextColor(Color.WHITE)
            maxLines = 1
            ellipsize = null
            fontFeatureSettings = "'tnum'"
            setShadowLayer(Ui.dp(context, 10).toFloat(), 0f, 1f, 0x55000000)
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }
        private val subNumber = Ui.text(context, "mono").apply {
            textSize = 12f
            setTextColor(0xb3ffffff.toInt())
            maxLines = 1
            ellipsize = null
            fontFeatureSettings = "'tnum'"
            setShadowLayer(Ui.dp(context, 8).toFloat(), 0f, 1f, 0x55000000)
            visibility = GONE
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }
        private var keyLabelText = ""
        val stat = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.END
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_YES
            addView(label, LinearLayout.LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT).apply {
                bottomMargin = Ui.dp(context, 2)
            })
            addView(number, LinearLayout.LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT))
            addView(subNumber, LinearLayout.LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT).apply {
                topMargin = Ui.dp(context, 1)
            })
        }
        private val body = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            clipChildren = false
            clipToPadding = false
            setPadding(inset, Ui.dp(context, 12), inset, inset)
            addView(source, LinearLayout.LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT))
            addView(meta, LinearLayout.LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT).apply {
                topMargin = Ui.dp(context, 2)
            })
            addView(title, LinearLayout.LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT).apply {
                topMargin = Ui.dp(context, 8)
            })
        }
        val flap = FlapLayer { inset + maxOf(source.width, meta.width) + Ui.dp(context, 60) }
        private val mask by lazy { DotMask(context) }
        private var contentFade = 1f
        private var statRevealAlpha = 1f
        private var statFadeAnimator: ValueAnimator? = null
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
            contentFade = alpha.coerceIn(0f, 1f)
            body.alpha = contentFade
            stat.alpha = contentFade * statRevealAlpha
        }

        fun setStatRevealAlpha(alpha: Float) {
            statRevealAlpha = alpha.coerceIn(0f, 1f)
            stat.alpha = contentFade * statRevealAlpha
        }

        fun fadeStatIn(duration: Long) {
            cancelStatFade()
            val start = statRevealAlpha
            statFadeAnimator = ValueAnimator.ofFloat(start, 1f).apply {
                this.duration = duration
                interpolator = stashEase
                addUpdateListener { setStatRevealAlpha(it.animatedValue as Float) }
                start()
            }
        }

        fun cancelStatFade() {
            statFadeAnimator?.cancel()
            statFadeAnimator = null
        }

        fun setKeyLabel(key: String, file: Boolean) {
            keyLabelText = key
            label.text = key.uppercase(Locale.ROOT)
            label.visibility = if (file || key.isBlank()) GONE else VISIBLE
        }

        fun setStat(fullValue: String, range: String?, file: Boolean) {
            val unit = if (file) fullValue.lastIndexOf(' ') else -1
            if (range != null) {
                label.text = "PART"
                label.visibility = VISIBLE
                number.text = range
                subNumber.text = "of $fullValue"
                subNumber.visibility = VISIBLE
                stat.contentDescription = "Part $range of $fullValue"
            } else {
                label.text = keyLabelText.uppercase(Locale.ROOT)
                label.visibility = if (file || keyLabelText.isBlank()) GONE else VISIBLE
                number.text = if (unit > 0) SpannableString(fullValue).apply {
                    setSpan(RelativeSizeSpan(14f / 30f), unit + 1, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                    setSpan(TypefaceSpan(Ui.font(context, 500)), unit + 1, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                    setSpan(ForegroundColorSpan(0xc7ffffff.toInt()), unit + 1, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                } else fullValue
                subNumber.visibility = GONE
                stat.contentDescription = listOf(keyLabelText, fullValue).filter { it.isNotBlank() }.joinToString(" ").ifBlank { null }
            }
            if (width > 0) fitNumber(width)
            requestLayout()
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
            subNumber.textSize = if (compactLandscape) 11f else 12f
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
            val padH = if (compactLandscape) Ui.dp(context, 14) else inset
            val baseSp = if (compactLandscape) 25f else 30f
            val maxWidth = (cardW - 2 * padH).coerceAtLeast(Ui.dp(context, 96)).toFloat()
            number.setTextSize(TypedValue.COMPLEX_UNIT_SP, baseSp)
            val drawableWidth = number.compoundDrawables.firstOrNull()?.bounds?.width()?.let {
                it + number.compoundDrawablePadding
            } ?: 0
            val desired = Layout.getDesiredWidth(content, number.paint) + drawableWidth
            if (desired > maxWidth && desired > 0f) {
                val scaled = (baseSp * (maxWidth / desired)).coerceIn(13f, baseSp)
                number.setTextSize(TypedValue.COMPLEX_UNIT_SP, scaled)
            }
        }

        fun bind(sourceName: String, detail: String, name: String, key: String, live: Boolean, image: Bitmap?, file: Boolean, links: Boolean) {
            source.text = sourceName
            meta.text = detail
            title.text = name
            keyLabelText = key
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

        override fun drawChild(canvas: Canvas, child: View, drawingTime: Long): Boolean {
            if (child === picture && maskProgress < 1f) {
                if (maskProgress <= 0f) return false
                val pw = child.width
                val ph = child.height
                if (pw <= 0 || ph <= 0) return false
                val layer = canvas.saveLayer(0f, 0f, pw.toFloat(), ph.toFloat(), null)
                // Picture area only: the wipe skips the tab, so dots never land on the text the skeleton fades out.
                canvas.clipOutPath(flap.shape())
                val drawn = super.drawChild(canvas, child, drawingTime)
                mask.apply(canvas, pw, ph, maskProgress)
                canvas.restoreToCount(layer)
                return drawn
            }
            return super.drawChild(canvas, child, drawingTime)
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
        val stat = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.END
            visibility = GONE
            addView(statLabelView, LinearLayout.LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT).apply {
                bottomMargin = Ui.dp(context, 2)
            })
            addView(statNumberView, LinearLayout.LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT))
        }
        private var hasTextInfo = false
        private var contentFade = 1f
        private var textFade = 1f
        private var statAlpha = 1f
        private var textFadeAnimator: ValueAnimator? = null
        private var statFadeAnimator: ValueAnimator? = null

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
            contentFade = alpha.coerceIn(0f, 1f)
            applyTextAlpha()
            stat.alpha = contentFade * statAlpha
        }

        fun setTextFade(alpha: Float) {
            textFade = alpha.coerceIn(0f, 1f)
            applyTextAlpha()
        }

        fun setStatAlpha(alpha: Float) {
            statAlpha = alpha.coerceIn(0f, 1f)
            stat.alpha = contentFade * statAlpha
        }

        fun fadeStatOut(duration: Long) {
            cancelStatFade()
            val start = statAlpha
            statFadeAnimator = ValueAnimator.ofFloat(start, 0f).apply {
                this.duration = duration
                interpolator = stashEase
                addUpdateListener { setStatAlpha(it.animatedValue as Float) }
                start()
            }
        }

        fun cancelStatFade() {
            statFadeAnimator?.cancel()
            statFadeAnimator = null
        }

        fun fadeTextOut(startDelay: Long, duration: Long) {
            cancelTextFade()
            textFadeAnimator = ValueAnimator.ofFloat(1f, 0f).apply {
                this.startDelay = startDelay
                this.duration = duration
                interpolator = stashEase
                addUpdateListener { setTextFade(it.animatedValue as Float) }
                start()
            }
        }

        fun cancelTextFade() {
            textFadeAnimator?.cancel()
            textFadeAnimator = null
        }

        private fun applyTextAlpha() {
            val combined = contentFade * textFade
            body.alpha = combined
            placeholders.alpha = (combined * 255f).roundToInt().coerceIn(0, 255)
            invalidate()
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
            if (visibility == VISIBLE && alpha > 0f && width > 0 && height > 0) {
                skeletonShown = true
            }
            super.dispatchDraw(canvas)
            if (!hasTextInfo && placeholders.alpha > 0) {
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

        /** Rebuilds the tab silhouette for the current size; the picture clip reads it too. */
        fun shape(): Path {
            val w = width.toFloat()
            path.rewind()
            if (w <= 0f) return path
            val top = flapOffset.toFloat()
            val maxX2 = (w - d40).coerceAtLeast(0f)
            val minX2 = d64.coerceAtMost(maxX2)
            val x2 = tabWidth().toFloat().coerceIn(minX2, maxX2)
            val x1 = (x2 - d46).coerceAtLeast(d18)
            path.moveTo(0f, height.toFloat())
            path.lineTo(0f, top + d18)
            path.quadTo(0f, top, d18, top)
            path.lineTo(x1, top)
            path.cubicTo(x1 + d28, top, x2 - d28, top + d26, x2, top + d26)
            path.lineTo(w - d20, top + d26)
            path.quadTo(w, top + d26, w, top + d46)
            path.lineTo(w, height.toFloat())
            path.close()
            return path
        }

        override fun onDraw(canvas: Canvas) {
            if (width <= 0) return
            canvas.drawPath(shape(), paint)
        }
    }

    /** Diagonal ~7dp halftone bloom mask from top-left to bottom-right over the picture area. */
    private class DotMask(context: Context) {
        private val cell = Ui.dp(context, 7).toFloat()
        private val circle = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.WHITE }
        private val dstIn = Paint().apply { blendMode = BlendMode.DST_IN }

        fun apply(canvas: Canvas, width: Int, height: Int, progress: Float) {
            if (width <= 0 || height <= 0 || progress <= 0f) return
            val w = width.toFloat()
            val h = height.toFloat()
            val denom = w + h
            if (denom <= 0f) return
            val maskLayer = canvas.saveLayer(0f, 0f, w, h, dstIn)
            val halfCell = cell * 0.5f
            var cy = halfCell
            while (cy - halfCell < h) {
                var cx = halfCell
                while (cx - halfCell < w) {
                    val u = ((cx + cy) / denom).coerceIn(0f, 1f)
                    val radius = halftoneHoleRadius(cell, progress, u)
                    if (radius > 0f) canvas.drawCircle(cx, cy, radius, circle)
                    cx += cell
                }
                cy += cell
            }
            canvas.restoreToCount(maskLayer)
        }
    }
}

internal fun easeOutBack(t: Float, c: Float = 1.7f): Float {
    if (t <= 0f) return 0f
    if (t >= 1f) return 1f
    val u = t - 1f
    return 1f + (c + 1f) * u * u * u + c * u * u
}

internal fun halftoneHoleFactor(progress: Float, diagonalU: Float, spread: Float = 0.5f): Float =
    ((progress * (1f + spread) - diagonalU) / spread).coerceIn(0f, 1f)

internal fun halftoneHoleRadius(cellPx: Float, progress: Float, diagonalU: Float): Float {
    val local = halftoneHoleFactor(progress, diagonalU)
    return if (local <= 0f) 0f else 0.78f * cellPx * easeOutBack(local)
}

internal fun wipeReachDelayMs(
    width: Float,
    height: Float,
    targetX: Float,
    targetY: Float,
    durationMs: Long = 480L,
    spread: Float = 0.5f,
): Long {
    val denom = width + height
    if (denom <= 0f) return (durationMs * 0.41f).roundToLong()
    val u = ((targetX + targetY) / denom).coerceIn(0f, 1f)
    val pReach = (u / (1f + spread)).coerceIn(0f, 1f)
    return (pReach * durationMs).roundToLong()
}

internal fun statRevealSteps(finalValue: String): List<String> {
    val trimmed = finalValue.trim()
    if (trimmed.isEmpty()) return listOf(finalValue)
    val colonParts = trimmed.split(':')
    if (colonParts.size == 2 || colonParts.size == 3) {
        val nums = colonParts.map { it.toLongOrNull() }
        if (nums.all { it != null && it >= 0L }) {
            val seconds = if (nums.size == 2) {
                nums[0]!! * 60L + nums[1]!!
            } else {
                nums[0]!! * 3600L + nums[1]!! * 60L + nums[2]!!
            }
            if (seconds <= 1L) return listOf(finalValue)
            val start = (seconds * 0.83).roundToLong().coerceIn(0L, seconds)
            return (0..5).map { i ->
                val frac = i / 5.0
                val eased = 1.0 - (1.0 - frac) * (1.0 - frac)
                val v = (start + (seconds - start) * eased).roundToLong()
                stashDuration(v) ?: finalValue
            }
        }
    }
    val count = trimmed.toLongOrNull()
    if (count != null && count > 1L) {
        val start = maxOf(1L, (count * 0.6).roundToLong()).coerceAtMost(count)
        return (0..5).map { i ->
            val frac = i / 5.0
            val eased = 1.0 - (1.0 - frac) * (1.0 - frac)
            (start + (count - start) * eased).roundToLong().toString()
        }
    }
    return listOf(finalValue)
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
