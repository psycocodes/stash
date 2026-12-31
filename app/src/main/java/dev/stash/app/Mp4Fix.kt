package dev.stash.app

import java.io.File
import java.io.RandomAccessFile

/**
 * In-place edits to MP4 files, for what Android reads from them. X's muxer ("Twitter-vork") writes `ctts` with flags = 1;
 * the spec requires 0 and MediaExtractor/MediaMetadataRetriever then drop the whole video track.
 */
internal object Mp4Fix {
    private val containers = setOf("moov", "trak", "mdia", "minf", "stbl")

    /** Zero the reserved flags of every `ctts` box. Returns how many boxes were changed; touches nothing else. */
    fun clearCttsFlags(file: File): Int = RandomAccessFile(file, "rw").use { f ->
        var changed = 0
        walk(f, 0L, f.length(), 0) { type, depth, payload, size ->
            if (type == "ctts" && depth == 5 && size >= 8) {
                f.seek(payload + 1)
                val flags = ByteArray(3).also { f.readFully(it) }
                if (flags.any { it != 0.toByte() }) {
                    f.seek(payload + 1)
                    f.write(ByteArray(3))
                    changed++
                }
            }
        }
        changed
    }

    /**
     * Date the movie [unixSeconds]. Galleries and share pickers sort by this date, and sites leave it blank
     * or old; Android takes it from the file only, so it cannot be set through MediaStore.
     */
    fun setCreated(file: File, unixSeconds: Long) = RandomAccessFile(file, "rw").use { f ->
        val time = unixSeconds + 2_082_844_800L // MP4 counts from 1904
        walk(f, 0L, f.length(), 0) { type, depth, payload, size ->
            if (type == "mvhd" && depth == 1 && size >= 20) {
                f.seek(payload)
                val wide = f.readByte() == 1.toByte()
                f.seek(payload + 4)
                repeat(2) { if (wide) f.writeLong(time) else f.writeInt(time.toInt()) } // created, modified
            }
        }
    }

    /** Calls [visit] with the type, depth, payload position and payload size of each box; stops at a malformed one. */
    private fun walk(f: RandomAccessFile, from: Long, to: Long, depth: Int, visit: (String, Int, Long, Long) -> Unit) {
        var at = from
        while (to - at >= 8) {
            f.seek(at)
            val size32 = f.readInt().toLong() and 0xffffffffL
            val type = ByteArray(4).also { f.readFully(it) }.toString(Charsets.ISO_8859_1)
            val header = if (size32 == 1L) 16L else 8L
            val size = when (size32) {
                0L -> to - at
                1L -> if (to - at >= 16) f.readLong() else return
                else -> size32
            }
            if (size < header || size > to - at) return // malformed: leave the rest untouched
            if (type in containers && depth < 5) walk(f, at + header, at + size, depth + 1, visit)
            else visit(type, depth, at + header, size - header)
            at += size
        }
    }
}
