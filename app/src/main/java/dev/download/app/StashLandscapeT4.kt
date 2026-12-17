package dev.download.app

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.text.SpannableStringBuilder
import android.text.Spanned
import android.text.TextUtils
import android.text.style.ForegroundColorSpan
import android.text.style.StyleSpan
import android.view.Gravity
import android.view.View
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

/** Compact vertical 3-row outlined settings box for the normal 460x262dp landscape sheet. */
internal class StashLandscapeStrip(ctx: Context, private val menus: StashMenus) : LinearLayout(ctx) {
    private val rows = mutableListOf<Row>()

    init {
        orientation = VERTICAL
        clipToOutline = true
        background = Ui.rounded(ctx, ctx.getColor(R.color.bg), 16, ctx.getColor(R.color.outline))
    }

    fun setSettings(settings: List<StashSetting>) {
        if (rows.size != settings.size) {
            removeAllViews()
            rows.clear()
            settings.forEachIndexed { index, _ ->
                if (index > 0) addView(View(context).apply { setBackgroundColor(context.getColor(R.color.outline)) }, LayoutParams(-1, context.dp(1)))
                rows += Row().also { addView(it, LayoutParams(-1, context.dp(38))) }
            }
        }
        rows.zip(settings).forEach { (row, setting) -> row.bind(setting) }
    }

