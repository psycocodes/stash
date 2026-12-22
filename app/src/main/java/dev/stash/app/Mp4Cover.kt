package dev.download.app

import java.io.DataOutputStream
import java.io.File
import java.io.IOException
import java.io.RandomAccessFile

/** Adds an iTunes JPEG cover to an ordinary, self-contained MP4 or M4A file. */
internal object Mp4Cover {
    private const val MAX_COVER = 8 * 1024 * 1024
    private const val MAX_MOOV = 16 * 1024 * 1024
    private const val MAX_TOP_LEVEL_ATOMS = 4096
    private const val MAX_METADATA_ATOMS = 65536
    private val topLevel = setOf("ftyp", "mdat", "moov", "free", "skip", "wide")
    private val mp4Brands = setOf("isom", "iso2", "iso3", "iso4", "iso5", "iso6", "iso7", "iso8", "iso9", "mp41", "mp42", "avc1", "M4A ", "M4V ")

    fun write(source: File, destination: File, jpeg: ByteArray) {
        require(jpeg.size in 4..MAX_COVER &&
            jpeg[0] == 0xff.toByte() && jpeg[1] == 0xd8.toByte() &&
            jpeg[jpeg.size - 2] == 0xff.toByte() && jpeg.last() == 0xd9.toByte()) {
            "Cover must be a JPEG no larger than 8 MiB"
        }
        require(source.canonicalFile != destination.canonicalFile && (!destination.exists() || destination.length() == 0L)) {
            "Cover output must be a separate, empty file"
        }

        RandomAccessFile(source, "r").use { input ->
            val length = input.length()
            val layout = readLayout(input, length)
            val original = layout.movie
            val raw = ByteArray((original.end - original.payload).toInt())
            input.seek(original.payload)
            input.readFully(raw)
            val reader = Movie(raw, layout.media)
            val moov = reader.withCover(jpeg)
            val buffer = ByteArray(64 * 1024)
            DataOutputStream(destination.outputStream().buffered(buffer.size)).use { output ->
                copy(input, output, buffer, 0L, original.start)
                // Keeping the original extent as free leaves every media chunk at its original offset.
                val freeSize = (original.end - original.start).toInt()
                output.writeInt(freeSize)
                output.writeBytes("free")
                buffer.fill(0)
                var padding = freeSize - 8
                while (padding > 0) {
                    val n = minOf(padding, buffer.size)
                    output.write(buffer, 0, n)
                    padding -= n
                }
                copy(input, output, buffer, original.end, length - original.end)
                moov.write(output)
            }
        }
    }

    private fun checked(ok: Boolean, reason: String) {
        if (!ok) throw IOException(reason)
    }

    private data class FileAtom(val start: Long, val payload: Long, val end: Long)

    private data class Layout(val movie: FileAtom, val media: List<LongRange>)

    private fun readLayout(input: RandomAccessFile, length: Long): Layout {
        var ftyp = false
        var movie: FileAtom? = null
        val media = mutableListOf<LongRange>()
        var start = 0L
        var count = 0
        while (start < length) {
            checked(length - start >= 8 && ++count <= MAX_TOP_LEVEL_ATOMS, "Malformed MP4 file layout")
            input.seek(start)
            val size32 = input.readInt().toLong() and 0xffffffffL
            val type = readType(input)
            checked(type in topLevel, "Unsupported MP4 top-level box: $type")
            val header = if (size32 == 1L) 16L else 8L
            checked(length - start >= header, "Truncated MP4 box header")
            val size = if (size32 == 1L) input.readLong() else size32
            checked(size in header..(length - start), "Invalid MP4 box size")
            val atom = FileAtom(start, start + header, start + size)
            when (type) {
                "ftyp" -> {
                    checked(!ftyp && size in (header + 8)..4096 && (size - header) % 4 == 0L, "Invalid MP4 file type")
                    val major = readType(input)
                    input.readInt() // Minor version.
                    var compatible = major in mp4Brands
                    while (input.filePointer < atom.end) {
                        if (readType(input) in mp4Brands) compatible = true
                    }
                    checked(compatible && major != "qt  ", "Unsupported MP4 file type")
                    ftyp = true
                }
                "moov" -> {
                    checked(movie == null && size in (header + 8)..MAX_MOOV.toLong(), "Missing, duplicate or oversized MP4 movie metadata")
                    movie = atom
                }
                "mdat" -> if (atom.payload < atom.end) media += atom.payload until atom.end
            }
            start = atom.end
        }
        checked(ftyp && media.isNotEmpty(), "Missing MP4 file type or media")
        return Layout(movie ?: throw IOException("Missing MP4 movie metadata"), media)
    }

