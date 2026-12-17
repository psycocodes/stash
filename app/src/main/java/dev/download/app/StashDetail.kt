package dev.download.app

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.text.TextUtils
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

internal class StashDetail(ctx: Context, title: String, back: () -> Unit, stash: () -> Unit) : LinearLayout(ctx) {
    val action = stashAction(ctx, "Stash", stash)
    val count = stashText(ctx, "", 12, R.color.text_2, 500, true)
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
        }, LayoutParams(ctx.dp(44), ctx.dp(44)))
        addView(stashText(ctx, title, 18, weight = 600).apply { isAccessibilityHeading = true }, LayoutParams(0, -2, 1f).apply { marginStart = ctx.dp(4) })
        addView(count, LayoutParams(-2, -2))
    }
    val body = LinearLayout(ctx).apply { orientation = VERTICAL }
    val bottomBar = LinearLayout(ctx).apply {
        orientation = VERTICAL
        setBackgroundColor(ctx.getColor(R.color.bg))
        addView(status, LayoutParams(-1, -2).apply { setMargins(ctx.dp(16), ctx.dp(6), ctx.dp(16), 0) })
        addView(action, LayoutParams(-1, -2).apply {
            setMargins(ctx.dp(16), ctx.dp(10), ctx.dp(16), ctx.dp(16))
        })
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
    private val content = LinearLayout(ctx).apply { orientation = LinearLayout.VERTICAL }
    private val cover = ImageView(ctx).apply {
        scaleType = ImageView.ScaleType.CENTER_CROP
        background = Ui.rounded(ctx, 0xFF26262A.toInt(), 8)
        clipToOutline = true
    }
    private val titleText = stashText(ctx, "", 14, weight = 500).maxOneLine()
    private val metaText = stashText(ctx, "", 12, R.color.muted).maxOneLine()
    private val groups = LinearLayout(ctx).apply { orientation = LinearLayout.VERTICAL }

    init {
        isVerticalScrollBarEnabled = false
        addView(content)
        content.addView(LinearLayout(ctx).apply {
            gravity = Gravity.CENTER_VERTICAL
            background = Ui.rounded(ctx, ctx.getColor(R.color.surface), 16)
            setPadding(ctx.dp(10), ctx.dp(10), ctx.dp(10), ctx.dp(10))
            addView(cover, LinearLayout.LayoutParams(ctx.dp(72), ctx.dp(40)))
            addView(LinearLayout(ctx).apply {
                orientation = LinearLayout.VERTICAL
                addView(titleText)
                addView(metaText, LinearLayout.LayoutParams(-1, -2).apply { topMargin = ctx.dp(4) })
            }, LinearLayout.LayoutParams(0, -2, 1f).apply { marginStart = ctx.dp(12) })
        }, LinearLayout.LayoutParams(-1, -2).apply { setMargins(ctx.dp(16), 0, ctx.dp(16), ctx.dp(4)) })
        content.addView(groups, LinearLayout.LayoutParams(-1, -2))
    }

    fun preview(title: String, meta: String, bitmap: Bitmap?) {
        titleText.text = title
        metaText.text = meta
        cover.setImageBitmap(bitmap)
    }

    fun update(
        download: List<StashSetting>,
        saving: List<StashSetting>,
        embed: StashToggle?,
        remember: StashToggle?,
    ) {
        groups.removeAllViews()
        group("Download", download)
        group("Saving", saving, listOfNotNull(embed, remember))
    }

    private fun group(label: String, settings: List<StashSetting>, toggles: List<StashToggle> = emptyList()) {
        if (settings.isEmpty() && toggles.isEmpty()) return
        val ctx = context
        groups.addView(stashLabel(ctx, label), LinearLayout.LayoutParams(-1, -2).apply {
            setMargins(ctx.dp(20), ctx.dp(16), ctx.dp(20), ctx.dp(6))
        })
        val rows = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            clipToOutline = true
            background = Ui.rounded(ctx, ctx.getColor(R.color.bg), 18, ctx.getColor(R.color.outline))
        }
        settings.forEach { setting ->
            rows.addRow(setting.label, setting.enabled) {
                addView(stashText(ctx, setting.value, 15, if (setting.enabled) R.color.text_2 else R.color.muted).maxOneLine(), LinearLayout.LayoutParams(-2, -2).apply { marginStart = ctx.dp(12) })
                if (setting.enabled) {
                    addView(StashGlyph(ctx, StashGlyph.Kind.CHEVRON, R.color.text_2), LinearLayout.LayoutParams(ctx.dp(14), ctx.dp(14)).apply { marginStart = ctx.dp(6) })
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
                addView(toggle, LinearLayout.LayoutParams(ctx.dp(44), ctx.dp(48)).apply { marginStart = ctx.dp(10) })
                if (setting.change != null) setOnClickListener { toggle.performClick() }
            }
        }
        groups.addView(rows, LinearLayout.LayoutParams(-1, -2).apply {
            setMargins(ctx.dp(16), 0, ctx.dp(16), 0)
        })
    }

    private fun LinearLayout.addRow(label: String, enabled: Boolean, detail: String? = null, rightSide: LinearLayout.() -> Unit) {
        val ctx = context
        if (childCount > 0) addView(View(ctx).apply { setBackgroundColor(ctx.getColor(R.color.outline)) }, LinearLayout.LayoutParams(-1, ctx.dp(1)))
        addView(LinearLayout(ctx).apply {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = ctx.dp(56)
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
        }, LinearLayout.LayoutParams(-1, -2))
    }
}

