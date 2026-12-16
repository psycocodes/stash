package dev.download.app

import android.animation.ValueAnimator
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapShader
import android.graphics.BlendMode
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.ColorMatrix
import android.graphics.ColorMatrixColorFilter
import android.graphics.ComposeShader
import android.graphics.LinearGradient
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.PorterDuff
import android.graphics.RadialGradient
import android.graphics.RectF
import android.graphics.RenderEffect
import android.graphics.Shader
import android.os.Build
import android.view.View
import android.view.animation.LinearInterpolator
import android.widget.FrameLayout
import kotlin.math.max
import kotlin.math.roundToInt
import kotlin.random.Random

/** Places the light sweep and glass on top of a single blurred image or a stable colour field. */
internal class FrostedField(context: Context, private val skeleton: Boolean = false) : FrameLayout(context) {
    private val density = resources.displayMetrics.density
    private val photo = PhotoLayer(context)
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
    private val grain = Paint(Paint.FILTER_BITMAP_FLAG).apply {
        shader = BitmapShader(grainTile, Shader.TileMode.REPEAT, Shader.TileMode.REPEAT).apply {
            setLocalMatrix(Matrix().apply { setScale(density * 0.65f, density * 0.65f) })
        }
        blendMode = BlendMode.SOFT_LIGHT
        alpha = 56
    }
    private val sweepMatrix = Matrix()
    private var lowerGlow: Shader? = null
    private var upperGlow: Shader? = null
    private var sweep: Shader? = null
    private var glass: Shader? = null
    private var dots: Shader? = null
    private var vignette: Shader? = null
    private var edgeShade: Shader? = null
    private var base = 0xff2a2a2e.toInt()
    private var fieldHue: Int? = null
    private var sweepPosition = 0f
    private var sweeper: ValueAnimator? = null

