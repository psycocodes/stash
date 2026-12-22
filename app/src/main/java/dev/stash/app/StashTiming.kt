package dev.stash.app

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.net.Uri
import android.os.Bundle
import android.text.Editable
import android.text.InputType
import android.text.TextUtils
import android.text.TextWatcher
import android.view.Gravity
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import java.time.Instant
import java.time.LocalTime
import java.time.ZoneId
import java.time.ZonedDateTime
import java.util.Locale
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToLong

private const val MAX_TIMING_SECONDS = 7L * 24 * 3600

/** Choices for ending a live recording. */
internal enum class StopPreset(
    val rowLabel: String,
    val customizeValue: String,
    val buttonDetail: String?,
) {
    NONE("When I stop it", "When I stop it", null),
    MIN_30("After 30 minutes", "After 30 minutes", "30 min"),
    HOUR_1("After 1 hour", "After 1 hour", "1 hour"),
    HOUR_2("After 2 hours", "After 2 hours", "2 hours"),
    AT_23("At 23:00", "At 23:00", "23:00");

    fun toEngineTiming(nowEpochSec: Long, zone: ZoneId = ZoneId.systemDefault()): Pair<Long?, Long?> = when (this) {
        NONE -> null to null
        MIN_30 -> 1800L to null
        HOUR_1 -> 3600L to null
        HOUR_2 -> 7200L to null
        AT_23 -> null to nextTwentyThreeEpochSeconds(nowEpochSec, zone)
    }

    companion object {
        fun fromSettings(settings: ShareSettings): StopPreset = when {
            settings.stopAfter == 1800L -> MIN_30
            settings.stopAfter == 3600L -> HOUR_1
            settings.stopAfter == 7200L -> HOUR_2
            settings.stopAt != null -> AT_23
            else -> NONE
        }
    }
}

/** The next local 23:00 strictly after [nowEpochSec]. */
internal fun nextTwentyThreeEpochSeconds(nowEpochSec: Long, zone: ZoneId = ZoneId.systemDefault()): Long {
    val now = ZonedDateTime.ofInstant(Instant.ofEpochSecond(nowEpochSec), zone)
    val today = now.toLocalDate().atTime(LocalTime.of(23, 0)).atZone(zone)
    val target = if (today.isAfter(now)) today else now.toLocalDate().plusDays(1).atTime(LocalTime.of(23, 0)).atZone(zone)
    return target.toEpochSecond()
}

/** Parses `90`, `1:30`, or `1:02:03` into seconds, or null if invalid. */
internal fun parseTimingSeconds(raw: String): Double? {
    val s = raw.trim()
    if (s.isEmpty() || s.startsWith('-')) return null
    val parts = s.split(':')
    val seconds = when (parts.size) {
        1 -> {
            if (!parts[0].all(Char::isDigit)) return null
            parts[0].toLongOrNull() ?: return null
        }
        2 -> {
            val m = parts[0].takeIf { it.isNotEmpty() && it.all(Char::isDigit) }?.toLongOrNull() ?: return null
            val sec = parts[1].takeIf { it.isNotEmpty() && it.all(Char::isDigit) }?.toLongOrNull() ?: return null
            if (sec >= 60) return null
            m * 60 + sec
        }
        3 -> {
            val h = parts[0].takeIf { it.isNotEmpty() && it.all(Char::isDigit) }?.toLongOrNull() ?: return null
            val m = parts[1].takeIf { it.isNotEmpty() && it.all(Char::isDigit) }?.toLongOrNull() ?: return null
            val sec = parts[2].takeIf { it.isNotEmpty() && it.all(Char::isDigit) }?.toLongOrNull() ?: return null
            if (m >= 60 || sec >= 60) return null
            h * 3600 + m * 60 + sec
        }
        else -> return null
    }
    if (seconds < 0 || seconds > MAX_TIMING_SECONDS) return null
    return seconds.toDouble()
}

internal fun formatTimingClock(seconds: Long): String {
    val s = seconds.coerceAtLeast(0L)
    return if (s >= 3600) String.format(Locale.ROOT, "%d:%02d:%02d", s / 3600, s / 60 % 60, s % 60)
    else String.format(Locale.ROOT, "%d:%02d", s / 60, s % 60)
}

