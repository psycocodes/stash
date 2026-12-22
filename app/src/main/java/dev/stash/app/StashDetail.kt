package dev.download.app

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.text.SpannableStringBuilder
import android.text.Spanned
import android.text.TextUtils
import android.text.style.ForegroundColorSpan
import android.text.style.StyleSpan
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.BaseAdapter
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ListView
import android.widget.ScrollView
import android.widget.TextView
import java.text.NumberFormat
import java.util.Locale

internal fun stashSize(bytes: Long?): String? {
    if (bytes == null || bytes < 0) return null
    val (size, unit) = when {
        bytes >= 1_000_000_000 -> bytes / 1_000_000_000.0 to "GB"
        bytes >= 1_000_000 -> bytes / 1_000_000.0 to "MB"
        bytes >= 1_000 -> bytes / 1_000.0 to "KB"
        else -> bytes.toDouble() to "B"
    }
    val number = NumberFormat.getNumberInstance().apply {
        maximumFractionDigits = if (unit == "GB" || size < 10 && unit != "B") 1 else 0
    }.format(size)
    return "$number $unit"
}

internal fun stashDuration(seconds: Long?): String? {
    if (seconds == null || seconds < 0) return null
    return if (seconds >= 3600) String.format(Locale.ROOT, "%d:%02d:%02d", seconds / 3600, seconds / 60 % 60, seconds % 60)
    else String.format(Locale.ROOT, "%d:%02d", seconds / 60, seconds % 60)
}

internal data class StashSection(
    val title: String,
    val settings: List<StashSetting>,
    val toggles: List<StashToggle> = emptyList(),
)

internal class StashDetail(ctx: Context, title: String, back: () -> Unit) : LinearLayout(ctx) {
    val count = stashText(ctx, "", 12, R.color.text_2, 500, true)
    val titleView = stashText(ctx, title, 18, weight = 600).apply {
        maxLines = 1
        ellipsize = TextUtils.TruncateAt.END
        isAccessibilityHeading = true
    }
    val status = stashText(ctx, "", 13, R.color.error).apply {
        visibility = GONE
        maxLines = 3
        ellipsize = TextUtils.TruncateAt.END
        accessibilityLiveRegion = ACCESSIBILITY_LIVE_REGION_POLITE
    }
    val header = LinearLayout(ctx).apply {
        gravity = Gravity.CENTER_VERTICAL
        setPadding(ctx.dp(8), ctx.dp(8), ctx.dp(18), ctx.dp(8))
        addView(FrameLayout(ctx).apply {
            contentDescription = "Back"
            isFocusable = true
            background = Ui.ripple(ctx, null, 22)
            setOnClickListener { back() }
            addView(StashGlyph(ctx, StashGlyph.Kind.BACK, R.color.text), FrameLayout.LayoutParams(ctx.dp(20), ctx.dp(20), Gravity.CENTER))
        }, LayoutParams(ctx.dp(48), ctx.dp(48)))
        addView(titleView, LayoutParams(0, -2, 1f).apply { marginStart = ctx.dp(4); marginEnd = ctx.dp(8) })
        addView(count, LayoutParams(-2, -2))
    }
    val body = LinearLayout(ctx).apply { orientation = VERTICAL }
    val bottomBar = LinearLayout(ctx).apply {
        orientation = VERTICAL
        setBackgroundColor(ctx.getColor(R.color.bg))
        setPadding(0, 0, 0, ctx.dp(80))
        addView(status, LayoutParams(-1, -2).apply { setMargins(ctx.dp(16), ctx.dp(6), ctx.dp(16), 0) })
    }

    init {
        orientation = VERTICAL
        isClickable = true
        addView(header, LayoutParams(-1, -2))
        addView(body, LayoutParams(-1, 0, 1f))
        addView(bottomBar, LayoutParams(-1, -2))
    }
}

