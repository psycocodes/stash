package dev.stash.app

import android.content.Context
import android.graphics.Bitmap
import android.media.MediaCodec
import android.media.MediaExtractor
import android.media.MediaFormat
import android.media.MediaMetadataRetriever
import android.media.MediaMuxer
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.util.Log
import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.io.File
import java.nio.ByteBuffer
import kotlin.math.abs
import kotlin.math.roundToInt

/**
 * Android finaliser: merges or re-containers downloaded streams with MediaMuxer (no re-encoding),
 * then copies the results into the user's folder. Mirrors rust/engine/src/finalize.rs.
 */
object Finalizer {
    @Synchronized
    fun runAll(ctx: Context) {
        val jobs = Core.ok(Core.ready()).getJSONArray("jobs")
        var asked = jobs.length() > 0 && askedForFolder()
        for (i in 0 until jobs.length()) {
            val job = jobs.getJSONObject(i)
            val id = job.getLong("id")
            val recorded = Store.shareOutputForJob(ctx, job)
            // The person was asked for the lost folder once: the rest wait, downloaded, until one is chosen.
            if (asked && (recorded == null || recorded.tree != null) && folderGone(ctx, recorded?.tree ?: Store.folder(ctx))) continue
            var destination: ShareOutput? = null
            val result = try {
                // Without a chosen folder, files go to the default base folder, Downloads/Stash.
                val to = recorded ?: Store.shareOutput(ctx)
                destination = to
                discardPublished(ctx, id) // left by a run that was killed while saving
                JSONObject().put("files", JSONArray(finalize(ctx, id, job.getJSONObject("output"), to)))
            } catch (e: Exception) {
                Log.w("Finalizer", "job $id failed", e)
                // The next try saves everything again, so nothing half saved stays, and no space is held for it.
                discardPublished(ctx, id)
                discardScratch(job.getJSONObject("output"))
                val gone = folderGone(ctx, destination?.tree)
                asked = asked || gone
                JSONObject().put("error", finalizeError(e, gone, ctx.filesDir.usableSpace))
            }
            Core.ok(Core.finalized(id, result.toString()))
            if (result.has("files")) {
                Store.forgetShareOutput(ctx, id)
                Store.takePublished(ctx, id)
            }
        }
    }

    /** The files that could not be saved because the folder was lost. */
    internal fun folderLost(jobs: List<JSONObject>): List<Long> = jobs
        .filter { it.optString("state") == "failed" && it.optString("error_code") == "folder_lost" && it.optString("kind") != "playlist" }
        .map { it.getLong("id") }

    private fun askedForFolder() = folderLost(Core.ok(Core.jobs()).getJSONArray("jobs").objects()).isNotEmpty()

    /** The Queue waits: the chosen folder cannot be opened and the person has been asked for one. */
    fun waitingForFolder(ctx: Context): Boolean = folderGone(ctx, Store.folder(ctx)) && askedForFolder()

    private fun discardPublished(ctx: Context, id: Long) {
        for (uri in Store.takePublished(ctx, id)) runCatching {
            if (DocumentsContract.isDocumentUri(ctx, uri)) DocumentsContract.deleteDocument(ctx.contentResolver, uri)
            else ctx.contentResolver.delete(uri, null, null)
        }
    }

    /** What finalize made from the downloaded parts. The parts stay, to resume from. */
    private fun discardScratch(out: JSONObject) {
        val dir = out.optJSONArray("parts")?.optJSONObject(0)?.str("path")?.let { File(it).parentFile } ?: return
        dir.listFiles()?.filter { it.name.substringBefore('.') in SCRATCH || it.name.startsWith("cover-") }?.forEach { it.delete() }
    }

    private val SCRATCH = setOf("merged", "extracted", "remux", "converted", "part")

    /** The chosen folder can no longer be opened: the grant is gone, or the folder is. */
    internal fun folderGone(ctx: Context, tree: Uri?): Boolean {
        if (tree == null) return Store.needsShareFolder(ctx)
        return !Store.hasWriteGrant(ctx, tree) || runCatching {
            ctx.contentResolver.query(Saf.root(tree), arrayOf(Document.COLUMN_DOCUMENT_ID), null, null, null)?.use { it.moveToFirst() } != true
        }.getOrDefault(true)
    }