internal fun canChoosePart(
    kind: ShareKind,
    isGif: Boolean,
    mediaKind: ShareMediaKind?,
    fixed: Boolean,
    duration: Long?,
): Boolean = kind == ShareKind.VIDEO &&
    !isGif &&
    !fixed &&
    (mediaKind == ShareMediaKind.VIDEO || mediaKind == ShareMediaKind.AUDIO) &&
    duration != null &&
    duration > 0L

internal fun canChoosePart(data: ShareSnapshot): Boolean {
    val first = data.rows.firstOrNull() ?: return false
    return canChoosePart(
        kind = data.kind,
        isGif = data.isGif,
        mediaKind = first.mediaKind,
        fixed = first.fixed,
        duration = data.duration,
    )
}

/** True when [start]/[end] pick a proper sub-range of a video with known [duration]. */
internal fun isPartActive(start: Double?, end: Double?, duration: Long?): Boolean {
    val s = (start ?: 0.0).coerceAtLeast(0.0)
    if (duration == null || duration <= 0L) return s > 0.0 || end != null
    val d = duration.toDouble()
    val e = (end ?: d).coerceAtMost(d)
    return s > 0.0 || e < d
}

/** Formats a chosen part as `12:30–18:05`, or null when the whole video is selected. */
internal fun formatPartRange(start: Double?, end: Double?, duration: Long?): String? {
    if (!isPartActive(start, end, duration)) return null
    val s = (start ?: 0.0).coerceAtLeast(0.0).roundToLong()
    val e = (end ?: duration?.toDouble())?.coerceAtLeast(0.0)?.roundToLong() ?: return "${formatTimingClock(s)}–"
    val clampedE = if (duration != null && duration > 0L) min(e, duration) else e
    return "${formatTimingClock(s)}\u2013${formatTimingClock(clampedE)}"
}

internal fun partSummaryText(start: Double?, end: Double?, duration: Long?): String {
    if (duration == null || duration <= 0L) return "The whole video will be saved"
    if (!isPartActive(start, end, duration)) return "The whole video will be saved"
    val s = (start ?: 0.0).coerceIn(0.0, duration.toDouble()).roundToLong()
    val e = (end ?: duration.toDouble()).coerceIn(0.0, duration.toDouble()).roundToLong()
    val kept = (e - s).coerceAtLeast(0L)
    return "${formatTimingClock(kept)} of ${formatTimingClock(duration)} will be saved"
}

internal fun estimatePartBytes(fullBytes: Long?, start: Double?, end: Double?, duration: Long?): Long? {
    if (fullBytes == null || fullBytes < 0L) return null
    if (!isPartActive(start, end, duration)) return fullBytes
    if (duration == null || duration <= 0L) return fullBytes
    val d = duration.toDouble()
    val s = (start ?: 0.0).coerceIn(0.0, d)
    val e = (end ?: d).coerceIn(s, d)
    val frac = ((e - s) / d).coerceIn(0.0, 1.0)
    return (fullBytes * frac).roundToLong().coerceAtLeast(1L)
}

internal fun isYouTubeUrl(url: String?, host: String?): Boolean {
    val h = (host?.takeIf(String::isNotBlank) ?: url?.let { runCatching { java.net.URI(it).host }.getOrNull() })
        ?.lowercase(Locale.ROOT)
        ?.removePrefix("www.")
        ?.removePrefix("m.")
        ?: return false
    return h == "youtube.com" || h.endsWith(".youtube.com") || h == "youtu.be"
}

internal fun youtubeUrlAt(url: String, startSeconds: Double?): String {
    val s = startSeconds?.roundToLong()?.takeIf { it > 0L } ?: return url
    val parsed = runCatching { Uri.parse(url) }.getOrNull() ?: return url
    val builder = parsed.buildUpon().clearQuery()
    for (name in parsed.queryParameterNames) {
        if (name != "t" && name != "start") {
            parsed.getQueryParameters(name).forEach { value ->
                builder.appendQueryParameter(name, value)
            }
        }
    }
    builder.appendQueryParameter("t", s.toString())
    return builder.build().toString()
}

