package dev.download.app

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class ThumbsTest {
    @get:Rule val tmp = TemporaryFolder()

    @Test fun theLongestUnusedPicturesGoFirst() {
        for (i in 1..5) File(tmp.root, "$i").apply { writeBytes(ByteArray(100)) }.setLastModified(i * 10_000L)
        File(tmp.root, "1").setLastModified(90_000L) // used again
        Thumbs.trim(tmp.root, 250)
        assertEquals(setOf("1", "5"), tmp.root.list()!!.toSet())
    }
}