    /** The text the engine reads the job's `error_code` from (rust/engine/src/errors.rs). */
    internal fun finalizeError(e: Throwable, folderGone: Boolean, freeBytes: Long): String {
        if (folderGone) return "Choose your output folder again and retry"
        val message = e.message ?: e.javaClass.simpleName
        return if (diskFull(e, freeBytes)) "Not enough free storage: $message" else message
    }

    /** MediaMuxer says nothing of the disk when it fills it, so a nearly full one counts too. */
    private fun diskFull(e: Throwable, freeBytes: Long) = freeBytes < 16L shl 20 || generateSequence(e) { it.cause }
        .any { c -> c.message.orEmpty().let { "ENOSPC" in it || "No space left" in it } }

    private class Part(val role: String, val file: File, val ext: String, val lang: String?, val starts: Double?)

    /** The part of a video to keep, in seconds of the whole one; `starts`: where each input file begins in it. */
    class Cut(val start: Double, val end: Double?, val starts: List<Double>?)

    private fun finalize(ctx: Context, id: Long, out: JSONObject, destination: ShareOutput): List<String> {
        val cr = ctx.contentResolver
        val parts = out.getJSONArray("parts").let { a ->
            (0 until a.length()).map { a.getJSONObject(it) }.map {
                Part(it.getString("role"), File(it.getString("path")), it.getString("ext"), it.str("lang"),
                    if (it.isNull("starts")) null else it.getDouble("starts"))
            }
        }
        for (p in parts) if (p.ext == "mp4" || p.ext == "m4a") runCatching { Mp4Fix.clearCttsFlags(p.file) }
        val defaultStem = out.getString("stem")
        var stem = defaultStem
        val wanted = out.getString("ext")
        val folder = out.str("folder") ?: destination.subfolder
        val results = mutableListOf<Uri>()
        val video = parts.firstOrNull { it.role == "video" }
        val audio = parts.firstOrNull { it.role == "audio" }
        val media = parts.firstOrNull { it.role == "media" }
        val expected = out.optJSONObject("expected_media")
        val legacyPair = video != null && audio != null
        val needsVideo = expected?.getBoolean("video") ?: legacyPair
        val needsAudio = expected?.getBoolean("audio") ?: legacyPair
        Core.ok(Core.stage(id, if (legacyPair) "joining" else "saving"))
        var duration = expected?.optLong("duration_seconds", 0L) ?: 0L
        val part = out.optJSONObject("cut")
        fun cutFor(vararg inputs: Part) = part?.let { c ->
            Cut(c.getDouble("start"), if (c.isNull("end")) null else c.getDouble("end"), inputs.mapNotNull { it.starts }.takeIf { it.size == inputs.size })
        }
        var begins = part?.getDouble("start") ?: 0.0
        // A cut begins at the keyframe before the wanted moment, so it is a little longer.
        fun begun(at: Double) {
            if (duration > 0) duration += (begins - at).roundToInt()
            begins = at
        }
        fun validateMedia(file: File, removeOnError: Boolean) {
            if (needsVideo || needsAudio) {
                try {
                    validate(file, needsVideo, needsAudio, duration)
                } catch (e: Exception) {
                    if (removeOnError) file.delete()
                    throw CoreError("Media validation failed: ${e.message ?: e.javaClass.simpleName}")
                }
            }
        }
        fun publish(file: File, ext: String) {
            // MediaExtractor cannot read GIF; toGif fails if the source has no decodable frames.
            if (ext != "gif") validateMedia(file, removeOnError = file != media?.file)
            stem = destination.stem(defaultStem, ext)
            Core.ok(Core.stage(id, "saving"))
            fun write(source: File): Uri {
                // Newest first in the gallery and in share pickers; a file that cannot be dated is still saved.
                if (ext == "mp4") runCatching { Mp4Fix.setCreated(source, System.currentTimeMillis() / 1000) }
                return source.inputStream().use { destination.write(ctx, folder, stem, ext, Saf.mimeFor(ext), it) }
                    .also { Store.recordPublished(ctx, id, it) }
            }
            val cover = destination.coverUrl
            if (cover == null || ext == "gif") {
                results += write(file)
            } else {
                if (ext != "mp4" && ext != "m4a") throw CoreError("Cannot embed a thumbnail in .$ext")
                if (file.parentFile!!.usableSpace < file.length()) throw CoreError("Free more space to embed the thumbnail")
                val tagged = File.createTempFile("cover-", ".$ext", file.parentFile)
                try {
                    try {
                        val bitmap = StashThumbnails.fetch(cover) ?: throw CoreError("Could not load the thumbnail")
                        val jpeg = ByteArrayOutputStream()
                        if (!bitmap.compress(Bitmap.CompressFormat.JPEG, 88, jpeg)) throw CoreError("Could not encode the thumbnail")
                        Mp4Cover.write(file, tagged, jpeg.toByteArray())
                        validateMedia(tagged, removeOnError = false)
                    } catch (e: Exception) {
                        throw CoreError("Could not embed thumbnail: ${e.message ?: e.javaClass.simpleName}")
                    }
                    results += write(tagged)
                } finally {
                    tagged.delete()
                }
            }
        }
        if (video != null && audio != null) {
            val merged = File(video.file.parentFile, "merged.$wanted")
            try {
                mux(listOf(video.file to "video/", audio.file to "audio/"), merged, containerFor(wanted), cut = cutFor(video, audio))?.let(::begun)
            } catch (e: Exception) {
                merged.delete()
                throw CoreError("Could not merge video and audio on this device (${e.message})")
            }
            publish(merged, wanted)
        } else if (audio != null && media == null) {
            val ext = audioContainer(audio.file)
            val target = File(audio.file.parentFile, "extracted.$ext")
            try {
                mux(listOf(audio.file to "audio/"), target, containerFor(ext), firstTrackOnly = true, cut = cutFor(audio))?.let(::begun)
            } catch (e: Exception) {
                target.delete()
                throw CoreError("Could not extract audio on this device (${e.message})")
            }
            publish(target, ext)
        } else if (media != null && out.str("convert") == "gif") {
            // No MediaExtractor check here: it misses the video track in X's iso5 MP4s; decoding below fails if there are no frames.
            val gif = File(media.file.parentFile, "converted.gif")
            val failure = try {
                toGif(media.file, gif)
                null
            } catch (e: Exception) {
                e
            } catch (e: OutOfMemoryError) {
                e
            }
            if (failure == null) {
                publish(gif, "gif")
            } else {
                gif.delete()
                // A full disk is for the person to fix; a video this phone cannot turn into a GIF is kept as it is.
                if (diskFull(failure, ctx.filesDir.usableSpace)) throw failure
                Log.w("Finalizer", "job $id: no GIF, keeping the MP4", failure)
                publish(media.file, media.ext)
                Store.recordKeptMp4(ctx, id)
            }
        } else if (media != null) {
            var file = media.file
            var ext = media.ext
            if (part != null) {
                // Never the whole file under the part's name: what cannot be cut is an error.
                ext = if (wanted == "ts") "mp4" else wanted
                if (ext !in listOf("mp4", "m4a", "webm", "opus", "ogg")) throw CoreError("This phone cannot cut a .$ext file; save the whole one instead")
                file = File(media.file.parentFile, "part.$ext")
                try {
                    mux(listOf(media.file to if (ext == "opus" || ext == "m4a") "audio/" else ""), file, containerFor(ext), cut = cutFor(media))?.let(::begun)
                } catch (e: Exception) {
                    file.delete()
                    throw CoreError("Could not cut this file on this device (${e.message})")
                }
            } else if (wanted != media.ext) {
                // Container change only (Opus WebM → .opus, HLS TS → MP4). Keep the original on failure.
                val target = File(media.file.parentFile, "remux.$wanted")
                val prefix = if (wanted == "opus" || wanted == "m4a") "audio/" else ""
                if (runCatching { mux(listOf(media.file to prefix), target, containerFor(wanted)) }.isSuccess) {
                    file = target
                    ext = wanted
                } else {
                    target.delete()
                }
            }
            publish(file, ext)
        }
        // Subtitles follow the media file's final name ("x (1).webm" → "x (1).en.vtt") so players pair them.
        results.firstOrNull()?.let { Saf.name(cr, it) }?.let { stem = it.substringBeforeLast('.') }
        for (s in parts.filter { it.role == "subtitle" }) {
            val file = if (part == null) s.file else {
                val cut = Core.ok(Core.cutSubtitle(s.file.path, begins, part.optDouble("end", -1.0)))
                File(cut.str("path") ?: continue) // nothing is said in this part
            }
            results += file.inputStream().use {
                destination.write(ctx, folder, "$stem.${s.lang ?: "und"}", s.ext, Saf.mimeFor(s.ext), it)
            }.also { Store.recordPublished(ctx, id, it) }
        }
        if (results.isEmpty()) throw CoreError("Nothing was downloaded")
        return results.map { it.toString() }
    }