/** Dual-handle timeline scrubber with 48 dp focusable handles for touch, keyboard, and TalkBack. */
internal class StashRangeBar(
    ctx: Context,
    private val durationSeconds: Long,
    private val onChange: (start: Long, end: Long) -> Unit,
) : FrameLayout(ctx) {
    private val handleSize = ctx.dp(48)
    private val visualRadius = ctx.dp(9).toFloat()
    private val trackHeight = ctx.dp(4).toFloat()
    private val trackBg = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = ctx.getColor(R.color.outline) }
    private val trackActive = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = ctx.getColor(R.color.accent) }
    private val handlePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = ctx.getColor(R.color.accent) }
    private val handleRing = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = ctx.getColor(R.color.bg)
        style = Paint.Style.STROKE
        strokeWidth = ctx.dp(2).toFloat()
    }
    private val focusRing = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = 0x66F2F2F0
        style = Paint.Style.STROKE
        strokeWidth = ctx.dp(2).toFloat()
    }

    private var startSec = 0L
    private var endSec = durationSeconds.coerceAtLeast(1L)
    private val stepSeconds = max(1L, durationSeconds / 60L).coerceAtMost(30L)
    private var draggingStart: Boolean? = null

    private val startHandle = HandleView(ctx, isStart = true)
    private val endHandle = HandleView(ctx, isStart = false)

    init {
        setWillNotDraw(false)
        clipChildren = false
        clipToPadding = false
        minimumHeight = handleSize
        addView(startHandle, LayoutParams(handleSize, handleSize))
        addView(endHandle, LayoutParams(handleSize, handleSize))
    }

    fun setRange(start: Long, end: Long) {
        val d = durationSeconds.coerceAtLeast(1L)
        val ns = start.coerceIn(0L, d - 1L)
        val ne = end.coerceIn(ns + 1L, d)
        if (ns == startSec && ne == endSec) return
        startSec = ns
        endSec = ne
        positionHandles()
        startHandle.updateA11y()
        endHandle.updateA11y()
        invalidate()
    }

    private fun trackLeft(): Float = handleSize / 2f
    private fun trackRight(): Float = (width - handleSize / 2f).coerceAtLeast(trackLeft() + 1f)
    private fun xFor(sec: Long): Float {
        val d = durationSeconds.coerceAtLeast(1L).toFloat()
        val frac = (sec.toFloat() / d).coerceIn(0f, 1f)
        return trackLeft() + (trackRight() - trackLeft()) * frac
    }

    private fun secFor(x: Float): Long {
        val span = (trackRight() - trackLeft()).coerceAtLeast(1f)
        val frac = ((x - trackLeft()) / span).coerceIn(0f, 1f)
        return (frac * durationSeconds.coerceAtLeast(1L)).roundToLong()
    }

    private fun positionHandles() {
        if (width <= 0) return
        val sx = xFor(startSec)
        val ex = xFor(endSec)
        startHandle.x = sx - handleSize / 2f
        startHandle.y = (height - handleSize) / 2f
        endHandle.x = ex - handleSize / 2f
        endHandle.y = (height - handleSize) / 2f
    }

    override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
        super.onLayout(changed, left, top, right, bottom)
        positionHandles()
    }

    override fun onDraw(canvas: Canvas) {
        val cy = height / 2f
        val left = trackLeft()
        val right = trackRight()
        val r = trackHeight / 2f
        canvas.drawRoundRect(left, cy - r, right, cy + r, r, r, trackBg)
        val sx = xFor(startSec)
        val ex = xFor(endSec)
        canvas.drawRoundRect(sx, cy - r, ex, cy + r, r, r, trackActive)
    }

    override fun onTouchEvent(event: MotionEvent): Boolean {
        val x = event.x
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                parent?.requestDisallowInterceptTouchEvent(true)
                val ds = abs(x - xFor(startSec))
                val de = abs(x - xFor(endSec))
                draggingStart = if (ds <= de) {
                    if (ds == de && x > xFor(endSec)) false else true
                } else {
                    false
                }
                applyTouch(x)
                return true
            }
            MotionEvent.ACTION_MOVE -> {
                applyTouch(x)
                return true
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                draggingStart = null
                parent?.requestDisallowInterceptTouchEvent(false)
                return true
            }
        }
        return super.onTouchEvent(event)
    }

    private fun applyTouch(x: Float) {
        val isStart = draggingStart ?: return
        val sec = secFor(x)
        if (isStart) {
            val next = sec.coerceIn(0L, (endSec - 1L).coerceAtLeast(0L))
            if (next != startSec) {
                startSec = next
                positionHandles()
                startHandle.updateA11y()
                invalidate()
                onChange(startSec, endSec)
            }
        } else {
            val next = sec.coerceIn((startSec + 1L).coerceAtMost(durationSeconds), durationSeconds)
            if (next != endSec) {
                endSec = next
                positionHandles()
                endHandle.updateA11y()
                invalidate()
                onChange(startSec, endSec)
            }
        }
    }

    private fun nudge(isStart: Boolean, delta: Long) {
        val d = durationSeconds.coerceAtLeast(1L)
        if (isStart) {
            val next = (startSec + delta).coerceIn(0L, (endSec - 1L).coerceAtLeast(0L))
            if (next != startSec) {
                startSec = next
                positionHandles()
                startHandle.updateA11y()
                invalidate()
                onChange(startSec, endSec)
            }
        } else {
            val next = (endSec + delta).coerceIn((startSec + 1L).coerceAtMost(d), d)
            if (next != endSec) {
                endSec = next
                positionHandles()
                endHandle.updateA11y()
                invalidate()
                onChange(startSec, endSec)
            }
        }
    }

    private inner class HandleView(ctx: Context, private val isStart: Boolean) : View(ctx) {
        init {
            isFocusable = true
            isFocusableInTouchMode = false
            updateA11y()
            setOnFocusChangeListener { _, _ -> invalidate() }
            setOnKeyListener { _, keyCode, event ->
                if (event.action != KeyEvent.ACTION_DOWN) return@setOnKeyListener false
                when (keyCode) {
                    KeyEvent.KEYCODE_DPAD_LEFT, KeyEvent.KEYCODE_MINUS -> {
                        nudge(isStart, -stepSeconds)
                        true
                    }
                    KeyEvent.KEYCODE_DPAD_RIGHT, KeyEvent.KEYCODE_PLUS, KeyEvent.KEYCODE_EQUALS -> {
                        nudge(isStart, stepSeconds)
                        true
                    }
                    else -> false
                }
            }
        }

        fun updateA11y() {
            val value = if (isStart) startSec else endSec
            val role = if (isStart) "Start time" else "End time"
            contentDescription = "$role, ${formatTimingClock(value)}"
        }

        override fun onDraw(canvas: Canvas) {
            val cx = width / 2f
            val cy = height / 2f
            if (isFocused) {
                canvas.drawCircle(cx, cy, visualRadius + context.dp(5), focusRing)
            }
            canvas.drawCircle(cx, cy, visualRadius, handlePaint)
            canvas.drawCircle(cx, cy, visualRadius + context.dp(1), handleRing)
        }

        override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
            super.onInitializeAccessibilityNodeInfo(info)
            info.className = "android.widget.SeekBar"
            info.isScrollable = true
            info.rangeInfo = AccessibilityNodeInfo.RangeInfo.obtain(
                AccessibilityNodeInfo.RangeInfo.RANGE_TYPE_INT,
                0f,
                durationSeconds.coerceAtLeast(1L).toFloat(),
                (if (isStart) startSec else endSec).toFloat(),
            )
            info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_FORWARD)
            info.addAction(AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_BACKWARD)
        }

        override fun performAccessibilityAction(action: Int, arguments: Bundle?): Boolean {
            return when (action) {
                AccessibilityNodeInfo.ACTION_SCROLL_FORWARD -> {
                    nudge(isStart, stepSeconds)
                    true
                }
                AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD -> {
                    nudge(isStart, -stepSeconds)
                    true
                }
                else -> super.performAccessibilityAction(action, arguments)
            }
        }
    }
}

