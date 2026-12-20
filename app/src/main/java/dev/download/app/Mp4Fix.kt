package dev.download.app

import java.io.File
import java.io.RandomAccessFile

/**
 * In-place repairs Android's MP4 parser needs. X's muxer ("Twitter-vork") writes `ctts` with flags = 1;
 * the spec requires 0 and MediaExtractor/MediaMetadataRetriever then drop the whole video track.
 */
internal object Mp4Fix {
    private val containers = setOf("moov", "trak", "mdia", "minf", "stbl")

    /** Zero the reserved flags of every `ctts` box. Returns how many boxes were changed; touches nothing else. */
    fun clearCttsFlags(file: File): Int = RandomAccessFile(file, "rw").use { f -> walk(f, 0L, f.length(), 0) }

    private fun walk(f: RandomAccessFile, from: Long, to: Long, depth: Int): Int {
        var changed = 0
        var at = from
        while (to - at >= 8) {
            f.seek(at)
            val size32 = f.readInt().toLong() and 0xffffffffL
            val type = ByteArray(4).also { f.readFully(it) }.toString(Charsets.ISO_8859_1)
            val header = if (size32 == 1L) 16L else 8L
            val size = when (size32) {
                0L -> to - at
                1L -> if (to - at >= 16) f.readLong() else return changed
                else -> size32
            }
            if (size < header || size > to - at) return changed // malformed: stop, leave the rest untouched
            val payload = at + header
            when {
                type == "ctts" && depth == 5 && size >= header + 8 -> {
                    f.seek(payload + 1)
                    val flags = ByteArray(3).also { f.readFully(it) }
                    if (flags.any { it != 0.toByte() }) {
                        f.seek(payload + 1)
                        f.write(ByteArray(3))
                        changed++
                    }
                }
                type in containers && depth < 5 -> changed += walk(f, payload, at + size, depth + 1)
            }
            at += size
        }
        return changed
    }
}