    /** Decode the silent MP4 frame by frame and stream it into a looping GIF (encoder in Rust). */
    private fun toGif(src: File, out: File) {
        val r = MediaMetadataRetriever()
        try {
            r.setDataSource(src.path)
            val frames = r.extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_FRAME_COUNT)?.toIntOrNull()
                ?: throw CoreError("unknown frame count")
            val durationMs = r.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION)?.toLongOrNull() ?: 0L
            if (frames <= 0) throw CoreError("no video frames")
            val delayCs = if (durationMs > 0) ((durationMs / 10.0) / frames).roundToInt().coerceAtLeast(2) else 4
            var handle = 0L
            try {
                for (i in 0 until frames) {
                    val bmp = r.getFrameAtIndex(i) ?: throw CoreError("could not decode frame $i")
                    if (handle == 0L) {
                        handle = Core.gifBegin(out.path, bmp.width, bmp.height, delayCs)
                        if (handle == 0L) Core.ok(Core.gifEnd(0))
                    }
                    val px = IntArray(bmp.width * bmp.height)
                    bmp.getPixels(px, 0, bmp.width, 0, 0, bmp.width, bmp.height)
                    bmp.recycle()
                    Core.ok(Core.gifFrame(handle, px))
                }
            } finally {
                if (handle != 0L) Core.ok(Core.gifEnd(handle))
            }
        } finally {
            r.release()
        }
    }

    private fun containerFor(ext: String) = when (ext) {
        "webm" -> MediaMuxer.OutputFormat.MUXER_OUTPUT_WEBM
        "opus", "ogg" -> MediaMuxer.OutputFormat.MUXER_OUTPUT_OGG
        else -> MediaMuxer.OutputFormat.MUXER_OUTPUT_MPEG_4
    }

    private inline fun <T> withExtractor(file: File, read: (MediaExtractor) -> T): T {
        val ex = MediaExtractor()
        try {
            ex.setDataSource(file.path)
            return read(ex)
        } finally {
            ex.release()
        }
    }

    private fun validate(file: File, needsVideo: Boolean, needsAudio: Boolean, duration: Long) = withExtractor(file) { ex ->
        var video = false
        var audio = false
        var durationUs = 0L
        for (i in 0 until ex.trackCount) {
            val format = ex.getTrackFormat(i)
            val mime = format.getString(MediaFormat.KEY_MIME) ?: continue
            when {
                mime.startsWith("video/") -> video = true
                mime.startsWith("audio/") -> audio = true
                else -> continue
            }
            if (format.containsKey(MediaFormat.KEY_DURATION)) durationUs = maxOf(durationUs, format.getLong(MediaFormat.KEY_DURATION))
        }
        if (needsVideo && !video) throw CoreError("missing video track")
        if (needsAudio && !audio) throw CoreError("missing audio track")
        if (needsAudio && !needsVideo && video) throw CoreError("audio-only file contains a video track")
        if (duration > 0) {
            if (durationUs <= 0) throw CoreError("could not determine the file duration")
            val actual = durationUs / 1_000_000.0
            // Same tolerance as the desktop finaliser.
            val tolerance = (duration * 0.02).coerceIn(2.0, 10.0)
            if (abs(actual - duration) > tolerance) {
                throw CoreError("expected about $duration s but found ${"%.2f".format(actual)} s (tolerance ${"%.2f".format(tolerance)} s)")
            }
        }
    }

    private fun audioContainer(file: File): String = withExtractor(file) { ex ->
        for (i in 0 until ex.trackCount) {
            val mime = ex.getTrackFormat(i).getString(MediaFormat.KEY_MIME) ?: continue
            if (!mime.startsWith("audio/")) continue
            return when (mime) {
                MediaFormat.MIMETYPE_AUDIO_AAC -> "m4a"
                MediaFormat.MIMETYPE_AUDIO_OPUS -> "ogg"
                MediaFormat.MIMETYPE_AUDIO_VORBIS -> "webm"
                else -> throw CoreError("This device cannot extract $mime into a supported audio container")
            }
        }
        throw CoreError("No audio track in ${file.name}")
    }

    /** `shift` moves the file's own clock (microseconds) to the whole video's, or to the cut's. */
    private class Src(val ex: MediaExtractor, val tracks: MutableMap<Int, Int> = mutableMapOf(), var video: Int = -1, var shift: Long = 0) {
        val time get() = ex.sampleTime + shift
    }

    /** Move every source's clock so that zero is the last keyframe at or before the cut's start, and return that moment. */
    private fun align(srcs: List<Src>, cut: Cut): Long {
        val start = (cut.start * 1e6).toLong()
        var key: Long? = null
        var last = 0L
        for ((i, s) in srcs.withIndex()) {
            cut.starts?.let { s.shift = (it[i] * 1e6).toLong() - s.ex.sampleTime }
            while (s.ex.sampleTrackIndex >= 0) {
                val t = s.time
                last = maxOf(last, t)
                if (s.ex.sampleTrackIndex == s.video && t <= start && s.ex.sampleFlags and MediaExtractor.SAMPLE_FLAG_SYNC != 0) key = maxOf(key ?: t, t)
                s.ex.advance()
            }
            s.ex.seekTo(0, MediaExtractor.SEEK_TO_PREVIOUS_SYNC)
        }
        if (last <= start) throw CoreError("the part begins after the end")
        // Without a keyframe before the start, the picture begins with the file.
        val zero = key ?: if (srcs.any { it.video >= 0 }) srcs.minOf { it.time } else start
        srcs.forEach { it.shift -= zero }
        return zero
    }

    /**
     * Copy matching tracks into one container. An empty prefix selects all audio and video tracks. With a
     * [cut] only that part, from the keyframe before it; returns where it begins, in seconds.
     */
    fun mux(inputs: List<Pair<File, String>>, out: File, format: Int, firstTrackOnly: Boolean = false, cut: Cut? = null): Double? {
        val muxer = MediaMuxer(out.path, format)
        val srcs = mutableListOf<Src>()
        try {
            var maxSize = 1 shl 20
            for ((file, prefix) in inputs) {
                val ex = MediaExtractor()
                val src = Src(ex)
                srcs += src
                ex.setDataSource(file.path)
                for (i in 0 until ex.trackCount) {
                    val f = ex.getTrackFormat(i)
                    val mime = f.getString(MediaFormat.KEY_MIME) ?: continue
                    val matches = if (prefix.isEmpty()) mime.startsWith("video/") || mime.startsWith("audio/") else mime.startsWith(prefix)
                    if (matches && (!firstTrackOnly || src.tracks.isEmpty())) {
                        ex.selectTrack(i)
                        if (f.containsKey(MediaFormat.KEY_MAX_INPUT_SIZE)) maxSize = maxOf(maxSize, f.getInteger(MediaFormat.KEY_MAX_INPUT_SIZE))
                        src.tracks[i] = muxer.addTrack(f)
                        if (mime.startsWith("video/")) src.video = i
                    }
                }
                if (src.tracks.isEmpty()) throw CoreError("no ${prefix.ifEmpty { "media" }} track in ${file.name}")
            }
            val zero = cut?.let { align(srcs, it) }
            val end = cut?.end?.let { (it * 1e6).toLong() - zero!! } ?: Long.MAX_VALUE
            val ended = mutableSetOf<Int>()
            muxer.start()
            val buf = ByteBuffer.allocateDirect(maxOf(maxSize, 4 shl 20))
            val info = MediaCodec.BufferInfo()
            while (true) {
                // Interleave by timestamp so players can stream the result.
                val s = srcs.filter { it.ex.sampleTrackIndex >= 0 }.minByOrNull { it.time } ?: break
                val track = s.tracks.getValue(s.ex.sampleTrackIndex)
                if (cut != null) {
                    // Samples come in decoding order, so a track cut at any of them still plays.
                    if (s.time >= end) ended += track
                    if (ended.size == srcs.sumOf { it.tracks.size }) break
                    if (track in ended || s.time < 0) {
                        s.ex.advance()
                        continue
                    }
                }
                val size = s.ex.readSampleData(buf, 0)
                if (size < 0) throw CoreError("Could not read a media sample")
                val flags = if (s.ex.sampleFlags and MediaExtractor.SAMPLE_FLAG_SYNC != 0) MediaCodec.BUFFER_FLAG_KEY_FRAME else 0
                info.set(0, size, s.time, flags)
                muxer.writeSampleData(track, buf, info)
                s.ex.advance()
            }
            muxer.stop()
            return zero?.let { it / 1e6 }
        } finally {
            runCatching { muxer.release() }
            srcs.forEach { it.ex.release() }
        }
    }
}