    private fun readType(input: RandomAccessFile): String =
        ByteArray(4).also { input.readFully(it) }.toString(Charsets.ISO_8859_1)

    private fun copy(input: RandomAccessFile, output: DataOutputStream, buffer: ByteArray, start: Long, size: Long) {
        input.seek(start)
        var remaining = size
        while (remaining > 0) {
            val count = minOf(remaining, buffer.size.toLong()).toInt()
            input.readFully(buffer, 0, count)
            output.write(buffer, 0, count)
            remaining -= count
        }
    }

    private data class Atom(val type: String, val start: Int, val payload: Int, val end: Int)

    private data class Part(val size: Int, val write: (DataOutputStream) -> Unit)

    private fun bytes(data: ByteArray) = Part(data.size) { it.write(data) }

    private fun atom(type: String, parts: List<Part>): Part {
        val size = parts.sumOf { it.size } + 8
        return Part(size) { output ->
            output.writeInt(size)
            output.writeBytes(type)
            parts.forEach { it.write(output) }
        }
    }

    private class Movie(private val raw: ByteArray, private val media: List<LongRange>) {
        private var parsedAtoms = 0
        private val padding = setOf("free", "skip", "wide")
        private val metaChildren = setOf("hdlr", "keys", "ilst")
        private val tableChildren = setOf("stsd", "stts", "ctts", "cslg", "stss", "stps", "stsc", "stsz", "stz2",
            "stco", "co64", "sdtp", "sbgp", "sgpd", "subs", "padb", "stdp")

        fun withCover(jpeg: ByteArray): Part {
            val parts = children(0, raw.size, setOf("mvhd", "trak", "udta", "meta", "iods"))
            val user = member(parts, "udta")
            val cover = atom("covr", listOf(atom("data", listOf(bytes(byteArrayOf(0, 0, 0, 13, 0, 0, 0, 0)), bytes(jpeg)))))
            val tracks = parts.filter { it.type == "trak" }
            checked(member(parts, "mvhd") != null && tracks.isNotEmpty(), "Invalid MP4 movie metadata")
            tracks.forEach(::checkTrack)
            member(parts, "meta")?.let { metadata(it) }
            val udta = withUserData(user, cover)
            return atom("moov", replacing(parts, "udta", udta))
        }

        private fun withUserData(user: Atom?, cover: Part): Part {
            val parts = user?.let { children(it.payload, it.end) }.orEmpty()
            val oldMeta = member(parts, "meta")
            val content = oldMeta?.let { metadata(it) }.orEmpty()
            val handler = member(content, "hdlr")
            if (handler != null) checked(type(handler.payload + 8) == "mdir", "Unsupported MP4 user metadata handler")
            checked(member(content, "keys") == null, "Unsupported keyed MP4 user metadata")
            val oldList = member(content, "ilst")?.let { children(it.payload, it.end) }.orEmpty()
            val ilst = atom("ilst", replacing(oldList, "covr", cover))
            val meta = atom("meta", buildList {
                add(bytes(ByteArray(4))) // FullBox version and flags.
                if (handler == null) {
                    add(atom("hdlr", listOf(bytes(ByteArray(8)), bytes("mdirappl".toByteArray(Charsets.US_ASCII)), bytes(ByteArray(9)))))
                }
                addAll(replacing(content, "ilst", ilst))
            })
            return atom("udta", replacing(parts, "meta", meta))
        }

        private fun metadata(meta: Atom): List<Atom> {
            checked(meta.end - meta.payload >= 4 && int(meta.payload) == 0, "Unsupported MP4 metadata version")
            val parts = children(meta.payload + 4, meta.end, metaChildren)
            val hdlr = member(parts, "hdlr") ?: throw IOException("Missing MP4 metadata handler")
            checked(hdlr.end - hdlr.payload >= 24 && type(hdlr.payload + 8) in setOf("mdir", "mdta"), "Unknown MP4 metadata handler")
            return parts
        }

