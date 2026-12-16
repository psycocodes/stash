package dev.download.app

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.ByteArrayOutputStream
import java.io.DataOutputStream
import java.io.File
import java.io.IOException
import java.nio.ByteBuffer

class Mp4CoverTest {
    @get:Rule val tmp = TemporaryFolder()

    private val ftyp = atom("ftyp", bytes("isom"), integer(512), bytes("isom"))
    private val media = atom("mdat", ByteArray(24) { it.toByte() })
    private val jpeg = byteArrayOf(0xff.toByte(), 0xd8.toByte(), 33, 45, 0xff.toByte(), 0xd9.toByte())
    private val title = atom("©nam", atom("data", integer(1), integer(0), bytes("Existing title")))

    @Test fun fastStartMediaAndOffsetsStayInPlace() {
        val moov = movie(ftyp.size + movie(0).size + 8)
        val source = input("source.mp4", ftyp + moov + media)
        val original = source.readBytes()
        val output = destination("cover.mp4")

        Mp4Cover.write(source, output, jpeg)

        val edited = output.readBytes()
        val lastOriginalByte = original.size
        assertArrayEquals(original, source.readBytes())
        assertEquals(moov.size, ByteBuffer.wrap(edited, ftyp.size, 4).int)
        assertArrayEquals(bytes("free"), edited.copyOfRange(ftyp.size + 4, ftyp.size + 8))
        assertArrayEquals(media, edited.copyOfRange(lastOriginalByte - media.size, lastOriginalByte))
        assertArrayEquals(bytes("moov"), edited.copyOfRange(lastOriginalByte + 4, lastOriginalByte + 8))
        val thumbnail = edited.indexOf(jpeg)
        assertEquals(13, ByteBuffer.wrap(edited, thumbnail - 8, 4).int)
        assertEquals(0, ByteBuffer.wrap(edited, thumbnail - 4, 4).int)
        assertEquals(1, edited.occurrences(bytes("covr")))
        assertEquals(1, edited.occurrences(title))
        val expectedOffset = ftyp.size + moov.size + 8
        assertEquals(expectedOffset, ByteBuffer.wrap(edited, edited.indexOf(bytes("stco")) + 12, 4).int)
    }

    @Test fun replacesExistingCoverAndPreservesMetadata() {
        val original = input("source.m4a", ftyp + media + movie(ftyp.size + 8, longOffset = true))
        val once = destination("once.m4a")
        val twice = destination("twice.m4a")
        val replacement = jpeg.clone().apply { this[2] = 88 }

        Mp4Cover.write(original, once, jpeg)
        Mp4Cover.write(once, twice, replacement)

        val edited = twice.readBytes()
        assertEquals(0, edited.occurrences(jpeg))
        assertEquals(1, edited.occurrences(replacement))
        assertEquals(1, edited.occurrences(title))
        assertArrayEquals(media, edited.copyOfRange(ftyp.size, ftyp.size + media.size))
        assertEquals((ftyp.size + 8).toLong(), ByteBuffer.wrap(edited, edited.indexOf(bytes("co64")) + 12, 8).long)
    }

    @Test fun rejectsFragmentedUnknownAndTruncatedFiles() {
        val plain = ftyp + media + movie(ftyp.size + 8)
        val unsupported = listOf(
            plain + atom("moof"),
            plain + atom("uuid"),
            plain + integer(0) + bytes("mdat"),
            plain.copyOf(plain.size - 1),
            ftyp + media + movie(2),
            ftyp + media + movie(ftyp.size + 8, externalReference = true),
        )
        unsupported.forEachIndexed { index, contents ->
            val source = input("bad-$index.mp4", contents)
            val output = destination("bad-cover-$index.mp4")
            assertThrows(IOException::class.java) { Mp4Cover.write(source, output, jpeg) }
            assertFalse(output.exists())
            assertArrayEquals(contents, source.readBytes())
        }
    }

    @Test fun refusesInvalidImageAndExistingDestination() {
        val original = ftyp + media + movie(ftyp.size + 8)
        val source = input("input.mp4", original)
        val output = destination("output.mp4")
        assertThrows(IllegalArgumentException::class.java) { Mp4Cover.write(source, output, byteArrayOf(1, 2, 3, 4)) }
        assertFalse(output.exists())
        assertThrows(IllegalArgumentException::class.java) { Mp4Cover.write(source, source, jpeg) }
        assertArrayEquals(original, source.readBytes())
        val sentinel = bytes("keep")
        output.writeBytes(sentinel)
        assertThrows(IllegalArgumentException::class.java) { Mp4Cover.write(source, output, jpeg) }
        assertArrayEquals(sentinel, output.readBytes())
    }

    private fun movie(offset: Int, longOffset: Boolean = false, externalReference: Boolean = false): ByteArray {
        val hdlr = atom("hdlr", ByteArray(8), bytes("mdirappl"), ByteArray(9))
        val udta = atom("udta", atom("meta", integer(0), hdlr, atom("ilst", title)))
        val offsets = if (longOffset) atom("co64", integer(0), integer(1), integer(0), integer(offset))
            else atom("stco", integer(0), integer(1), integer(offset))
        val url = atom("url ", integer(if (externalReference) 0 else 1))
        val dinf = atom("dinf", atom("dref", integer(0), integer(1), url))
        val trak = atom("trak", atom("mdia", atom("minf", dinf, atom("stbl", offsets))))
        return atom("moov", atom("mvhd"), trak, udta)
    }

    private fun atom(name: String, vararg content: ByteArray): ByteArray = ByteArrayOutputStream().apply {
        DataOutputStream(this).use { data ->
            data.writeInt(8 + content.sumOf { it.size })
            data.writeBytes(name)
            content.forEach(data::write)
        }
    }.toByteArray()

    private fun integer(value: Int) = ByteBuffer.allocate(4).putInt(value).array()
    private fun bytes(value: String) = value.toByteArray(Charsets.ISO_8859_1)
    private fun input(name: String, bytes: ByteArray) = tmp.newFile(name).apply { writeBytes(bytes) }
    private fun destination(name: String) = File(tmp.root, name)

    private fun ByteArray.indexOf(value: ByteArray): Int =
        (0..size - value.size).firstOrNull { start -> value.indices.all { this[start + it] == value[it] } } ?: -1

    private fun ByteArray.occurrences(value: ByteArray): Int =
        (0..size - value.size).count { start -> value.indices.all { this[start + it] == value[it] } }
}
