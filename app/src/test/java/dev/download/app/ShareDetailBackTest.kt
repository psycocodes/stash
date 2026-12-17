package dev.download.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ShareDetailBackTest {
    private val commit = 72f
    private val flingMin = 24f
    private val flingVelocity = 1000f

    private fun commits(travel: Float, velocity: Float) =
        shouldCommitDetailBackDrag(travel, velocity, commit, flingMin, flingVelocity)

    @Test fun commitNeedsSeventyTwoDpOfTravel() {
        assertFalse(commits(71f, 0f))
        assertTrue(commits(72f, 0f))
    }

    @Test fun flingNeedsTwentyFourDpOfTravelFirst() {
        assertFalse(commits(23f, 5000f))
        assertFalse(commits(24f, 999f))
        assertTrue(commits(24f, 1001f))
    }

    @Test fun backLevelsMatchChevronAndSystemBack() {
        val sheet = ShareSheetPage.SHEET
        val customize = ShareSheetPage.CUSTOMIZE
        val chooser = ShareSheetPage.CHOOSER
        val one = ShareSheetPage.ONE_ITEM

        assertEquals(chooser, nextDetailBackPage(one, sheet, chooser))
        assertEquals(customize, nextDetailBackPage(one, sheet, customize))
        assertEquals(customize, nextDetailBackPage(chooser, customize, chooser))
        assertEquals(sheet, nextDetailBackPage(chooser, sheet, chooser))
        assertEquals(sheet, nextDetailBackPage(customize, sheet, chooser))
        assertEquals(sheet, nextDetailBackPage(sheet, sheet, chooser))
    }
}