    init {
        setWillNotDraw(false)
        addView(photo, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
    }

    fun setField(name: String, live: Boolean, image: Bitmap?) {
        fieldHue = if (live) Math.floorMod(name.hashCode(), 360) else null
        photo.setBitmap(image)
        layoutGlows()
        invalidate()
    }

    fun setBitmap(image: Bitmap) {
        photo.setBitmap(image)
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        if (w == 0 || h == 0) return
        val x = w.toFloat()
        val y = h.toFloat()
        layoutGlows()
        sweep = LinearGradient(0f, 0f, x * 0.38f, y * 0.18f, intArrayOf(0, 0x55ffffff, 0), null, Shader.TileMode.CLAMP)
        glass = LinearGradient(0f, 0f, x * 0.28f, y, intArrayOf(0x1fffffff, 0x2e000000, 0x40000000),
            floatArrayOf(0f, 0.5f, 1f), Shader.TileMode.CLAMP)
        val tile = BitmapShader(halftoneTile, Shader.TileMode.REPEAT, Shader.TileMode.REPEAT)
        val scale = density * 6f / halftoneTile.width
        tile.setLocalMatrix(Matrix().apply { setScale(scale, scale) })
        val fade = LinearGradient(0f, 0f, 0f, y * 0.8f, 0x33000000, Color.BLACK, Shader.TileMode.CLAMP)
        dots = ComposeShader(tile, fade, PorterDuff.Mode.DST_IN)
        vignette = RadialGradient(x, 0f, x * 0.66f, 0x88000000.toInt(), Color.TRANSPARENT, Shader.TileMode.CLAMP)
        edgeShade = LinearGradient(0f, y * 0.55f, 0f, y, Color.TRANSPARENT, 0x44000000, Shader.TileMode.CLAMP)
    }

    private fun layoutGlows() {
        val x = width.toFloat()
        val y = height.toFloat()
        if (x == 0f || y == 0f) return
        val hue = fieldHue
        if (skeleton) {
            base = 0xff2a2a2e.toInt()
            lowerGlow = bloom(x * 0.22f, y * 0.92f, x * 0.56f, y * 0.7f, 0xff55555c.toInt())
            upperGlow = bloom(x * 0.88f, y * 0.12f, x * 0.49f, y * 0.63f, 0xff45454b.toInt())
        } else if (hue != null) {
            base = 0xff1d1d21.toInt()
            lowerGlow = bloom(x * 0.2f, y * 0.8f, x * 0.49f, y * 0.63f, Color.HSVToColor(floatArrayOf(hue.toFloat(), 0.82f, 0.60f)))
            upperGlow = bloom(x * 0.85f, y * 0.2f, x * 0.42f, y * 0.56f, Color.HSVToColor(floatArrayOf(((hue + 60) % 360).toFloat(), 0.79f, 0.52f)))
        } else {
            base = 0xff1d1d21.toInt()
            lowerGlow = bloom(x * 0.3f, y * 0.8f, x * 0.63f, x * 0.54f, 0xff5a5a64.toInt())
            upperGlow = null
        }
    }

    private fun bloom(cx: Float, cy: Float, rx: Float, ry: Float, color: Int): Shader =
        RadialGradient(0f, 0f, 1f, color, color and 0x00ffffff, Shader.TileMode.CLAMP).apply {
            setLocalMatrix(Matrix().apply {
                setScale(rx, ry)
                postTranslate(cx, cy)
            })
        }

    override fun onDraw(canvas: Canvas) {
        canvas.drawColor(base)
        drawShader(canvas, upperGlow)
        drawShader(canvas, lowerGlow)
    }

    override fun dispatchDraw(canvas: Canvas) {
        super.dispatchDraw(canvas)
        if (sweeper != null) {
            sweepMatrix.setTranslate(width * (-0.65f + 1.8f * sweepPosition), 0f)
            sweep?.setLocalMatrix(sweepMatrix)
            drawShader(canvas, sweep)
        }
        drawShader(canvas, glass)
        drawShader(canvas, dots)
        canvas.drawRect(0f, 0f, width.toFloat(), height.toFloat(), grain)
        drawShader(canvas, vignette)
        drawShader(canvas, edgeShade)
        paint.color = 0x33ffffff
        canvas.drawRect(0f, 0f, width.toFloat(), density, paint)
        paint.color = Color.BLACK
    }

    private fun drawShader(canvas: Canvas, shader: Shader?) {
        if (shader == null) return
        paint.shader = shader
        canvas.drawRect(0f, 0f, width.toFloat(), height.toFloat(), paint)
        paint.shader = null
    }

    override fun onVisibilityAggregated(isVisible: Boolean) {
        super.onVisibilityAggregated(isVisible)
        if (skeleton && isVisible && ValueAnimator.areAnimatorsEnabled() && sweeper == null) {
            sweeper = ValueAnimator.ofFloat(0f, 1f).apply {
                duration = 1400
                interpolator = LinearInterpolator()
                repeatCount = ValueAnimator.INFINITE
                addUpdateListener {
                    sweepPosition = it.animatedValue as Float
                    invalidate()
                }
                start()
            }
        } else if (!isVisible) {
            stopSweep()
        }
    }

    override fun onDetachedFromWindow() {
        stopSweep()
        super.onDetachedFromWindow()
    }

    private fun stopSweep() {
        sweeper?.cancel()
        sweeper = null
    }

    private class PhotoLayer(context: Context) : View(context) {
        private var bitmap: Bitmap? = null
        private val bounds = RectF()
        private val paint = Paint(Paint.FILTER_BITMAP_FLAG).apply {
            val treatment = ColorMatrix().apply { setSaturation(1.1f * 1.3f) }
            treatment.postConcat(ColorMatrix().apply { setScale(0.72f * 0.85f, 0.72f * 0.85f, 0.72f * 0.85f, 1f) })
            colorFilter = ColorMatrixColorFilter(treatment)
        }

        init {
            if (Build.VERSION.SDK_INT >= 31) {
                // The blur passes combine as sqrt(6² + 16²).
                val radius = Ui.dp(context, 17).toFloat()
                setRenderEffect(RenderEffect.createBlurEffect(radius, radius, Shader.TileMode.CLAMP))
            }
        }

        fun setBitmap(image: Bitmap?) {
            bitmap = if (Build.VERSION.SDK_INT >= 31 || image == null) image else lowPass(image)
            visibility = if (bitmap == null) INVISIBLE else VISIBLE
            invalidate()
        }

        override fun onDraw(canvas: Canvas) {
            val image = bitmap ?: return
            val bleed = Ui.dp(context, 36)
            val scale = max((width + 2f * bleed) / image.width, (height + 2f * bleed) / image.height)
            val x = (width - image.width * scale) / 2f
            val y = (height - image.height * scale) / 2f
            bounds.set(x, y, width - x, height - y)
            canvas.drawBitmap(image, null, bounds, paint)
        }

        private fun lowPass(source: Bitmap): Bitmap {
            val longSide = max(source.width, source.height).toFloat()
            val width = (source.width * 54 / longSide).roundToInt().coerceAtLeast(1)
            val height = (source.height * 54 / longSide).roundToInt().coerceAtLeast(1)
            val w = width.coerceAtMost(source.width)
            val h = height.coerceAtMost(source.height)
            val input = Bitmap.createScaledBitmap(source, w, h, true)
            val from = IntArray(w * h)
            val to = IntArray(w * h)
            input.getPixels(from, 0, w, 0, 0, w, h)
            for (y in 0 until h) for (x in 0 until w) {
                var red = 0
                var green = 0
                var blue = 0
                for (dy in -2..2) for (dx in -2..2) {
                    val p = from[(y + dy).coerceIn(0, h - 1) * w + (x + dx).coerceIn(0, w - 1)]
                    red += Color.red(p)
                    green += Color.green(p)
                    blue += Color.blue(p)
                }
                to[y * w + x] = Color.rgb(red / 25, green / 25, blue / 25)
            }
            return Bitmap.createBitmap(to, w, h, Bitmap.Config.ARGB_8888)
        }
    }

    private companion object {
        val halftoneTile by lazy {
            val size = 48
            Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888).apply {
                val centre = size / 2f
                Canvas(this).drawPaint(Paint().apply {
                    shader = RadialGradient(centre, centre, size * (1.6f / 6f), intArrayOf(0, 0, 0x66000000),
                        floatArrayOf(0f, 0.75f, 1f), Shader.TileMode.CLAMP)
                })
            }
        }

        val grainTile by lazy {
            val size = 96
            val random = Random(211)
            val samples = IntArray(size * size) {
                val gray = random.nextInt(62, 195)
                Color.rgb(gray, gray, gray)
            }
            Bitmap.createBitmap(samples, size, size, Bitmap.Config.ARGB_8888)
        }
    }
}