internal class StashCustomize(ctx: Context, private val menus: StashMenus) : ScrollView(ctx) {
    val content = LinearLayout(ctx).apply { orientation = LinearLayout.VERTICAL }
    val cover = ImageView(ctx).apply {
        scaleType = ImageView.ScaleType.CENTER_CROP
        background = Ui.rounded(ctx, 0xFF26262A.toInt(), 10)
        clipToOutline = true
    }
    private val titleText = stashText(ctx, "", 14, weight = 500).maxOneLine()
    private val metaText = stashText(ctx, "", 12, R.color.muted).maxOneLine()
    val previewCard = LinearLayout(ctx).apply {
        gravity = Gravity.CENTER_VERTICAL
        background = Ui.rounded(ctx, ctx.getColor(R.color.surface), 16)
        setPadding(ctx.dp(6), ctx.dp(6), ctx.dp(12), ctx.dp(6))
        minimumHeight = ctx.dp(64)
        addView(cover, LinearLayout.LayoutParams(ctx.dp(80), ctx.dp(48)))
        addView(LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            addView(titleText)
            addView(metaText, LinearLayout.LayoutParams(-1, -2).apply { topMargin = ctx.dp(3) })
        }, LinearLayout.LayoutParams(0, -2, 1f).apply { marginStart = ctx.dp(12) })
    }
    val groups = LinearLayout(ctx).apply { orientation = LinearLayout.VERTICAL }

    init {
        isVerticalScrollBarEnabled = false
        addView(content)
        content.addView(previewCard, LayoutParams(-1, -2).apply { setMargins(ctx.dp(16), 0, ctx.dp(16), ctx.dp(4)) })
        content.addView(groups, LayoutParams(-1, -2))
    }

    fun preview(title: String, meta: String, bitmap: Bitmap?) {
        titleText.text = title
        metaText.text = meta
        cover.setImageBitmap(bitmap)
    }

    fun update(sections: List<StashSection>) {
        groups.removeAllViews()
        sections.forEach { section ->
            group(section.title, section.settings, section.toggles)
        }
    }

    private fun group(label: String, settings: List<StashSetting>, toggles: List<StashToggle> = emptyList()) {
        if (settings.isEmpty() && toggles.isEmpty()) return
        val ctx = context
        groups.addView(stashLabel(ctx, label), LayoutParams(-1, -2).apply {
            setMargins(ctx.dp(20), ctx.dp(16), ctx.dp(20), ctx.dp(6))
        })
        val rows = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            clipToOutline = true
            background = Ui.rounded(ctx, ctx.getColor(R.color.bg), 18, ctx.getColor(R.color.outline))
        }
        settings.forEach { setting ->
            val isCustom = setting.value == "Custom"
            rows.addRow(setting.label, setting.enabled) {
                addView(
                    stashText(
                        ctx,
                        setting.value,
                        15,
                        when {
                            isCustom -> R.color.text
                            setting.enabled -> R.color.text_2
                            else -> R.color.muted
                        },
                        weight = if (isCustom) 600 else 400,
                    ).maxOneLine(),
                    LayoutParams(-2, -2).apply { marginStart = ctx.dp(12) },
                )
                if (setting.enabled) {
                    addView(StashGlyph(ctx, StashGlyph.Kind.CHEVRON, R.color.text_2), LayoutParams(ctx.dp(14), ctx.dp(14)).apply { marginStart = ctx.dp(6) })
                    contentDescription = "${setting.label}, ${setting.value}"
                    setOnClickListener {
                        if (setting.open != null) setting.open.invoke() else menus.show(this, setting)
                    }
                }
            }
        }
        toggles.forEach { setting ->
            rows.addRow(setting.label, setting.change != null, setting.detail) {
                val toggle = StashSwitch(ctx, setting)
                addView(toggle, LayoutParams(ctx.dp(44), ctx.dp(48)).apply { marginStart = ctx.dp(10) })
                if (setting.change != null) setOnClickListener { toggle.performClick() }
            }
        }
        groups.addView(rows, LayoutParams(-1, -2).apply {
            setMargins(ctx.dp(16), 0, ctx.dp(16), 0)
        })
    }

    private fun LinearLayout.addRow(label: String, enabled: Boolean, detail: String? = null, rightSide: LinearLayout.() -> Unit) {
        val ctx = context
        if (childCount > 0) addView(View(ctx).apply { setBackgroundColor(ctx.getColor(R.color.outline)) }, LayoutParams(-1, ctx.dp(1)))
        addView(LinearLayout(ctx).apply {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = ctx.dp(50)
            setPadding(ctx.dp(14), ctx.dp(6), ctx.dp(14), ctx.dp(6))
            if (enabled) background = Ui.ripple(ctx, null, 0)
            addView(LinearLayout(ctx).apply {
                orientation = LinearLayout.VERTICAL
                addView(stashText(ctx, label, 15, if (enabled) R.color.text else R.color.muted).apply { maxLines = 2 })
                detail?.let {
                    addView(stashText(ctx, it, 12, R.color.muted), LinearLayout.LayoutParams(-1, -2).apply { topMargin = ctx.dp(3) })
                }
            }, LinearLayout.LayoutParams(0, -2, 1f))
            rightSide()
        }, LayoutParams(-1, -2))
    }
}

