package dev.stash.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.time.ZoneId
import java.time.ZonedDateTime

class StashTimingTest {
    @Test fun parsesSecondsMinutesAndHours() {
        assertEquals(0.0, parseTimingSeconds("0")!!, 0.0)
        assertEquals(90.0, parseTimingSeconds("90")!!, 0.0)
        assertEquals(90.0, parseTimingSeconds("  90 ")!!, 0.0)
        assertEquals(90.0, parseTimingSeconds("1:30")!!, 0.0)
        assertEquals(750.0, parseTimingSeconds("12:30")!!, 0.0)
        assertEquals(1085.0, parseTimingSeconds("18:05")!!, 0.0)
        assertEquals(3723.0, parseTimingSeconds("1:02:03")!!, 0.0)
        assertEquals(3723.0, parseTimingSeconds("01:02:03")!!, 0.0)
        assertEquals(2530.0, parseTimingSeconds("42:10")!!, 0.0)
    }

    @Test fun rejectsInvalidTimes() {
        assertNull(parseTimingSeconds(""))
        assertNull(parseTimingSeconds("   "))
        assertNull(parseTimingSeconds("-5"))
        assertNull(parseTimingSeconds("1:60"))
        assertNull(parseTimingSeconds("1:60:00"))
        assertNull(parseTimingSeconds("1:02:60"))
        assertNull(parseTimingSeconds("1:2:3:4"))
        assertNull(parseTimingSeconds("abc"))
        assertNull(parseTimingSeconds("1:ab"))
        assertNull(parseTimingSeconds(":30"))
        assertNull(parseTimingSeconds("10:"))
        assertNull(parseTimingSeconds("700000"))
    }

    @Test fun formatsPartRangeAndSummary() {
        assertFalse(isPartActive(null, null, 2530L))
        assertFalse(isPartActive(0.0, 2530.0, 2530L))
        assertNull(formatPartRange(null, null, 2530L))
        assertNull(formatPartRange(0.0, 2530.0, 2530L))
        assertEquals("The whole video will be saved", partSummaryText(null, null, 2530L))

        assertTrue(isPartActive(750.0, 1085.0, 2530L))
        assertEquals("12:30\u201318:05", formatPartRange(750.0, 1085.0, 2530L))
        assertEquals("5:35 of 42:10 will be saved", partSummaryText(750.0, 1085.0, 2530L))
        assertEquals("1:02:03\u20131:05:00", formatPartRange(3723.0, 3900.0, 4000L))
        assertEquals("12:30\u201342:10", formatPartRange(750.0, null, 2530L))
    }

    @Test fun estimatesPartSizeProportionally() {
        assertNull(estimatePartBytes(null, 750.0, 1085.0, 2530L))
        assertEquals(320_000_000L, estimatePartBytes(320_000_000L, null, null, 2530L))
        val partBytes = estimatePartBytes(320_000_000L, 750.0, 1085.0, 2530L)!!
        assertEquals(42_371_542L, partBytes)
        assertEquals(160_000_000L, estimatePartBytes(320_000_000L, 0.0, 1265.0, 2530L))
    }

    @Test fun partEligibilityMatchesRequirements() {
        assertTrue(canChoosePart(ShareKind.VIDEO, isGif = false, mediaKind = ShareMediaKind.VIDEO, fixed = false, duration = 2530L))
        assertTrue(canChoosePart(ShareKind.VIDEO, isGif = false, mediaKind = ShareMediaKind.AUDIO, fixed = false, duration = 180L))

        assertFalse(canChoosePart(ShareKind.PLAYLIST, isGif = false, mediaKind = ShareMediaKind.VIDEO, fixed = false, duration = 2530L))
        assertFalse(canChoosePart(ShareKind.LINKS, isGif = false, mediaKind = ShareMediaKind.VIDEO, fixed = false, duration = 2530L))
        assertFalse(canChoosePart(ShareKind.FILE, isGif = false, mediaKind = ShareMediaKind.VIDEO, fixed = true, duration = 2530L))
        assertFalse(canChoosePart(ShareKind.LIVE, isGif = false, mediaKind = ShareMediaKind.VIDEO, fixed = true, duration = 2530L))
        assertFalse(canChoosePart(ShareKind.VIDEO, isGif = true, mediaKind = ShareMediaKind.GIF, fixed = false, duration = 10L))
        assertFalse(canChoosePart(ShareKind.VIDEO, isGif = false, mediaKind = ShareMediaKind.PHOTO, fixed = false, duration = 10L))
        assertFalse(canChoosePart(ShareKind.VIDEO, isGif = false, mediaKind = ShareMediaKind.VIDEO, fixed = false, duration = null))
        assertFalse(canChoosePart(ShareKind.VIDEO, isGif = false, mediaKind = ShareMediaKind.VIDEO, fixed = false, duration = 0L))
    }