    private inner class Row : LinearLayout(this@StashLandscapeStrip.context) {
        private val label = stashLabel(context, "")
        private val value = stashText(context, "", 13.5f.toInt()).apply {
            textSize = 13.5f
            maxLines = 1
            ellipsize = TextUtils.TruncateAt.END
        }
        private val caret = StashGlyph(context, StashGlyph.Kind.CARET, R.color.muted)

        init {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(context.dp(12), 0, context.dp(12), 0)
            addView(label, LayoutParams(0, -2, 1f).apply { marginEnd = context.dp(8) })
            addView(value, LayoutParams(-2, -2))
            addView(caret, LayoutParams(context.dp(11), context.dp(11)).apply { marginStart = context.dp(4) })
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

/** Landscape Customize T4 (460x262dp): top tabs, 2x2 tiles / 2-col Items / One-Item, bottom-left preview chip. */
internal class StashLandscapeT4(
    ctx: Context,
    private val menus: StashMenus,
    private val onBack: () -> Unit,
    private val onTabChange: (Tab) -> Unit,
) : FrameLayout(ctx) {
    enum class Tab { DOWNLOAD, SAVING, ITEMS }

    val topBar = LinearLayout(ctx).apply {
        gravity = Gravity.CENTER_VERTICAL
    }
    private val backButton = FrameLayout(ctx).apply {
        contentDescription = "Back"
        isFocusable = true
        background = Ui.ripple(ctx, Ui.rounded(ctx, ctx.getColor(R.color.surface), 18), 18)
        setOnClickListener { onBack() }
        addView(StashGlyph(ctx, StashGlyph.Kind.BACK, R.color.text), LayoutParams(ctx.dp(18), ctx.dp(18), Gravity.CENTER))
    }
    private val tabsBar = LinearLayout(ctx).apply {
        orientation = LinearLayout.HORIZONTAL
        gravity = Gravity.CENTER_VERTICAL
        background = Ui.rounded(ctx, ctx.getColor(R.color.surface), 12)
        val p = ctx.dp(3)
        setPadding(p, p, p, p)
    }
    private val tabViews = mutableMapOf<Tab, TextView>()
    private val oneItemTitle = stashText(ctx, "", 16, weight = 600).apply {
        maxLines = 1
        ellipsize = TextUtils.TruncateAt.END
        visibility = GONE
    }
    private val oneItemCount = stashText(ctx, "", 12, R.color.muted).apply {
        visibility = GONE
    }

    val contentArea = FrameLayout(ctx)

    // Bottom-left preview chip (206x52dp) for M2 card-shrinks-into-preview motion
    val chipCover = ImageView(ctx).apply {
        scaleType = ImageView.ScaleType.CENTER_CROP
        background = Ui.rounded(ctx, 0xFF26262A.toInt(), 20)
        clipToOutline = true
    }
    private val chipTitle = stashText(ctx, "", 13, weight = 500).apply {
        maxLines = 1
        ellipsize = TextUtils.TruncateAt.END
    }
    private val chipMeta = stashText(ctx, "", 11.5f.toInt(), R.color.muted).apply {
        textSize = 11.5f
        maxLines = 1
        ellipsize = TextUtils.TruncateAt.END
    }
    val previewChip = LinearLayout(ctx).apply {
        gravity = Gravity.CENTER_VERTICAL
        background = Ui.rounded(ctx, ctx.getColor(R.color.surface), 26)
        setPadding(ctx.dp(6), ctx.dp(6), ctx.dp(12), ctx.dp(6))
        addView(chipCover, LinearLayout.LayoutParams(ctx.dp(40), ctx.dp(40)))
        addView(LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            addView(chipTitle)
            addView(chipMeta, LinearLayout.LayoutParams(-1, -2).apply { topMargin = ctx.dp(1) })
        }, LinearLayout.LayoutParams(0, -2, 1f).apply { marginStart = ctx.dp(10) })
    }
    private val oneItemReset = stashText(ctx, "Use the same as the others", 13, R.color.text_2, weight = 500).apply {
        gravity = Gravity.CENTER
        maxLines = 1
        ellipsize = TextUtils.TruncateAt.END
        val bg = GradientDrawable().apply {
            setColor(0)
            cornerRadius = ctx.dp(26).toFloat()
            setStroke(ctx.dp(1), ctx.getColor(R.color.outline), ctx.dp(5).toFloat(), ctx.dp(4).toFloat())
        }
        background = Ui.ripple(ctx, bg, 26)
        visibility = GONE
    }
    val errorStatus = stashText(ctx, "", 11.5f.toInt(), R.color.error).apply {
        textSize = 11.5f
        maxLines = 1
        ellipsize = TextUtils.TruncateAt.END
        visibility = GONE
    }

    private var currentTab = Tab.DOWNLOAD
    private var showItemsTab = false
    private var itemsTabLabel = "Items"
    private var loadedOneItemUrl: String? = null

    init {
        isClickable = true
        setBackgroundColor(ctx.getColor(R.color.bg))
        topBar.addView(backButton, LinearLayout.LayoutParams(ctx.dp(36), ctx.dp(36)))
        topBar.addView(tabsBar, LinearLayout.LayoutParams(0, ctx.dp(36), 1f).apply { marginStart = ctx.dp(12) })
        topBar.addView(oneItemTitle, LinearLayout.LayoutParams(0, -2, 1f).apply { marginStart = ctx.dp(12); marginEnd = ctx.dp(8) })
        topBar.addView(oneItemCount, LinearLayout.LayoutParams(-2, -2))

        Tab.entries.forEach { tab ->
            val tv = stashText(ctx, "", 13, R.color.text_2).apply {
                gravity = Gravity.CENTER
                maxLines = 1
                ellipsize = TextUtils.TruncateAt.END
                isFocusable = true
                setOnClickListener { onTabChange(tab) }
            }
            tabViews[tab] = tv
            tabsBar.addView(tv, LinearLayout.LayoutParams(0, ctx.dp(30), 1f))
        }

        addView(topBar, LayoutParams(ctx.dp(428), ctx.dp(36)).apply {
            leftMargin = ctx.dp(16)
            topMargin = ctx.dp(12)
        })
        addView(contentArea, LayoutParams(ctx.dp(428), ctx.dp(128)).apply {
            leftMargin = ctx.dp(16)
            topMargin = ctx.dp(58)
        })
        addView(previewChip, LayoutParams(ctx.dp(206), ctx.dp(52)).apply {
            leftMargin = ctx.dp(16)
            topMargin = ctx.dp(194)
        })
        addView(oneItemReset, LayoutParams(ctx.dp(206), ctx.dp(52)).apply {
            leftMargin = ctx.dp(16)
            topMargin = ctx.dp(194)
        })
        addView(errorStatus, LayoutParams(ctx.dp(428), -2).apply {
            leftMargin = ctx.dp(16)
            topMargin = ctx.dp(178)
        })
    }

    fun setPreview(title: String, meta: String, bitmap: Bitmap?) {
        chipTitle.text = title
        chipMeta.text = meta
        chipCover.setImageBitmap(bitmap)
    }

    fun setError(error: String?) {
        errorStatus.text = error.orEmpty()
        errorStatus.visibility = if (error.isNullOrBlank()) GONE else VISIBLE
    }

    fun bindTabs(
        tab: Tab,
        hasItems: Boolean,
        selectedCount: Int,
        totalCount: Int,
        downloadTiles: List<TileSpec>,
        savingTiles: List<TileSpec>,
    ) {
        currentTab = tab
        showItemsTab = hasItems
        itemsTabLabel = "Items $selectedCount/$totalCount"
        tabsBar.visibility = VISIBLE
        oneItemTitle.visibility = GONE
        oneItemCount.visibility = GONE
        previewChip.visibility = VISIBLE
        oneItemReset.visibility = GONE

        tabViews.forEach { (t, tv) ->
            tv.visibility = if (t == Tab.ITEMS && !hasItems) GONE else VISIBLE
            val on = t == tab
            tv.text = when (t) {
                Tab.DOWNLOAD -> "Download"
                Tab.SAVING -> "Saving"
                Tab.ITEMS -> itemsTabLabel
            }
            tv.background = if (on) Ui.rounded(context, context.getColor(R.color.surface_2), 9) else null
            tv.setTextColor(context.getColor(if (on) R.color.text else R.color.text_2))
            tv.typeface = Ui.font(context, if (on) 500 else 400)
        }

        if (tab == Tab.DOWNLOAD || tab == Tab.SAVING) {
            renderTiles(if (tab == Tab.DOWNLOAD) downloadTiles else savingTiles)
        }
    }

    fun bindItems(
        items: List<ShareItem>,
        selected: Set<Int>,
        availableIndices: List<Int>,
        hintText: String,
        rowMeta: (Int) -> Pair<String, String?>,
        onChoose: (Set<Int>) -> Unit,
        onOpenItem: (Int) -> Unit,
    ) {
        contentArea.removeAllViews()
        val scroll = ScrollView(context).apply {
            isVerticalScrollBarEnabled = false
        }
        val rootCol = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
        }
        val topHint = LinearLayout(context).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(0, 0, 0, context.dp(4))
            addView(stashText(context, hintText, 11.5f.toInt(), R.color.text_2).apply {
                textSize = 11.5f
                maxLines = 1
                ellipsize = TextUtils.TruncateAt.END
            }, LinearLayout.LayoutParams(0, -2, 1f))
            val allOn = availableIndices.isNotEmpty() && selected == availableIndices.toSet()
            val noneOn = selected.isEmpty()
            addView(compactChip("All", allOn) { onChoose(availableIndices.toSet()) }, LinearLayout.LayoutParams(-2, context.dp(24)).apply { marginStart = context.dp(6) })
            addView(compactChip("None", noneOn) { onChoose(emptySet()) }, LinearLayout.LayoutParams(-2, context.dp(24)).apply { marginStart = context.dp(4) })
        }
        rootCol.addView(topHint, LinearLayout.LayoutParams(-1, -2))

        var i = 0
        while (i < items.size) {
            val rowPair = LinearLayout(context).apply {
                orientation = LinearLayout.HORIZONTAL
            }
            val leftView = createCompactItemRow(i, items[i], i in selected, rowMeta(i), onChoose, selected, onOpenItem)
            rowPair.addView(leftView, LinearLayout.LayoutParams(0, -2, 1f))
            if (i + 1 < items.size) {
                val rightView = createCompactItemRow(i + 1, items[i + 1], (i + 1) in selected, rowMeta(i + 1), onChoose, selected, onOpenItem)
                rowPair.addView(rightView, LinearLayout.LayoutParams(0, -2, 1f).apply { marginStart = context.dp(16) })
            } else {
                rowPair.addView(View(context), LinearLayout.LayoutParams(0, 1, 1f).apply { marginStart = context.dp(16) })
            }
            rootCol.addView(rowPair, LinearLayout.LayoutParams(-1, -2))
            i += 2
        }
        scroll.addView(rootCol)
        contentArea.addView(scroll, LayoutParams(-1, -1))
    }