/** "Part of the video" screen, sized only to its content. */
internal class StashPartView(
    ctx: Context,
    private val durationSeconds: Long,
    private val showYouTubeLink: Boolean,
    private val compact: Boolean = false,
    private val onRangeChange: (start: Double?, end: Double?) -> Unit,
    private val onFindOnYouTube: (startSeconds: Double?) -> Unit,
    private val onUseWhole: () -> Unit,
) : ScrollView(ctx) {
    private val content = LinearLayout(ctx).apply { orientation = LinearLayout.VERTICAL }
    private val cover = ImageView(ctx).apply {
        scaleType = ImageView.ScaleType.CENTER_CROP
        background = Ui.rounded(ctx, 0xFF26262A.toInt(), 10)
        clipToOutline = true
    }
    private val titleText = stashText(ctx, "", 14, weight = 500).apply {
        maxLines = 1
        ellipsize = TextUtils.TruncateAt.END
    }
    private val metaText = stashText(ctx, "", 12, R.color.muted).apply {
        maxLines = 1
        ellipsize = TextUtils.TruncateAt.END
    }
    private val previewCard = LinearLayout(ctx).apply {
        gravity = Gravity.CENTER_VERTICAL
        background = Ui.rounded(ctx, ctx.getColor(R.color.surface), 16)
        setPadding(ctx.dp(6), ctx.dp(6), ctx.dp(12), ctx.dp(6))
        minimumHeight = ctx.dp(if (compact) 54 else 64)
        addView(cover, LinearLayout.LayoutParams(ctx.dp(if (compact) 68 else 80), ctx.dp(if (compact) 40 else 48)))
        addView(LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            addView(titleText)
            addView(metaText, LinearLayout.LayoutParams(-1, -2).apply { topMargin = ctx.dp(3) })
        }, LinearLayout.LayoutParams(0, -2, 1f).apply { marginStart = ctx.dp(12) })
    }

    private val startInput = makeTimeInput(ctx, "Start time")
    private val endInput = makeTimeInput(ctx, "End time")
    private val rangeBar = StashRangeBar(ctx, durationSeconds) { s, e ->
        syncingFromBar = true
        setFieldText(startInput, formatTimingClock(s))
        setFieldText(endInput, formatTimingClock(e))
        syncingFromBar = false
        emitRange(s.toDouble(), e.toDouble())
    }
    private val summaryText = stashText(ctx, "", 13, R.color.text_2).apply {
        accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
    }
    private val errorText = stashText(ctx, "", 12, R.color.error).apply {
        visibility = GONE
        accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
    }

    private var syncingFromBar = false
    private var syncingFromBind = false
    private var currentStart: Double? = null
    private var currentEnd: Double? = null

    init {
        isVerticalScrollBarEnabled = false
        addView(content)
        val side = ctx.dp(16)
        if (!compact) {
            content.addView(previewCard, LayoutParams(-1, -2).apply {
                setMargins(side, 0, side, ctx.dp(4))
            })
        }
        content.addView(stashLabel(ctx, "From and to"), LayoutParams(-1, -2).apply {
            setMargins(ctx.dp(20), ctx.dp(if (compact) 6 else 14), ctx.dp(20), ctx.dp(6))
        })

        val fieldsBox = LinearLayout(ctx).apply {
            orientation = LinearLayout.HORIZONTAL
            background = Ui.rounded(ctx, ctx.getColor(R.color.bg), 18, ctx.getColor(R.color.outline))
            clipToOutline = true
            addView(fieldColumn(ctx, "Start", startInput), LinearLayout.LayoutParams(0, -2, 1f))
            addView(View(ctx).apply { setBackgroundColor(ctx.getColor(R.color.outline)) }, LinearLayout.LayoutParams(ctx.dp(1), -1))
            addView(fieldColumn(ctx, "End", endInput), LinearLayout.LayoutParams(0, -2, 1f))
        }
        content.addView(fieldsBox, LayoutParams(-1, -2).apply {
            setMargins(side, 0, side, ctx.dp(if (compact) 4 else 8))
        })
        content.addView(errorText, LayoutParams(-1, -2).apply {
            setMargins(ctx.dp(20), 0, ctx.dp(20), ctx.dp(4))
        })
        content.addView(rangeBar, LayoutParams(-1, ctx.dp(48)).apply {
            setMargins(ctx.dp(4), 0, ctx.dp(4), 0)
        })
        val endsRow = LinearLayout(ctx).apply {
            orientation = LinearLayout.HORIZONTAL
            addView(stashText(ctx, "0:00", 12, R.color.muted, mono = true), LinearLayout.LayoutParams(0, -2, 1f))
            addView(stashText(ctx, formatTimingClock(durationSeconds), 12, R.color.muted, mono = true), LinearLayout.LayoutParams(-2, -2))
        }
        content.addView(endsRow, LayoutParams(-1, -2).apply {
            setMargins(ctx.dp(20), 0, ctx.dp(20), ctx.dp(if (compact) 6 else 10))
        })
        content.addView(summaryText, LayoutParams(-1, -2).apply {
            setMargins(ctx.dp(20), 0, ctx.dp(20), ctx.dp(if (compact) 8 else 14))
        })

        val actionsCard = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            clipToOutline = true
            background = Ui.rounded(ctx, ctx.getColor(R.color.bg), 18, ctx.getColor(R.color.outline))
            if (showYouTubeLink) {
                addView(actionRow(ctx, "Find the time on YouTube", external = true) {
                    onFindOnYouTube(currentStart)
                }, LayoutParams(-1, ctx.dp(50)))
                addView(View(ctx).apply { setBackgroundColor(ctx.getColor(R.color.outline)) }, LayoutParams(-1, ctx.dp(1)))
            }
            addView(actionRow(ctx, "Use the whole video", external = false) {
                onUseWhole()
            }, LayoutParams(-1, ctx.dp(50)))
        }
        content.addView(actionsCard, LayoutParams(-1, -2).apply {
            setMargins(side, 0, side, ctx.dp(if (compact) 4 else 8))
        })

        val watcher = object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) = Unit
            override fun afterTextChanged(s: Editable?) {
                if (syncingFromBar || syncingFromBind) return
                applyTypedTimes()
            }
        }
        startInput.addTextChangedListener(watcher)
        endInput.addTextChangedListener(watcher)
    }

    fun bind(title: String, meta: String, bitmap: Bitmap?, start: Double?, end: Double?) {
        titleText.text = title
        metaText.text = meta
        cover.setImageBitmap(bitmap)
        currentStart = start
        currentEnd = end
        val sSec = (start ?: 0.0).coerceIn(0.0, durationSeconds.toDouble()).roundToLong()
        val eSec = (end ?: durationSeconds.toDouble()).coerceIn(0.0, durationSeconds.toDouble()).roundToLong()
        rangeBar.setRange(sSec, eSec)
        if (!startInput.hasFocus() && !endInput.hasFocus()) {
            syncingFromBind = true
            setFieldText(startInput, formatTimingClock(sSec))
            setFieldText(endInput, formatTimingClock(eSec))
            syncingFromBind = false
            errorText.visibility = GONE
        }
        summaryText.text = partSummaryText(start, end, durationSeconds)
    }

    private fun applyTypedTimes() {
        val rawS = startInput.text.toString()
        val rawE = endInput.text.toString()
        val s = parseTimingSeconds(rawS)
        val e = parseTimingSeconds(rawE)
        val d = durationSeconds.toDouble()
        val problem = when {
            s == null || e == null -> "Type times as 90, 1:30 or 1:02:03"
            s >= d -> "Start must be before ${formatTimingClock(durationSeconds)}"
            e > d -> "End cannot pass ${formatTimingClock(durationSeconds)}"
            e - s < 1.0 -> "End must come after start"
            else -> null
        }
        if (problem != null) {
            errorText.text = problem
            errorText.visibility = VISIBLE
            return
        }
        errorText.visibility = GONE
        val validS = s!!
        val validE = e!!
        rangeBar.setRange(validS.roundToLong(), validE.roundToLong())
        emitRange(validS, validE)
    }

    private fun emitRange(s: Double, e: Double) {
        val d = durationSeconds.toDouble()
        val outStart = s.takeIf { it > 0.0 }
        val outEnd = e.takeIf { it < d }
        currentStart = outStart
        currentEnd = outEnd
        summaryText.text = partSummaryText(outStart, outEnd, durationSeconds)
        onRangeChange(outStart, outEnd)
    }

    private fun setFieldText(field: EditText, value: String) {
        if (field.text.toString() != value) {
            field.setText(value)
            field.setSelection(value.length)
        }
    }

    private fun makeTimeInput(ctx: Context, label: String): EditText = EditText(ctx).apply {
        contentDescription = label
        inputType = InputType.TYPE_CLASS_DATETIME or InputType.TYPE_DATETIME_VARIATION_TIME
        imeOptions = EditorInfo.IME_FLAG_NO_EXTRACT_UI or EditorInfo.IME_ACTION_DONE
        setSingleLine(true)
        background = null
        setPadding(0, ctx.dp(4), 0, ctx.dp(4))
        minimumHeight = ctx.dp(36)
        textSize = if (compact) 18f else 20f
        typeface = Ui.font(ctx, 500, mono = true)
        setTextColor(ctx.getColor(R.color.text))
        setHintTextColor(ctx.getColor(R.color.muted))
        includeFontPadding = false
    }

    private fun fieldColumn(ctx: Context, label: String, input: EditText): LinearLayout = LinearLayout(ctx).apply {
        orientation = LinearLayout.VERTICAL
        minimumHeight = ctx.dp(if (compact) 56 else 68)
        gravity = Gravity.CENTER_VERTICAL
        setPadding(ctx.dp(14), ctx.dp(6), ctx.dp(14), ctx.dp(6))
        isClickable = true
        setOnClickListener { input.requestFocus() }
        addView(stashLabel(ctx, label))
        addView(input, LayoutParams(-1, -2))
    }

    private fun actionRow(ctx: Context, label: String, external: Boolean, onClick: () -> Unit): LinearLayout = LinearLayout(ctx).apply {
        gravity = Gravity.CENTER_VERTICAL
        setPadding(ctx.dp(14), 0, ctx.dp(14), 0)
        background = Ui.ripple(ctx, null, 0)
        isFocusable = true
        contentDescription = label
        addView(stashText(ctx, label, 15, R.color.text), LinearLayout.LayoutParams(0, -2, 1f))
        if (external) {
            addView(stashText(ctx, "\u2197", 15, R.color.text_2), LinearLayout.LayoutParams(-2, -2).apply {
                marginStart = ctx.dp(8)
            })
        }
        setOnClickListener { onClick() }
    }
}

