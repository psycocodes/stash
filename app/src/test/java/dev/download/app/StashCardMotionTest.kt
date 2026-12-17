package dev.download.app

import org.junit.Assert.assertEquals
import org.junit.Test

class StashCardMotionTest {
    @Test fun countTicksFromSixtyPercentThroughFiveChangesToFinal() {
        assertEquals(listOf("7", "9", "10", "11", "12", "12"), statRevealSteps("12"))
    }

    @Test fun durationTicksFromEightyThreePercentToFinal() {
        val steps = statRevealSteps("4:05")
        assertEquals(6, steps.size)
        assertEquals("3:23", steps.first())
        assertEquals("4:05", steps.last())
    }

    @Test fun nonNumericAndTrivialValuesAppearAtOnce() {
        assertEquals(listOf("4.2 MB"), statRevealSteps("4.2 MB"))
        assertEquals(listOf("1"), statRevealSteps("1"))
        assertEquals(listOf("0:01"), statRevealSteps("0:01"))
        assertEquals(listOf(""), statRevealSteps(""))
    }

    @Test fun headerDragFollowsAtHalfFingerTravel() {
        assertEquals(50f, applyHeaderDragResistance(100f), 0.001f)
        assertEquals(0f, applyHeaderDragResistance(-40f), 0.001f)
    }
}