    fun bindOneItem(
        index: Int,
        total: Int,
        item: ShareItem,
        fallbackBitmap: Bitmap?,
        settings: List<StashSetting>,
        customized: Boolean,
        onReset: () -> Unit,
    ) {
        tabsBar.visibility = GONE
        oneItemTitle.visibility = VISIBLE
        oneItemTitle.text = item.title
        oneItemCount.visibility = VISIBLE
        oneItemCount.text = "${index + 1} of $total"
        previewChip.visibility = GONE
        oneItemReset.visibility = VISIBLE
        oneItemReset.isEnabled = customized
        oneItemReset.alpha = if (customized) 1f else 0.45f
        oneItemReset.setOnClickListener { onReset() }

        contentArea.removeAllViews()
        val row = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
        }
        val bigImage = ImageView(context).apply {
            scaleType = ImageView.ScaleType.CENTER_CROP
            setBackgroundColor(0xFF26262A.toInt())
        }
        val dur = stashDuration(item.duration)
        val badge = stashText(context, dur.orEmpty(), 10.5f.toInt(), R.color.text, 500, true).apply {
            textSize = 10.5f
            background = Ui.rounded(context, 0xAA000000.toInt(), 6)
            setPadding(context.dp(6), context.dp(2), context.dp(6), context.dp(2))
            visibility = if (dur != null) VISIBLE else GONE
        }
        val picFrame = FrameLayout(context).apply {
            background = Ui.rounded(context, 0xFF26262A.toInt(), 14)
            clipToOutline = true
            addView(bigImage, FrameLayout.LayoutParams(-1, -1))
            addView(badge, FrameLayout.LayoutParams(-2, -2, Gravity.BOTTOM or Gravity.END).apply {
                setMargins(0, 0, context.dp(8), context.dp(8))
            })
        }
        loadedOneItemUrl = item.thumbnail
        if (item.thumbnail != null) {
            StashThumbnails.load(item.thumbnail) { bmp ->
                if (loadedOneItemUrl == item.thumbnail && bmp != null) bigImage.setImageBitmap(bmp)
            }
        } else {
            bigImage.setImageBitmap(fallbackBitmap)
        }
        row.addView(picFrame, LinearLayout.LayoutParams(context.dp(206), context.dp(124)))