    @Test fun nextTwentyThreeComputesNextOccurrence() {
        val zone = ZoneId.of("UTC")
        val morning = ZonedDateTime.of(2026, 12, 22, 14, 0, 0, 0, zone).toEpochSecond()
        val expectedToday = ZonedDateTime.of(2026, 12, 22, 23, 0, 0, 0, zone).toEpochSecond()
        assertEquals(expectedToday, nextTwentyThreeEpochSeconds(morning, zone))

        val exact = ZonedDateTime.of(2026, 12, 22, 23, 0, 0, 0, zone).toEpochSecond()
        val expectedTomorrow = ZonedDateTime.of(2026, 12, 23, 23, 0, 0, 0, zone).toEpochSecond()
        assertEquals(expectedTomorrow, nextTwentyThreeEpochSeconds(exact, zone))

        val late = ZonedDateTime.of(2026, 12, 22, 23, 30, 0, 0, zone).toEpochSecond()
        assertEquals(expectedTomorrow, nextTwentyThreeEpochSeconds(late, zone))
    }

    @Test fun stopPresetsEmitCorrectEngineTiming() {
        val zone = ZoneId.of("UTC")
        val now = ZonedDateTime.of(2026, 12, 22, 14, 0, 0, 0, zone).toEpochSecond()
        assertEquals(null to null, StopPreset.NONE.toEngineTiming(now, zone))
        assertEquals(1800L to null, StopPreset.MIN_30.toEngineTiming(now, zone))
        assertEquals(3600L to null, StopPreset.HOUR_1.toEngineTiming(now, zone))
        assertEquals(7200L to null, StopPreset.HOUR_2.toEngineTiming(now, zone))
        val expectedAt = ZonedDateTime.of(2026, 12, 22, 23, 0, 0, 0, zone).toEpochSecond()
        assertEquals(null to expectedAt, StopPreset.AT_23.toEngineTiming(now, zone))

        assertEquals(StopPreset.NONE, StopPreset.fromSettings(ShareSettings()))
        assertEquals(StopPreset.MIN_30, StopPreset.fromSettings(ShareSettings(stopAfter = 1800L)))
        assertEquals(StopPreset.HOUR_1, StopPreset.fromSettings(ShareSettings(stopAfter = 3600L)))
        assertEquals(StopPreset.HOUR_2, StopPreset.fromSettings(ShareSettings(stopAfter = 7200L)))
        assertEquals(StopPreset.AT_23, StopPreset.fromSettings(ShareSettings(stopAt = expectedAt)))
    }

    @Test fun engineOptionsSendTimingOnlyWhenRequested() {
        val partSettings = ShareSettings(start = 750.0, end = 1085.0)
        val withoutTiming = partSettings.engineOptions(playlist = false)
        assertFalse(withoutTiming.has("start"))
        assertFalse(withoutTiming.has("end"))

        val withTiming = partSettings.engineOptions(playlist = false, includeTiming = true)
        assertEquals(750.0, withTiming.getDouble("start"), 0.0)
        assertEquals(1085.0, withTiming.getDouble("end"), 0.0)
        assertFalse(withTiming.has("stop_after"))
        assertFalse(withTiming.has("stop_at"))

        val liveSettings = ShareSettings(stopAfter = 3600L)
        val liveWithTiming = liveSettings.engineOptions(playlist = null, includeTiming = true)
        assertEquals(3600L, liveWithTiming.getLong("stop_after"))
        assertFalse(liveWithTiming.has("start"))
        assertFalse(liveWithTiming.has("end"))

        val liveRow = ShareRow(
            org.json.JSONObject()
                .put("kind", "LIVE")
                .put("title", "Lo-fi radio")
                .put("error", org.json.JSONObject.NULL),
        )
        val resolved = liveRow.options(liveSettings, automatic = false)
        assertEquals(3600L, resolved.stopAfter)
        assertNull(resolved.stopAt)
    }

    @Test(expected = CoreError::class)
    fun validatesEndAfterStart() {
        ShareSettings(start = 100.0, end = 100.0).validate()
    }

    @Test(expected = CoreError::class)
    fun validatesNegativeStart() {
        ShareSettings(start = -1.0).validate()
    }

    @Test fun detectsYouTubeHosts() {
        assertTrue(isYouTubeUrl("https://www.youtube.com/watch?v=abc", "youtube.com"))
        assertTrue(isYouTubeUrl("https://m.youtube.com/watch?v=abc", null))
        assertTrue(isYouTubeUrl("https://youtu.be/abc", null))
        assertFalse(isYouTubeUrl("https://vimeo.com/123", "vimeo.com"))
        assertFalse(isYouTubeUrl("https://notyoutube.com/watch?v=abc", "notyoutube.com"))
    }
}
