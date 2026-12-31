package dev.stash.app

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

    @Test
    fun datesTheMovieAndNothingElse() {
        fun file(mvhd: ByteArray) = box("ftyp", ByteArray(8)) + box("moov", box("mvhd", mvhd)) + box("mdat", ByteArray(16) { 7 })
        fun dated(version: Int, write: DataOutputStream.() -> Unit): ByteArray {
            val out = ByteArrayOutputStream()
            DataOutputStream(out).apply { write(byteArrayOf(version.toByte(), 0, 0, 0)); write() }
            return out.toByteArray().copyOf(112)
        }
        val time = 1_798_111_200L + 2_082_844_800L
        for ((blank, want) in listOf(
            dated(0) {} to dated(0) { writeInt(time.toInt()); writeInt(time.toInt()) },
            dated(1) {} to dated(1) { writeLong(time); writeLong(time) },
        )) {
            val f = File.createTempFile("mp4fix", ".mp4").apply { deleteOnExit(); writeBytes(file(blank)) }
            Mp4Fix.setCreated(f, 1_798_111_200L)
            assertArrayEquals(file(want), f.readBytes())
        }
    }
}