internal class StashOneItem(
    ctx: Context,
    private val menus: StashMenus,
    private val onReset: () -> Unit,
) : ScrollView(ctx) {
    private val content = LinearLayout(ctx).apply { orientation = LinearLayout.VERTICAL }
    private val bigImage = ImageView(ctx).apply {
        scaleType = ImageView.ScaleType.CENTER_CROP
        setBackgroundColor(0xFF26262A.toInt())
    }
    private val durationBadge = stashText(ctx, "", 11, R.color.text, 500, mono = true).apply {
        background = Ui.rounded(ctx, 0xAA000000.toInt(), 6)
        setPadding(ctx.dp(6), ctx.dp(2), ctx.dp(6), ctx.dp(2))
        visibility = GONE
    }
    private val imageFrame = FrameLayout(ctx).apply {
        background = Ui.rounded(ctx, 0xFF26262A.toInt(), 14)
        clipToOutline = true
        addView(bigImage, FrameLayout.LayoutParams(-1, -1))
        addView(durationBadge, FrameLayout.LayoutParams(-2, -2, Gravity.BOTTOM or Gravity.END).apply {
            setMargins(0, 0, ctx.dp(8), ctx.dp(8))
        })
    }
    private val rows = LinearLayout(ctx).apply {
        orientation = LinearLayout.VERTICAL
        clipToOutline = true
        background = Ui.rounded(ctx, ctx.getColor(R.color.bg), 18, ctx.getColor(R.color.outline))
    }
    private val resetButton = stashResetButton(ctx, "Use the same as the others") { onReset() }
    private var loadedUrl: String? = null

    init {
        isVerticalScrollBarEnabled = false
        // Content fits on screen, so the default if-content-scrolls mode would never stretch.
        overScrollMode = View.OVER_SCROLL_ALWAYS
        addView(content)
        content.addView(imageFrame, LayoutParams(-1, ctx.dp(150)).apply { setMargins(ctx.dp(16), 0, ctx.dp(16), ctx.dp(14)) })
        content.addView(rows, LayoutParams(-1, -2).apply { setMargins(ctx.dp(16), 0, ctx.dp(16), ctx.dp(12)) })
        content.addView(resetButton, LayoutParams(-1, ctx.dp(48)).apply { setMargins(ctx.dp(16), 0, ctx.dp(16), ctx.dp(12)) })
    }

    fun bind(
        thumbnailUrl: String?,
        fallbackBitmap: Bitmap?,
        duration: Long?,
        settings: List<StashSetting>,
        customized: Boolean,
    ) {
        val dur = stashDuration(duration)
        durationBadge.text = dur.orEmpty()
        durationBadge.visibility = if (dur != null) VISIBLE else GONE
        if (loadedUrl != thumbnailUrl) {
            loadedUrl = thumbnailUrl
            if (thumbnailUrl != null) {
                bigImage.setImageBitmap(null)
                StashThumbnails.load(thumbnailUrl) { bmp ->
                    if (loadedUrl == thumbnailUrl && bmp != null) bigImage.setImageBitmap(bmp)
                }
            } else {
                bigImage.setImageBitmap(fallbackBitmap)
            }
        } else if (thumbnailUrl == null) {
            bigImage.setImageBitmap(fallbackBitmap)
        }
        rows.removeAllViews()
        settings.forEach { setting ->
            if (rows.childCount > 0) rows.addView(View(context).apply { setBackgroundColor(context.getColor(R.color.outline)) }, LayoutParams(-1, context.dp(1)))
            rows.addView(LinearLayout(context).apply {
                gravity = Gravity.CENTER_VERTICAL
                minimumHeight = context.dp(50)
                setPadding(context.dp(14), context.dp(6), context.dp(14), context.dp(6))
                if (setting.enabled) background = Ui.ripple(context, null, 0)
                addView(stashText(context, setting.label, 15, if (setting.enabled) R.color.text else R.color.muted), LinearLayout.LayoutParams(0, -2, 1f))
                addView(stashText(context, setting.value, 15, if (setting.enabled) R.color.text_2 else R.color.muted).maxOneLine(), LinearLayout.LayoutParams(-2, -2).apply { marginStart = context.dp(12) })
                if (setting.enabled) {
                    addView(StashGlyph(context, StashGlyph.Kind.CHEVRON, R.color.text_2), LayoutParams(context.dp(14), context.dp(14)).apply { marginStart = context.dp(6) })
                    setOnClickListener { if (setting.open != null) setting.open.invoke() else menus.show(this, setting) }
                }
            }, LayoutParams(-1, -2))
        }
        resetButton.isEnabled = customized
        resetButton.alpha = if (customized) 1f else 0.45f
    }
}