        private fun checkTrack(track: Atom) {
            val parts = children(track.payload, track.end, setOf("tkhd", "edts", "tref", "mdia", "udta", "meta", "tapt"))
            val mdia = member(parts, "mdia") ?: throw IOException("Missing MP4 track media")
            val media = children(mdia.payload, mdia.end, setOf("mdhd", "hdlr", "minf", "elng"))
            val minf = member(media, "minf") ?: throw IOException("Missing MP4 media information")
            val info = children(minf.payload, minf.end, setOf("vmhd", "smhd", "hmhd", "nmhd", "dinf", "stbl", "gmhd"))
            val dinf = member(info, "dinf") ?: throw IOException("Missing MP4 data information")
            checkReferences(dinf)
            val stbl = member(info, "stbl") ?: throw IOException("Missing MP4 sample table")
            val table = children(stbl.payload, stbl.end, tableChildren)
            val stco = member(table, "stco")
            val co64 = member(table, "co64")
            checked((stco == null) != (co64 == null), "Invalid MP4 chunk offsets")
            if (stco != null) checkOffsets(stco, 4) else if (co64 != null) checkOffsets(co64, 8)
        }

        private fun checkReferences(dinf: Atom) {
            val refs = children(dinf.payload, dinf.end, setOf("dref"))
            val dref = member(refs, "dref") ?: throw IOException("Missing MP4 data references")
            checked(dref.end - dref.payload >= 8 && int(dref.payload) == 0, "Malformed MP4 data references")
            val items = children(dref.payload + 8, dref.end, setOf("url "))
            checked(items.isNotEmpty() && items.size == int(dref.payload + 4), "Malformed MP4 data references")
            checked(items.all { it.type == "url " && it.end - it.payload == 4 && int(it.payload) == 1 },
                "Unsupported external MP4 media reference")
        }

        private fun checkOffsets(box: Atom, stride: Int) {
            val payloadSize = box.end - box.payload
            checked(payloadSize >= 8 && (payloadSize - 8) % stride == 0 &&
                int(box.payload + 4) == (payloadSize - 8) / stride, "Malformed MP4 chunk offsets")
            var p = box.payload + 8
            while (p < box.end) {
                val offset = if (stride == 4) int(p).toLong() and 0xffffffffL else long(p)
                checked(inMedia(offset), "MP4 chunk points outside the file's media data")
                p += stride
            }
        }

        private fun inMedia(offset: Long): Boolean {
            if (media.size == 1) return offset in media[0]
            val index = media.binarySearch { range ->
                when {
                    offset < range.first -> 1
                    offset > range.last -> -1
                    else -> 0
                }
            }
            return index >= 0
        }

        private fun member(parts: List<Atom>, name: String): Atom? {
            var result: Atom? = null
            for (part in parts) if (part.type == name) {
                checked(result == null, "Duplicate MP4 box: $name")
                result = part
            }
            return result
        }

        private fun replacing(parts: List<Atom>, remove: String, replacement: Part): List<Part> = buildList {
            var written = false
            for (part in parts) {
                if (part.type == remove) {
                    if (!written) add(replacement)
                    written = true
                } else {
                    add(Part(part.end - part.start) { it.write(raw, part.start, part.end - part.start) })
                }
            }
            if (!written) add(replacement)
        }

        private fun children(start: Int, end: Int, allowed: Set<String>? = null): List<Atom> = buildList {
            var p = start
            while (p < end) {
                checked(end - p >= 8 && ++parsedAtoms <= MAX_METADATA_ATOMS, "Malformed MP4 box layout")
                val size32 = int(p).toLong() and 0xffffffffL
                val name = type(p + 4)
                checked(allowed == null || name in allowed || name in padding, "Unsupported MP4 box: $name")
                val header = if (size32 == 1L) 16 else 8
                checked(end - p >= header, "Truncated MP4 box header")
                val size = if (size32 == 1L) long(p + 8) else size32
                checked(size in header.toLong()..(end - p).toLong(), "Invalid MP4 box size")
                val next = p + size.toInt()
                add(Atom(name, p, p + header, next))
                p = next
            }
        }

        private fun type(p: Int) = String(raw, p, 4, Charsets.ISO_8859_1)

        private fun int(p: Int): Int =
            ((raw[p].toInt() and 255) shl 24) or ((raw[p + 1].toInt() and 255) shl 16) or
                ((raw[p + 2].toInt() and 255) shl 8) or (raw[p + 3].toInt() and 255)

        private fun long(p: Int) = (int(p).toLong() shl 32) or (int(p + 4).toLong() and 0xffffffffL)
    }
}
