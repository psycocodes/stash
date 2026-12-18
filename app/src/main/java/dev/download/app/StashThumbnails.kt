package dev.download.app

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.LruCache
import java.io.ByteArrayOutputStream
import java.net.URL
import java.util.concurrent.Executors
import javax.net.ssl.HttpsURLConnection

/** Decode bounded thumbnails without delaying sheet layout or the probe. */
internal object StashThumbnails {
    private const val MAX_BYTES = 3 * 1024 * 1024
    private const val MAX_DIMENSION = 720
    private val pool = Executors.newFixedThreadPool(3)
    private val main = Handler(Looper.getMainLooper())
    private val cache = object : LruCache<String, Bitmap>(8 * 1024 * 1024) {
        override fun sizeOf(key: String, value: Bitmap) = value.allocationByteCount
    }
    private val waiting = mutableMapOf<String, MutableList<(Bitmap?) -> Unit>>()

    /** Called on the UI thread. Callbacks also run on the UI thread. */
    fun load(url: String, callback: (Bitmap?) -> Unit) {
        cache.get(url)?.let { callback(it); return }
        waiting[url]?.let { it += callback; return }
        if (waiting.size >= 24) {
            callback(null)
            return
        }
        waiting[url] = mutableListOf(callback)
        pool.execute {
            val image = runCatching { fetch(url) }.getOrNull()
            main.post {
                if (image != null) cache.put(url, image)
                waiting.remove(url)?.forEach { it(image) }
            }
        }
    }

    fun fetch(url: String): Bitmap? {
        val address = URL(url)
        if (address.protocol != "https" || address.userInfo != null) return null
        val connection = (address.openConnection() as HttpsURLConnection).apply {
            instanceFollowRedirects = false
            connectTimeout = 3000
            readTimeout = 3500
        }
        val data = try {
            if (connection.responseCode != 200 || connection.contentLengthLong > MAX_BYTES) return null
            connection.inputStream.use { input ->
                val output = ByteArrayOutputStream()
                val buffer = ByteArray(8192)
                val deadline = SystemClock.elapsedRealtime() + 5000
                var read = input.read(buffer)
                while (read > 0) {
                    if (output.size() + read > MAX_BYTES || SystemClock.elapsedRealtime() > deadline) return null
                    output.write(buffer, 0, read)
                    read = input.read(buffer)
                }
                output.toByteArray()
            }
        } finally {
            connection.disconnect()
        }
        val options = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeByteArray(data, 0, data.size, options)
        if (options.outWidth <= 0 || options.outHeight <= 0) return null
        val longest = maxOf(options.outWidth, options.outHeight)
        options.inSampleSize = 1
        while (longest / options.inSampleSize > MAX_DIMENSION) options.inSampleSize *= 2
        options.inJustDecodeBounds = false
        return BitmapFactory.decodeByteArray(data, 0, data.size, options)
    }
}