internal fun stashResetButton(ctx: Context, label: String, onClick: () -> Unit): TextView =
    stashText(ctx, label, 13.5f.toInt(), R.color.text_2, weight = 500).apply {
        textSize = 13.5f
        gravity = Gravity.CENTER
        isFocusable = true
        val bg = GradientDrawable().apply {
            setColor(0)
            cornerRadius = ctx.dp(14).toFloat()
            setStroke(ctx.dp(1), ctx.getColor(R.color.outline), ctx.dp(5).toFloat(), ctx.dp(4).toFloat())
        }
        background = Ui.ripple(ctx, bg, 14)
        setOnClickListener { onClick() }
    }

internal data class StashToggle(val label: String, val checked: Boolean, val detail: String? = null, val change: ((Boolean) -> Unit)? = null)

internal class StashSwitch(ctx: Context, private val setting: StashToggle) : View(ctx) {
    private val brush = Paint(Paint.ANTI_ALIAS_FLAG)

    init {
        isEnabled = setting.change != null
        isFocusable = isEnabled
        contentDescription = setting.label
        if (isEnabled) setOnClickListener { setting.change?.invoke(!setting.checked) }
    }

    override fun onDraw(canvas: Canvas) {
        val centerY = height / 2f
        val radius = context.dp(13).toFloat()
        brush.color = if (setting.checked) context.getColor(R.color.text) else 0xFF3A3A3A.toInt()
        canvas.drawRoundRect(0f, centerY - radius, width.toFloat(), centerY + radius, radius, radius, brush)
        brush.color = when {
            setting.checked -> context.getColor(R.color.on_accent)
            isEnabled -> context.getColor(R.color.text_2)
            else -> context.getColor(R.color.muted)
        }
        val right = setting.checked != (layoutDirection == LAYOUT_DIRECTION_RTL)
        val centerX = if (right) width - radius else radius
        canvas.drawCircle(centerX, centerY, context.dp(10).toFloat(), brush)
    }

    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.className = "android.widget.Switch"
        info.isCheckable = true
        info.isChecked = setting.checked
    }
}

