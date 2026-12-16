package dev.download.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ShareSnapshotTest {
    @Test fun totalOnlyIncludesKnownSizes() {
        assertEquals(12L, totalSize(listOf(5L, 7L)))
        assertEquals(0L, totalSize(listOf(0L)))
        assertNull(totalSize(emptyList()))
        assertNull(totalSize(listOf(5L, null)))
        assertNull(totalSize(listOf(Long.MAX_VALUE, 1L)))
    }

    @Test fun choiceMatchesTypedOptions() {
        val settings = ShareSettings(maxHeight = 720, compat = true, subtitles = false, embedThumbnail = true)
        val video = ShareChoice("video", 720, true, 123L, "mp4")
        val audio = ShareChoice("audio", null, false, null, "opus")
        assertTrue(video.matches(settings))
        assertFalse(video.matches(settings.copy(compat = false)))
        assertFalse(video.matches(settings.copy(maxHeight = 1080)))
        val audioSettings = audio.applyTo(settings)
        assertEquals(settings.copy(mode = "audio", maxHeight = null, compat = false), audioSettings)
        assertTrue(audio.matches(audioSettings.copy(maxHeight = 720)))
    }

    @Test(expected = CoreError::class)
    fun unsupportedOptionsAreRejected() {
        ShareSettings(maxHeight = 5000).validate()
    }
}