/** "Stop after" screen for live streams, sized only to its content. */
internal class StashStopAfterView(
    ctx: Context,
    private val compact: Boolean = false,
    private val onSelect: (StopPreset) -> Unit,
) : ScrollView(ctx) {
    private val content = LinearLayout(ctx).apply { orientation = LinearLayout.VERTICAL }
    private val listBox = LinearLayout(ctx).apply {
        orientation = LinearLayout.VERTICAL
        clipToOutline = true
        background = Ui.rounded(ctx, ctx.getColor(R.color.bg), 18, ctx.getColor(R.color.outline))
    }
    private val rows = mutableMapOf<StopPreset, Pair<LinearLayout, TextView>>()

    init {
        isVerticalScrollBarEnabled = false
        addView(content)
        val side = ctx.dp(16)
        content.addView(stashLabel(ctx, "Stop recording"), LayoutParams(-1, -2).apply {
            setMargins(ctx.dp(20), ctx.dp(if (compact) 4 else 8), ctx.dp(20), ctx.dp(6))
        })
        StopPreset.entries.forEachIndexed { index, preset ->
            if (index > 0) {
                listBox.addView(View(ctx).apply { setBackgroundColor(ctx.getColor(R.color.outline)) }, LayoutParams(-1, ctx.dp(1)))
            }
            val check = stashText(ctx, "\u2713", 16, R.color.text, weight = 600).apply {
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
                visibility = INVISIBLE
            }
            val row = object : LinearLayout(ctx) {
                override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
                    super.onInitializeAccessibilityNodeInfo(info)
                    info.className = "android.widget.RadioButton"
                    info.isCheckable = true
                    info.isChecked = check.visibility == VISIBLE
                }
            }.apply {
                gravity = Gravity.CENTER_VERTICAL
                minimumHeight = ctx.dp(50)
                setPadding(ctx.dp(14), ctx.dp(6), ctx.dp(14), ctx.dp(6))
                background = Ui.ripple(ctx, null, 0)
                isFocusable = true
                contentDescription = preset.rowLabel
                addView(stashText(ctx, preset.rowLabel, 15, R.color.text), LinearLayout.LayoutParams(0, -2, 1f))
                addView(check, LinearLayout.LayoutParams(-2, -2).apply { marginStart = ctx.dp(10) })
                setOnClickListener { onSelect(preset) }
            }
            rows[preset] = row to check
            listBox.addView(row, LayoutParams(-1, -2))
        }
        content.addView(listBox, LayoutParams(-1, -2).apply {
            setMargins(side, 0, side, ctx.dp(if (compact) 8 else 12))
        })
        content.addView(
            stashText(ctx, "You can stop it any time from the notification. What was recorded is kept.", 13, R.color.muted),
            LayoutParams(-1, -2).apply {
                setMargins(ctx.dp(20), 0, ctx.dp(20), ctx.dp(if (compact) 4 else 8))
            },
        )
    }

    fun bind(selected: StopPreset) {
        rows.forEach { (preset, pair) ->
            val on = preset == selected
            pair.second.visibility = if (on) VISIBLE else INVISIBLE
        }
    }
}