internal class StashChooser(
    ctx: Context,
    private val items: List<ShareItem>,
    hintText: String,
    private val rowMeta: (Int) -> Pair<String, String?>,
    private val choose: (Set<Int>) -> Unit,
    private val openItem: (Int) -> Unit,
) : LinearLayout(ctx) {
    private val available = items.indices.filter { items[it].available }
    private var selected = emptySet<Int>()
    private val chipViews = mutableListOf<Pair<TextView, List<Int>>>()
    private val rows = object : BaseAdapter() {
        override fun getCount() = items.size
        override fun getItem(position: Int) = items[position]
        override fun getItemId(position: Int) = position.toLong()
        override fun hasStableIds() = true
        override fun areAllItemsEnabled() = available.size == items.size
        override fun isEnabled(position: Int) = items[position].available
        override fun getView(position: Int, convertView: View?, parent: ViewGroup): View {
            val row = convertView as? ItemRow ?: ItemRow(context)
            val (normalMeta, customMeta) = rowMeta(position)
            row.bind(
                index = position,
                item = items[position],
                checked = position in selected,
                normalMeta = normalMeta,
                customMeta = customMeta,
                onToggle = {
                    if (items[position].available) {
                        choose(if (position in selected) selected - position else selected + position)
                    }
                },
                onOpen = {
                    if (items[position].available) openItem(position)
                },
            )
            return row
        }
    }

    val list = ListView(ctx).apply {
        divider = null
        dividerHeight = 0
        setSelector(android.R.color.transparent)
        setPadding(ctx.dp(8), 0, ctx.dp(8), 0)
        isVerticalScrollBarEnabled = false
        adapter = rows
    }

    init {
        orientation = VERTICAL
        val hintRow = LinearLayout(ctx).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(ctx.dp(16), 0, ctx.dp(16), ctx.dp(8))
            addView(stashText(ctx, hintText, 12, R.color.text_2))
            addView(StashGlyph(ctx, StashGlyph.Kind.CHEVRON, R.color.text_2), LayoutParams(ctx.dp(11), ctx.dp(11)).apply { marginStart = ctx.dp(4) })
        }
        addView(hintRow, LayoutParams(-1, -2))

        val quickOptions = buildList {
            add("All" to available)
            add("None" to emptyList())
            if (available.size > 10) {
                add("First 10" to available.take(10))
                add("Last 10" to available.takeLast(10))
            }
        }
        val quick = LinearLayout(ctx).apply {
            setPadding(ctx.dp(16), 0, ctx.dp(16), ctx.dp(10))
            quickOptions.forEachIndexed { index, (label, selection) ->
                val chip = stashText(ctx, label, 12.5f.toInt(), R.color.text_2).maxOneLine().apply {
                    textSize = 12.5f
                    gravity = Gravity.CENTER
                    minWidth = ctx.dp(48)
                    minHeight = ctx.dp(48)
                    setPadding(context.dp(12), 0, context.dp(12), 0)
                    isFocusable = true
                    setOnClickListener { choose(selection.toSet()) }
                }
                chipViews += chip to selection
                addView(chip, LayoutParams(-2, -2).apply { if (index > 0) marginStart = ctx.dp(6) })
            }
        }
        addView(HorizontalScrollView(ctx).apply {
            isHorizontalScrollBarEnabled = false
            addView(quick)
        }, LayoutParams(-1, -2))
        addView(list, LayoutParams(-1, 0, 1f))
        refreshChips()
    }

    /** The height that shows every row, so the sheet is no taller than its list. */
    fun contentHeight(width: Int): Int {
        val exactly = MeasureSpec.makeMeasureSpec(width, MeasureSpec.EXACTLY)
        var height = list.paddingTop + list.paddingBottom
        for (i in 0 until childCount) {
            val child = getChildAt(i)
            if (child === list) continue
            child.measure(exactly, MeasureSpec.UNSPECIFIED)
            height += child.measuredHeight
        }
        // Every row is two single lines, so one stands for all.
        if (rowHeight == 0 && items.isNotEmpty()) {
            val row = rows.getView(0, null, list)
            row.measure(MeasureSpec.makeMeasureSpec(width - list.paddingLeft - list.paddingRight, MeasureSpec.EXACTLY), MeasureSpec.UNSPECIFIED)
            rowHeight = row.measuredHeight
        }
        return height + items.size * rowHeight
    }

    private var rowHeight = 0

    fun update(selected: Set<Int>) {
        this.selected = selected
        refreshChips()
        rows.notifyDataSetChanged()
    }

    private fun refreshChips() {
        val allSet = available.toSet()
        chipViews.forEach { (chip, target) ->
            val on = when {
                target.isEmpty() -> selected.isEmpty()
                target == available -> selected == allSet && allSet.isNotEmpty()
                else -> selected == target.toSet()
            }
            chip.background = Ui.ripple(
                context,
                if (on) Ui.rounded(context, context.getColor(R.color.accent), 16)
                else Ui.rounded(context, context.getColor(R.color.bg), 16, context.getColor(R.color.outline)),
                16,
            )
            chip.setTextColor(context.getColor(if (on) R.color.on_accent else R.color.text_2))
            chip.typeface = Ui.font(context, if (on) 600 else 400)
        }
    }

    private class ItemRow(ctx: Context) : LinearLayout(ctx) {
        private val mark = StashMark(ctx)
        private val markTarget = FrameLayout(ctx).apply {
            isFocusable = true
            addView(mark, FrameLayout.LayoutParams(ctx.dp(22), ctx.dp(22), Gravity.CENTER))
        }
        private val cover = ImageView(ctx).apply {
            background = Ui.rounded(ctx, 0xFF26262A.toInt(), 8)
            clipToOutline = true
            scaleType = ImageView.ScaleType.CENTER_CROP
        }
        private val name = stashText(ctx, "", 14, weight = 500).maxOneLine()
        private val meta = stashText(ctx, "", 12, R.color.muted).maxOneLine()
        private val chevron = StashGlyph(ctx, StashGlyph.Kind.CHEVRON, R.color.muted)
        private var imageUrl: String? = null
        private var checked = false

        init {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = ctx.dp(60)
            setPadding(ctx.dp(4), ctx.dp(5), ctx.dp(10), ctx.dp(5))
            background = Ui.ripple(ctx, null, 14)
            addView(markTarget, LayoutParams(ctx.dp(48), ctx.dp(48)))
            addView(cover, LayoutParams(ctx.dp(64), ctx.dp(36)).apply { marginStart = ctx.dp(4) })
            addView(LinearLayout(ctx).apply {
                orientation = VERTICAL
                addView(name)
                addView(meta, LayoutParams(-1, -2).apply { topMargin = ctx.dp(3) })
            }, LayoutParams(0, -2, 1f).apply { marginStart = ctx.dp(10); marginEnd = ctx.dp(8) })
            addView(chevron, LayoutParams(ctx.dp(12), ctx.dp(12)))
        }

        fun bind(
            index: Int,
            item: ShareItem,
            checked: Boolean,
            normalMeta: String,
            customMeta: String?,
            onToggle: () -> Unit,
            onOpen: () -> Unit,
        ) {
            isEnabled = item.available
            markTarget.isEnabled = item.available
            this.checked = checked
            mark.checked = checked
            mark.available = item.available
            name.text = "${index + 1} · ${item.title}"
            name.setTextColor(context.getColor(if (item.available) R.color.text else R.color.muted))
            if (!item.available) {
                meta.text = "Unavailable"
                meta.visibility = VISIBLE
            } else {
                val sb = SpannableStringBuilder()
                if (normalMeta.isNotEmpty()) sb.append(normalMeta)
                if (!customMeta.isNullOrEmpty()) {
                    if (sb.isNotEmpty()) sb.append(" · ")
                    val start = sb.length
                    sb.append(customMeta)
                    sb.setSpan(ForegroundColorSpan(context.getColor(R.color.text)), start, sb.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                    sb.setSpan(StyleSpan(Typeface.BOLD), start, sb.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                }
                meta.text = sb
                meta.visibility = if (sb.isEmpty()) GONE else VISIBLE
            }
            chevron.visibility = if (item.available) VISIBLE else GONE
            contentDescription = listOfNotNull(name.text, meta.text.takeIf { it.isNotEmpty() }).joinToString(", ")
            cover.alpha = if (checked || !item.available) 1f else .45f
            cover.background = Ui.rounded(context, if (item.available) 0xFF26262A.toInt() else 0xFF1A1A1D.toInt(), 8)
            markTarget.setOnClickListener { onToggle() }
            setOnClickListener { onOpen() }

            if (imageUrl == item.thumbnail) return
            imageUrl = item.thumbnail
            cover.setImageDrawable(null)
            val requested = imageUrl ?: return
            StashThumbnails.load(requested) { bitmap ->
                if (imageUrl == requested && bitmap != null) cover.setImageBitmap(bitmap)
            }
        }

        override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
            super.onInitializeAccessibilityNodeInfo(info)
            info.className = "android.widget.CheckBox"
            info.isCheckable = true
            info.isChecked = checked
        }
    }
}

private fun TextView.maxOneLine() = apply {
    maxLines = 1
    ellipsize = TextUtils.TruncateAt.END
}