        val group = StashLandscapeStrip(context, menus).apply {
            setSettings(settings)
        }
        row.addView(group, LinearLayout.LayoutParams(context.dp(206), -2).apply { marginStart = context.dp(16) })
        contentArea.addView(row, LayoutParams(-1, -1))
    }

    private fun compactChip(label: String, on: Boolean, onClick: () -> Unit) =
        stashText(context, label, 11, if (on) R.color.on_accent else R.color.text_2, if (on) 600 else 400).apply {
            gravity = Gravity.CENTER
            setPadding(context.dp(10), 0, context.dp(10), 0)
            background = Ui.ripple(
                context,
                if (on) Ui.rounded(context, context.getColor(R.color.accent), 12)
                else Ui.rounded(context, context.getColor(R.color.bg), 12, context.getColor(R.color.outline)),
                12,
            )
            setOnClickListener { onClick() }
        }

    private fun createCompactItemRow(
        index: Int,
        item: ShareItem,
        checked: Boolean,
        metaPair: Pair<String, String?>,
        onChoose: (Set<Int>) -> Unit,
        selected: Set<Int>,
        onOpenItem: (Int) -> Unit,
    ): LinearLayout {
        val ctx = context
        val row = LinearLayout(ctx).apply {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = ctx.dp(44)
            setPadding(0, ctx.dp(4), 0, ctx.dp(4))
            background = Ui.ripple(ctx, null, 10)
            isEnabled = item.available
        }
        val mark = StashMark(ctx).apply {
            this.checked = checked
            this.available = item.available
        }
        val markHit = FrameLayout(ctx).apply {
            isEnabled = item.available
            addView(mark, LayoutParams(ctx.dp(18), ctx.dp(18), Gravity.CENTER))
            setOnClickListener {
                if (item.available) onChoose(if (index in selected) selected - index else selected + index)
            }
        }
        val thumb = ImageView(ctx).apply {
            scaleType = ImageView.ScaleType.CENTER_CROP
            background = Ui.rounded(ctx, 0xFF26262A.toInt(), 7)
            clipToOutline = true
            alpha = if (checked || !item.available) 1f else 0.45f
        }
        item.thumbnail?.let { url ->
            StashThumbnails.load(url) { bmp ->
                if (bmp != null) thumb.setImageBitmap(bmp)
            }
        }
        val title = stashText(ctx, "${index + 1} · ${item.title}", 12.5f.toInt(), if (item.available) R.color.text else R.color.muted, 500).apply {
            textSize = 12.5f
            maxLines = 1
            ellipsize = TextUtils.TruncateAt.END
        }
        val sub = stashText(ctx, "", 11, R.color.muted).apply {
            maxLines = 1
            ellipsize = TextUtils.TruncateAt.END
            if (!item.available) {
                text = "Unavailable"
            } else {
                val sb = SpannableStringBuilder()
                if (metaPair.first.isNotEmpty()) sb.append(metaPair.first)
                if (!metaPair.second.isNullOrEmpty()) {
                    if (sb.isNotEmpty()) sb.append(" · ")
                    val start = sb.length
                    sb.append(metaPair.second)
                    sb.setSpan(ForegroundColorSpan(ctx.getColor(R.color.text)), start, sb.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                    sb.setSpan(StyleSpan(Typeface.BOLD), start, sb.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                }
                text = sb
            }
        }
        val chev = StashGlyph(ctx, StashGlyph.Kind.CHEVRON, R.color.muted).apply {
            visibility = if (item.available) VISIBLE else GONE
        }
        row.addView(markHit, LinearLayout.LayoutParams(ctx.dp(28), ctx.dp(36)))
        row.addView(thumb, LinearLayout.LayoutParams(ctx.dp(52), ctx.dp(30)).apply { marginStart = ctx.dp(4) })
        row.addView(LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            addView(title)
            addView(sub)
        }, LinearLayout.LayoutParams(0, -2, 1f).apply { marginStart = ctx.dp(8); marginEnd = ctx.dp(4) })
        row.addView(chev, LinearLayout.LayoutParams(ctx.dp(11), ctx.dp(11)))
        row.setOnClickListener { if (item.available) onOpenItem(index) }
        return row
    }

    internal data class TileSpec(
        val setting: StashSetting? = null,
        val toggle: StashToggle? = null,
        val spanFull: Boolean = false,
    )

    private fun renderTiles(tiles: List<TileSpec>) {
        contentArea.removeAllViews()
        val container = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
        }
        val rows = mutableListOf<List<TileSpec>>()
        var i = 0
        while (i < tiles.size) {
            val t = tiles[i]
            if (t.spanFull || i + 1 >= tiles.size || tiles[i + 1].spanFull) {
                rows += listOf(t)
                i += 1
            } else {
                rows += listOf(t, tiles[i + 1])
                i += 2
            }
        }
        rows.take(2).forEachIndexed { rIdx, pair ->
            val rowLayout = LinearLayout(context).apply {
                orientation = LinearLayout.HORIZONTAL
            }
            pair.forEachIndexed { cIdx, spec ->
                val view = createTileView(spec)
                rowLayout.addView(
                    view,
                    LinearLayout.LayoutParams(0, context.dp(54), 1f).apply {
                        if (cIdx > 0) marginStart = context.dp(8)
                    },
                )
            }
            container.addView(
                rowLayout,
                LinearLayout.LayoutParams(-1, context.dp(54)).apply {
                    if (rIdx > 0) topMargin = context.dp(8)
                },
            )
        }
        contentArea.addView(container, LayoutParams(-1, -2))
    }

    private fun createTileView(spec: TileSpec): LinearLayout {
        val ctx = context
        val tile = LinearLayout(ctx).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(ctx.dp(12), 0, ctx.dp(12), 0)
            background = Ui.rounded(ctx, 0, 14, ctx.getColor(R.color.outline))
        }
        val setting = spec.setting
        if (setting != null) {
            val lbl = stashLabel(ctx, setting.label).apply { textSize = 10f }
            val isCustom = setting.value == "Custom"
            val valView = stashText(
                ctx,
                setting.value,
                14,
                when {
                    isCustom -> R.color.text
                    setting.enabled -> R.color.text
                    else -> R.color.muted
                },
                weight = if (isCustom) 600 else if (setting.enabled) 500 else 400,
            ).apply {
                maxLines = 1
                ellipsize = TextUtils.TruncateAt.END
            }
            val caret = StashGlyph(ctx, StashGlyph.Kind.CARET, R.color.muted).apply {
                visibility = if (setting.enabled) VISIBLE else GONE
            }
            tile.addView(lbl, LinearLayout.LayoutParams(-1, -2))
            tile.addView(LinearLayout(ctx).apply {
                gravity = Gravity.CENTER_VERTICAL
                addView(valView, LinearLayout.LayoutParams(0, -2, 1f))
                addView(caret, LinearLayout.LayoutParams(ctx.dp(11), ctx.dp(11)).apply { marginStart = ctx.dp(4) })
            }, LinearLayout.LayoutParams(-1, -2).apply { topMargin = ctx.dp(2) })
            if (setting.enabled) {
                tile.background = Ui.ripple(ctx, Ui.rounded(ctx, 0, 14, ctx.getColor(R.color.outline)), 14)
                tile.isFocusable = true
                tile.setOnClickListener {
                    if (setting.open != null) setting.open.invoke() else menus.show(tile, setting, caret)
                }
            }
        } else {
            val toggle = spec.toggle!!
            val lbl = stashLabel(ctx, toggle.label).apply { textSize = 10f }
            val stateText = stashText(
                ctx,
                if (toggle.checked) "On" else "Off",
                14,
                if (toggle.change != null) R.color.text else R.color.muted,
                weight = 500,
            )
            val sw = StashSwitch(ctx, toggle)
            tile.addView(lbl, LinearLayout.LayoutParams(-1, -2))
            tile.addView(LinearLayout(ctx).apply {
                gravity = Gravity.CENTER_VERTICAL
                addView(stateText, LinearLayout.LayoutParams(0, -2, 1f))
                addView(sw, LinearLayout.LayoutParams(ctx.dp(38), ctx.dp(26)))
            }, LinearLayout.LayoutParams(-1, -2).apply { topMargin = ctx.dp(2) })
            if (toggle.change != null) {
                tile.background = Ui.ripple(ctx, Ui.rounded(ctx, 0, 14, ctx.getColor(R.color.outline)), 14)
                tile.setOnClickListener { sw.performClick() }
            }
        }
        return tile
    }
}