internal data class StashToggle(val label: String, val checked: Boolean, val detail: String? = null, val change: ((Boolean) -> Unit)? = null)

private class StashSwitch(ctx: Context, private val setting: StashToggle) : View(ctx) {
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
    private val bytesAt: (Int) -> Long?,
    private val choose: (Set<Int>) -> Unit,
) : LinearLayout(ctx) {
    private val available = items.indices.filter { items[it].available }
    private val hasThumbnails = items.any { it.thumbnail != null }
    private var selected = emptySet<Int>()
    private val rows = object : BaseAdapter() {
        override fun getCount() = items.size
        override fun getItem(position: Int) = items[position]
        override fun getItemId(position: Int) = position.toLong()
        override fun hasStableIds() = true
        override fun areAllItemsEnabled() = available.size == items.size
        override fun isEnabled(position: Int) = items[position].available
        override fun getView(position: Int, convertView: View?, parent: ViewGroup): View {
            val row = convertView as? ItemRow ?: ItemRow(context)
            row.bind(position, items[position].copy(bytes = bytesAt(position)), position in selected, hasThumbnails)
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
        setOnItemClickListener { _, _, index, _ ->
            choose(if (index in selected) selected - index else selected + index)
        }
    }

    init {
        orientation = VERTICAL
        val quick = LinearLayout(ctx).apply {
            setPadding(ctx.dp(16), 0, ctx.dp(16), ctx.dp(10))
            listOf("All" to available, "None" to emptyList(), "First 10" to available.take(10), "Last 10" to available.takeLast(10)).forEachIndexed { index, (label, selection) ->
                addView(stashText(ctx, label, 13, R.color.text_2).maxOneLine().apply {
                    gravity = Gravity.CENTER
                    background = Ui.ripple(ctx, Ui.rounded(ctx, ctx.getColor(R.color.bg), 16, ctx.getColor(R.color.outline)), 16)
                    minHeight = ctx.dp(32)
                    setPadding(ctx.dp(12), 0, ctx.dp(12), 0)
                    isFocusable = true
                    setOnClickListener { choose(selection.toSet()) }
                }, LayoutParams(-2, -2).apply { if (index > 0) marginStart = ctx.dp(6) })
            }
        }
        addView(HorizontalScrollView(ctx).apply {
            isHorizontalScrollBarEnabled = false
            addView(quick)
        }, LayoutParams(-1, -2))
        addView(list, LayoutParams(-1, 0, 1f))
    }

    fun update(selected: Set<Int>) {
        this.selected = selected
        rows.notifyDataSetChanged()
    }

    private class ItemRow(ctx: Context) : LinearLayout(ctx) {
        private val mark = StashMark(ctx)
        private val cover = ImageView(ctx).apply {
            background = Ui.rounded(ctx, 0xFF26262A.toInt(), 7)
            clipToOutline = true
            scaleType = ImageView.ScaleType.CENTER_CROP
        }
        private val name = stashText(ctx, "", 14, weight = 500).maxOneLine()
        private val meta = stashText(ctx, "", 12, R.color.muted, 500, true).maxOneLine()
        private var imageUrl: String? = null
        private var checked = false

        init {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = ctx.dp(64)
            setPadding(ctx.dp(8), ctx.dp(5), ctx.dp(8), ctx.dp(5))
            background = Ui.ripple(ctx, null, 14)
            addView(mark, LayoutParams(ctx.dp(24), ctx.dp(24)))
            addView(cover, LayoutParams(ctx.dp(64), ctx.dp(36)).apply { marginStart = ctx.dp(12) })
            addView(LinearLayout(ctx).apply {
                orientation = VERTICAL
                addView(name)
                addView(meta, LayoutParams(-1, -2).apply { topMargin = ctx.dp(4) })
            }, LayoutParams(0, -2, 1f).apply { marginStart = ctx.dp(12) })
        }

        fun bind(index: Int, item: ShareItem, checked: Boolean, hasThumbnails: Boolean) {
            isEnabled = item.available
            this.checked = checked
            mark.checked = checked
            mark.available = item.available
            name.text = "${index + 1}. ${item.title}"
            name.setTextColor(context.getColor(if (item.available) R.color.text else R.color.muted))
            val detail = if (item.available) listOfNotNull(stashDuration(item.duration), stashSize(item.bytes)).joinToString(" · ") else "Unavailable"
            meta.text = detail
            meta.visibility = if (detail.isEmpty()) GONE else VISIBLE
            contentDescription = listOfNotNull(name.text, detail.takeIf { it.isNotEmpty() }).joinToString(", ")
            cover.visibility = if (hasThumbnails) VISIBLE else GONE
            cover.alpha = if (checked || !item.available) 1f else .45f
            cover.background = Ui.rounded(context, if (item.available) 0xFF26262A.toInt() else 0xFF1A1A1D.toInt(), 7)
            if (imageUrl == item.thumbnail) return
            imageUrl = item.thumbnail
            cover.setImageDrawable(null)
            val requested = imageUrl ?: return
            StashThumbnails.load(requested) { bitmap ->
                if (imageUrl == requested) cover.setImageBitmap(bitmap)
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
