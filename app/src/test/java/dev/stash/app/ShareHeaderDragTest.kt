package dev.download.app

import org.junit.Assert.assertEquals
import org.junit.Test

class ShareHeaderDragTest {
    private val density = 2f
    private fun dp(v: Float) = v * density

    @Test fun longDragDownCloses() {
        assertEquals(HeaderDrag.SPRING_BACK, decideHeaderDrag(dp(119f), 0f, density))
        assertEquals(HeaderDrag.CLOSE, decideHeaderDrag(dp(120f), 0f, density))
    }

    @Test fun longDragUpOpensApp() {
        assertEquals(HeaderDrag.SPRING_BACK, decideHeaderDrag(-dp(119f), 0f, density))
        assertEquals(HeaderDrag.OPEN_APP, decideHeaderDrag(-dp(120f), 0f, density))
    }

    @Test fun flingNeedsTwentyFourDpTravelAndThousandDpPerSecond() {
        assertEquals(HeaderDrag.SPRING_BACK, decideHeaderDrag(dp(23f), 5000f, density))
        assertEquals(HeaderDrag.SPRING_BACK, decideHeaderDrag(dp(24f), dp(999f), density))
        assertEquals(HeaderDrag.CLOSE, decideHeaderDrag(dp(24f), dp(1000f), density))
        assertEquals(HeaderDrag.OPEN_APP, decideHeaderDrag(-dp(24f), -dp(1000f), density))
    }

    @Test fun flingAgainstDragDirectionSpringsBack() {
        assertEquals(HeaderDrag.SPRING_BACK, decideHeaderDrag(-dp(40f), dp(5000f), density))
        assertEquals(HeaderDrag.SPRING_BACK, decideHeaderDrag(dp(40f), -dp(5000f), density))
    }

    @Test fun shortDragSpringsBackAtAnyDensity() {
        assertEquals(HeaderDrag.SPRING_BACK, decideHeaderDrag(10f, 0f, 3f))
        assertEquals(HeaderDrag.CLOSE, decideHeaderDrag(360f, 0f, 3f))
    }
}
