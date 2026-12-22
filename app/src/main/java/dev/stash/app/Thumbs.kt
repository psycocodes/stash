package dev.download.app

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Color
import android.graphics.pdf.PdfRenderer
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.util.Base64
import android.util.Size
import java.io.ByteArrayOutputStream
import java.io.File
import java.security.MessageDigest
import kotlin.math.max
import kotlin.math.roundToInt
import org.json.JSONObject

/**
 * Small pictures for the web app's lists, as `data:` URLs (its WebView loads nothing from the network).
 * Kept as JPEGs in the app's cache folder, oldest use first out.
 */
internal object Thumbs {
    private const val SIDE = 360
    private const val CACHE_BYTES = 32L shl 20

    /** A job's picture: its site's, else one of its saved file. */
    fun job(ctx: Context, j: JSONObject): String? = j.str("thumbnail")?.let { remote(ctx, it) }
        ?: j.optJSONArray("results")?.optString(0)?.takeIf { it.startsWith("content://") }?.let { file(ctx, Uri.parse(it)) }

    /** A failed fetch is tried again: the network may be back. */
    fun remote(ctx: Context, url: String): String? = cached(ctx, url, keepFailure = false) { StashThumbnails.fetch(url) }

    /**
     * Android makes the picture of a photo or GIF; videos and audio covers too, but not from every folder.
     * A file with no picture (broken, or of a type with none) is remembered and not opened again.
     */
    fun file(ctx: Context, uri: Uri, stamp: String? = null): String? = cached(ctx, "$uri ${stamp ?: stamp(ctx, uri)}", keepFailure = true) {
        val cr = ctx.contentResolver
        if (cr.getType(uri) == "application/pdf") cr.openFileDescriptor(uri, "r")?.use(::firstPage)
        else runCatching { cr.loadThumbnail(uri, Size(SIDE, SIDE), null) }.getOrNull() ?: fromMedia(ctx, uri)
    }

    private fun fromMedia(ctx: Context, uri: Uri): Bitmap? {
        val r = MediaMetadataRetriever()
        try {
            r.setDataSource(ctx, uri)
            val cover = r.embeddedPicture ?: return r.getScaledFrameAtTime(-1, MediaMetadataRetriever.OPTION_CLOSEST_SYNC, SIDE, SIDE)
            // Covers can be thousands of pixels wide: decode near the size that is shown.
            val opts = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            BitmapFactory.decodeByteArray(cover, 0, cover.size, opts)
            opts.inSampleSize = Integer.highestOneBit((max(opts.outWidth, opts.outHeight) / SIDE).coerceAtLeast(1))
            opts.inJustDecodeBounds = false
            return BitmapFactory.decodeByteArray(cover, 0, cover.size, opts)
        } finally {
            r.release()
        }
    }

    private fun stamp(ctx: Context, uri: Uri): Long =
        runCatching { ctx.contentResolver.openAssetFileDescriptor(uri, "r")?.use { it.length } }.getOrNull() ?: 0L

    private fun firstPage(fd: android.os.ParcelFileDescriptor): Bitmap = PdfRenderer(fd).use { pdf ->
        pdf.openPage(0).use { page ->
            val scale = SIDE.toFloat() / max(page.width, page.height)
            val b = Bitmap.createBitmap((page.width * scale).roundToInt().coerceAtLeast(1),
                (page.height * scale).roundToInt().coerceAtLeast(1), Bitmap.Config.ARGB_8888)
            b.eraseColor(Color.WHITE)
            page.render(b, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
            b
        }
    }

    private fun cached(ctx: Context, key: String, keepFailure: Boolean, make: () -> Bitmap?): String? {
        val name = MessageDigest.getInstance("SHA-256").digest(key.toByteArray()).take(16).joinToString("") { "%02x".format(it) }
        val file = File(ctx.cacheDir, "thumbs/$name")
        val bytes = runCatching { file.readBytes() }.getOrNull()?.also { file.setLastModified(System.currentTimeMillis()) }
            ?: (runCatching { make()?.let(::jpeg) }.getOrNull() ?: ByteArray(0))
                .also { if (it.isNotEmpty() || keepFailure) store(file, it) }
        if (bytes.isEmpty()) return null
        return "data:image/jpeg;base64," + Base64.encodeToString(bytes, Base64.NO_WRAP)
    }

    private fun jpeg(b: Bitmap): ByteArray {
        val scale = SIDE.toFloat() / max(b.width, b.height)
        val small = if (scale >= 1) b else Bitmap.createScaledBitmap(b, (b.width * scale).roundToInt().coerceAtLeast(1),
            (b.height * scale).roundToInt().coerceAtLeast(1), true)
        return ByteArrayOutputStream().also { small.compress(Bitmap.CompressFormat.JPEG, 82, it) }.toByteArray()
    }

    @Synchronized
    private fun store(file: File, bytes: ByteArray) {
        val dir = file.parentFile ?: return
        runCatching {
            dir.mkdirs()
            val tmp = File(dir, file.name + ".tmp")
            tmp.writeBytes(bytes)
            tmp.renameTo(file)
            trim(dir, CACHE_BYTES)
        }
    }

    /** Delete the longest unused files until the folder is within `max` bytes. */
    fun trim(dir: File, max: Long) {
        val all = dir.listFiles().orEmpty().sortedBy { it.lastModified() }
        var size = all.sumOf { it.length() }
        for (f in all) {
            if (size <= max) return
            size -= f.length()
            f.delete()
        }
    }
}
