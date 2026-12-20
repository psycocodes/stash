package dev.download.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertArrayEquals
import org.junit.Test
import java.io.ByteArrayOutputStream
import java.io.DataOutputStream
import java.io.File

class Mp4FixTest {
    private fun box(type: String, vararg body: ByteArray): ByteArray {
        val content = body.fold(ByteArray(0)) { a, b -> a + b }
        val out = ByteArrayOutputStream()
        DataOutputStream(out).apply { writeInt(8 + content.size); writeBytes(type); write(content) }
        return out.toByteArray()
    }

    private fun movie(cttsFlags: Int): ByteArray {
        val ctts = box("ctts", byteArrayOf(0, 0, 0, cttsFlags.toByte(), 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 17))
        val stbl = box("stbl", box("stts", ByteArray(8)), ctts)
        val moov = box("moov", box("mvhd", ByteArray(100)), box("trak", box("mdia", box("minf", stbl))))
        return box("ftyp", "iso5".toByteArray(), ByteArray(4)) + moov + box("mdat", ByteArray(16) { 7 })
    }

    @Test
    fun clearsCttsFlagsAndNothingElse() {
        val f = File.createTempFile("mp4fix", ".mp4").apply { deleteOnExit(); writeBytes(movie(1)) }
        assertEquals(1, Mp4Fix.clearCttsFlags(f))
        assertArrayEquals(movie(0), f.readBytes())
        assertEquals(0, Mp4Fix.clearCttsFlags(f))
    }

    @Test
    fun leavesMalformedFilesAlone() {
        val bad = movie(1).copyOf(40)
        val f = File.createTempFile("mp4fix", ".mp4").apply { deleteOnExit(); writeBytes(bad) }
        assertEquals(0, Mp4Fix.clearCttsFlags(f))
        assertArrayEquals(bad, f.readBytes())
    }
}
