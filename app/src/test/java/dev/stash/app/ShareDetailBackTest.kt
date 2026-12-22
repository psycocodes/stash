package dev.stash.app

import org.junit.Assert.assertEquals
import org.junit.Test

class ShareDetailBackTest {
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
        assertEquals(customize, nextDetailBackPage(ShareSheetPage.PART, sheet, chooser))
        assertEquals(customize, nextDetailBackPage(ShareSheetPage.STOP_AFTER, sheet, chooser))
        assertEquals(sheet, nextDetailBackPage(sheet, sheet, chooser))
    }
}
