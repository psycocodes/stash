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

    @Test fun formatsSizesAndDurationsForNoirCard() {
        assertNull(stashSize(null))
        assertNull(stashSize(-1))
        assertEquals("85 MB", stashSize(85_000_000))
        assertEquals("2.4 MB", stashSize(2_400_000))
        assertEquals("2.3 GB", stashSize(2_300_000_000))
        assertNull(stashDuration(null))
        assertNull(stashDuration(-5))
        assertEquals("0:00", stashDuration(0))
        assertEquals("0:09", stashDuration(9))
        assertEquals("0:28", stashDuration(28))
        assertEquals("0:59", stashDuration(59))
        assertEquals("1:00", stashDuration(60))
        assertEquals("3:33", stashDuration(213))
        assertEquals("59:59", stashDuration(3599))
        assertEquals("1:00:00", stashDuration(3600))
        assertEquals("1:02:05", stashDuration(3725))
    }

    @Test fun picksPlaylistThumbnailOrFallsBackToFirstEntry() {
        assertEquals(
            "https://example.test/playlist.jpg",
            pickThumbnail("https://example.test/playlist.jpg", listOf("https://example.test/1.jpg")),
        )
        assertEquals(
            "https://example.test/1.jpg",
            pickThumbnail(null, listOf(null, "https://example.test/1.jpg", "https://example.test/2.jpg")),
        )
        assertEquals(
            "https://example.test/1.jpg",
            pickThumbnail("", listOf("", "https://example.test/1.jpg")),
        )
        assertNull(pickThumbnail(null, listOf(null, "")))
    }

    @Test fun scalesCardPictureHeightWithWidth() {
        assertEquals(200, scaleCardPictureHeight(328, 328, 200))
        assertEquals(237, scaleCardPictureHeight(388, 328, 200))
        assertEquals(300, scaleCardPictureHeight(492, 328, 200))
        assertEquals(237, capCardPictureHeight(237, 400, 76))
        assertEquals(84, capCardPictureHeight(266, 84, 76))
        assertEquals(76, capCardPictureHeight(266, 40, 76))
    }

    @Test fun parsesProbeEntryKindsWithVideoFallback() {
        assertEquals(ShareMediaKind.VIDEO, ShareMediaKind.fromProbe(null))
        assertEquals(ShareMediaKind.VIDEO, ShareMediaKind.fromProbe(""))
        assertEquals(ShareMediaKind.VIDEO, ShareMediaKind.fromProbe("video"))
        assertEquals(ShareMediaKind.PHOTO, ShareMediaKind.fromProbe("photo"))
        assertEquals(ShareMediaKind.PHOTO, ShareMediaKind.fromProbe("PHOTO"))
        assertEquals(ShareMediaKind.AUDIO, ShareMediaKind.fromProbe("audio"))
    }

    @Test fun labelsPlaylistsFromSelectedKinds() {
        val twoPhotos = listOf(ShareMediaKind.PHOTO, ShareMediaKind.PHOTO)
        assertEquals(
            PlaylistLabels("Photos", "stash 2 photos", "Choose photos", hasMediaChoices = false, metaLabel = "post"),
            playlistLabels(twoPhotos, twoPhotos),
        )
        assertEquals(
            PlaylistLabels("Photos", "stash 1 photo", "Choose photos", hasMediaChoices = false, metaLabel = "post"),
            playlistLabels(twoPhotos, listOf(ShareMediaKind.PHOTO)),
        )
        assertEquals(
            PlaylistLabels("Photos", "stash", "Choose photos", hasMediaChoices = false, metaLabel = "post"),
            playlistLabels(twoPhotos, emptyList()),
        )

        val twoVideos = listOf(ShareMediaKind.VIDEO, ShareMediaKind.VIDEO)
        assertEquals(
            PlaylistLabels("Videos", "stash 2 videos", "Choose videos", hasMediaChoices = true, metaLabel = "playlist"),
            playlistLabels(twoVideos, twoVideos),
        )
        assertEquals(
            PlaylistLabels("Videos", "stash 1 video", "Choose videos", hasMediaChoices = true, metaLabel = "playlist"),
            playlistLabels(twoVideos, listOf(ShareMediaKind.VIDEO)),
        )

        val mixed = listOf(ShareMediaKind.PHOTO, ShareMediaKind.VIDEO)
        assertEquals(
            PlaylistLabels("Items", "stash post", "Choose items", hasMediaChoices = true, metaLabel = "post"),
            playlistLabels(mixed, mixed),
        )
        assertEquals(
            PlaylistLabels("Photos", "stash 1 photo", "Choose items", hasMediaChoices = false, metaLabel = "post"),
            playlistLabels(mixed, listOf(ShareMediaKind.PHOTO)),
        )
        assertEquals(
            PlaylistLabels("Videos", "stash 1 video", "Choose items", hasMediaChoices = true, metaLabel = "post"),
            playlistLabels(mixed, listOf(ShareMediaKind.VIDEO)),
        )

        val audioAndVideo = listOf(ShareMediaKind.AUDIO, ShareMediaKind.VIDEO)
        assertEquals(
            PlaylistLabels("Items", "stash post", "Choose items", hasMediaChoices = true, metaLabel = "post"),
            playlistLabels(audioAndVideo, audioAndVideo),
        )

        val twoAudio = listOf(ShareMediaKind.AUDIO, ShareMediaKind.AUDIO)
        assertEquals(
            PlaylistLabels("Items", "stash 2 items", "Choose items", hasMediaChoices = true, metaLabel = "playlist"),
            playlistLabels(twoAudio, twoAudio),
        )
    }

    @Test fun buttonWordingW2AcrossAllKinds() {
        assertEquals("stash video", stashActionLabel(ShareKind.VIDEO, listOf(ShareMediaKind.VIDEO), listOf(ShareMediaKind.VIDEO), 1, false))
        assertEquals("stash GIF", stashActionLabel(ShareKind.VIDEO, listOf(ShareMediaKind.VIDEO), listOf(ShareMediaKind.VIDEO), 1, false, isGif = true))
        assertEquals("Record live", stashActionLabel(ShareKind.LIVE, listOf(ShareMediaKind.AUDIO), listOf(ShareMediaKind.AUDIO), 1, false))
        assertEquals("stash file", stashActionLabel(ShareKind.FILE, listOf(ShareMediaKind.VIDEO), listOf(ShareMediaKind.VIDEO), 1, true))
        assertEquals("stash 3 links", stashActionLabel(ShareKind.LINKS, listOf(ShareMediaKind.VIDEO, ShareMediaKind.VIDEO, ShareMediaKind.VIDEO), listOf(ShareMediaKind.VIDEO, ShareMediaKind.VIDEO, ShareMediaKind.VIDEO), 3, false))
        assertEquals("stash 3 files", stashActionLabel(ShareKind.LINKS, listOf(ShareMediaKind.VIDEO, ShareMediaKind.VIDEO, ShareMediaKind.VIDEO), listOf(ShareMediaKind.VIDEO, ShareMediaKind.VIDEO, ShareMediaKind.VIDEO), 3, true))
        assertEquals("stash", stashActionLabel(ShareKind.PLAYLIST, listOf(ShareMediaKind.VIDEO), emptyList(), 0, false))
    }

    @Test fun loadingSplitStateFollowsSpecD1() {
        // Single link: disabled "stash" until 2s, then split Notify me | Stash anyway
        assertEquals(
            LoadingButtonState("stash", singleEnabled = false, split = false, leftLabel = "Notify me", rightLabel = "stash anyway"),
            loadingButtonState(hasAttachments = false, linkCount = 1, looksLikePlaylist = false, slowElapsed = false),
        )
        assertEquals(
            LoadingButtonState("stash", singleEnabled = false, split = true, leftLabel = "Notify me", rightLabel = "stash anyway"),
            loadingButtonState(hasAttachments = false, linkCount = 1, looksLikePlaylist = false, slowElapsed = true),
        )
        // Playlist still listing: "stash all" works at once, splits at 2s
        assertEquals(
            LoadingButtonState("stash all", singleEnabled = true, split = false, leftLabel = "Notify me", rightLabel = "stash all"),
            loadingButtonState(hasAttachments = false, linkCount = 1, looksLikePlaylist = true, slowElapsed = false),
        )
        assertEquals(
            LoadingButtonState("stash all", singleEnabled = true, split = true, leftLabel = "Notify me", rightLabel = "stash all"),
            loadingButtonState(hasAttachments = false, linkCount = 1, looksLikePlaylist = true, slowElapsed = true),
        )
        // Several links: split immediately while any link is being read
        assertEquals(
            LoadingButtonState("stash 3 links", singleEnabled = true, split = true, leftLabel = "Notify me", rightLabel = "stash 3 links"),
            loadingButtonState(hasAttachments = false, linkCount = 3, looksLikePlaylist = false, slowElapsed = false),
        )
        assertFalse(shouldShowLoadingFormatRow(hasAttachments = false, slowElapsed = false))
        assertTrue(shouldShowLoadingFormatRow(hasAttachments = false, slowElapsed = true))
        assertFalse(shouldShowLoadingFormatRow(hasAttachments = true, slowElapsed = true))
    }

    @Test fun loadingUrlExtractionAndPlaylistDetection() {
        val urls = extractShareUrls("Check https://x.com/a/status/1 and https://youtube.com/playlist?list=PL123.")
        assertEquals(listOf("https://x.com/a/status/1", "https://youtube.com/playlist?list=PL123"), urls)
        assertFalse(looksLikePlaylistUrl(urls[0]))
        assertTrue(looksLikePlaylistUrl(urls[1]))
    }

    @Test fun notificationModelsFollowSpec5() {
        val single = buildOngoingNotificationModel("Test video", "x.com", 58, 0, 0, 1, paused = false, liveRecording = false, liveElapsedSec = null)
        assertEquals("Stashing · 58%", single.title)
        assertEquals("58%", single.chipText)
        assertEquals("x.com", single.subText)

        val playlist = buildOngoingNotificationModel("Rust course", "youtube.com", 40, 26, 1, 40, paused = false, liveRecording = false, liveElapsedSec = null)
        assertEquals("Stashing · 26 of 40", playlist.title)
        assertEquals("Rust course · 1 couldn't be saved", playlist.text)
        assertEquals("26/40", playlist.chipText)

        val paused = buildOngoingNotificationModel("Test video", "x.com", 42, 0, 0, 1, paused = true, liveRecording = false, liveElapsedSec = null)
        assertEquals("Waiting for a connection", paused.title)
        assertEquals("Paused", paused.chipText)

        val live = buildOngoingNotificationModel("Lo-fi radio", "youtube.com", null, 0, 0, 1, paused = false, liveRecording = true, liveElapsedSec = 45)
        assertEquals("Recording · 0:45", live.title)
        assertEquals("0:45", live.chipText)

        val segs = buildPlaylistSegmentSpecs(12, 2, 26)
        assertEquals(40, segs.size)
        assertEquals(12, segs.count { it.color == 0xFFF2F2F0.toInt() })
        assertEquals(2, segs.count { it.color == 0xFFF2766B.toInt() })
        assertEquals(26, segs.count { it.color == 0xFF3A3A3C.toInt() })
    }

    @Test fun resultMessagesUseTheGuidesWords() {
        fun job(title: String, items: Items? = null, failed: Boolean = false, code: String? = null, folder: String = "YouTube") =
            Finished(1, title, folder, items, failed, code)
        assertEquals(ResultMessage("Clip", "Saved to YouTube"), finishedMessage(listOf(job("Clip"))))
        assertEquals(ResultMessage("3 saved", "Clip and 2 more"), finishedMessage(listOf(job("Clip"), job("B"), job("C"))))
        assertEquals(ResultMessage("Road trip", "40 saved to Road trip"),
            finishedMessage(listOf(job("Road trip", Items(40, 40, 0), folder = "Road trip"))))
        assertEquals(ResultMessage("Cat", "Saved to YouTube. No GIF on this phone, kept the MP4"),
            finishedMessage(listOf(job("Cat").copy(mp4Only = true))))
        val partly = job("Road trip", Items(40, 38, 2))
        assertTrue(partly.stuck && partly.retryable)
        assertEquals(ResultMessage("Road trip", "38 of 40 saved, 2 failed"), needsMessage(listOf(partly)))
        assertEquals(ResultMessage("Road trip", "None of the 40 could be saved"),
            needsMessage(listOf(job("Road trip", Items(40, 0, 40), failed = true))))
        assertEquals(ResultMessage("Clip", "No longer on the site"), needsMessage(listOf(job("Clip", failed = true, code = "removed"))))
        assertFalse(job("Clip", failed = true, code = "folder_lost").retryable)
        assertEquals(ResultMessage("3 need you", ""), needsMessage(listOf(partly, partly, partly)))

        val playlist = CoreJobSnapshot(7, "playlist", null, "running", "Road trip", null, null, .3, 0, false, Items(40, 12, 1))
        val ongoing = mapJobsToOngoingNotification(listOf(playlist))!!
        assertEquals("Stashing · 12 of 40", ongoing.title)
    }

    @Test fun choosingAFolderRetriesOnlyWhatTheFolderStopped() {
        fun job(id: Long, state: String, code: String?, kind: String = "download") = org.json.JSONObject()
            .put("id", id).put("state", state).put("error_code", code).put("kind", kind)
        val jobs = listOf(job(1, "failed", "folder_lost"), job(2, "failed", "disk_full"), job(3, "downloaded", null),
            job(4, "failed", "folder_lost", "playlist"), job(5, "queued", "folder_lost"))
        assertEquals(listOf(1L), Finalizer.folderLost(jobs))
    }

    @Test fun savingFailuresSayWhatTheEngineCanRead() {
        val plain = java.io.IOException("muxer stopped")
        assertEquals("Choose your output folder again and retry", Finalizer.finalizeError(plain, folderGone = true, freeBytes = 0))
        assertEquals("muxer stopped", Finalizer.finalizeError(plain, folderGone = false, freeBytes = 1L shl 30))
        assertEquals("Not enough free storage: muxer stopped", Finalizer.finalizeError(plain, folderGone = false, freeBytes = 1000))
        val wrapped = CoreError("Could not merge").apply { initCause(java.io.IOException("write failed: ENOSPC (No space left on device)")) }
        assertEquals("Not enough free storage: Could not merge", Finalizer.finalizeError(wrapped, folderGone = false, freeBytes = 1L shl 30))
    }

    @Test fun customAggregateLabelsAndOverrides() {
        val def = ShareSettings(mode = "video", maxHeight = 1080, compat = false, subtitles = false)
        val same = ShareSettings(mode = "video", maxHeight = 1080, compat = false, subtitles = false)
        val audio = ShareSettings(mode = "audio", maxHeight = null, compat = false, subtitles = false)
        val hd = ShareSettings(mode = "video", maxHeight = 720, compat = false, subtitles = false)
        val sub = ShareSettings(mode = "video", maxHeight = 1080, compat = false, subtitles = true)

        assertEquals("Video", computeAggregateFormatLabel(listOf(def, same)))
        assertEquals("Custom", computeAggregateFormatLabel(listOf(def, audio)))
        assertEquals("1080p", computeAggregateQualityLabel(listOf(def, same)))
        assertEquals("Custom", computeAggregateQualityLabel(listOf(def, hd)))
        assertEquals("1080p", computeAggregateQualityLabel(listOf(def, audio)))
        assertEquals("Off", computeAggregateSubtitlesLabel(listOf(def, same), supported = true))
        assertEquals("Custom", computeAggregateSubtitlesLabel(listOf(def, sub), supported = true))

        val overrides = mapOf(1 to hd, 2 to audio)
        assertTrue(isItemCustomized(1, def, overrides))
        assertFalse(isItemCustomized(0, def, overrides))

        val (newDefault, updatedOverrides) = updateAllOverrides(def, overrides) { it.copy(subtitles = true) }
        assertTrue(newDefault.subtitles)
        assertEquals(720, updatedOverrides[1]?.maxHeight)
        assertEquals("audio", updatedOverrides[2]?.mode)
    }

    @Test fun differentSitesAndMixedMediaDetection() {
        assertTrue(hasDifferentHostNames(listOf("x.com", "instagram.com")))
        assertFalse(hasDifferentHostNames(listOf("x.com", "x.com", null, "")))
        assertTrue(hasMixedMediaKinds(listOf(ShareMediaKind.VIDEO, ShareMediaKind.PHOTO)))
        assertFalse(hasMixedMediaKinds(listOf(ShareMediaKind.VIDEO, ShareMediaKind.VIDEO)))
    }

    @Test fun gifDetectionAndWording() {
        assertEquals(ShareMediaKind.GIF, ShareMediaKind.fromProbe("gif"))
        assertEquals(ShareMediaKind.GIF, ShareMediaKind.fromProbe(null, isGif = true))
        assertTrue(isGifProbe(flag = false, mediaKind = null, choiceExts = listOf("gif", "gif")))
        assertTrue(isGifProbe(flag = true, mediaKind = null, choiceExts = emptyList()))
        assertFalse(isGifProbe(flag = false, mediaKind = "video", choiceExts = listOf("mp4", "webm")))

        assertEquals(
            "stash GIF",
            stashActionLabel(ShareKind.VIDEO, listOf(ShareMediaKind.GIF), listOf(ShareMediaKind.GIF), 1, hasAttachments = false, isGif = true),
        )
        assertEquals(
            PlaylistLabels("GIF", "stash GIF", "Choose GIFs", hasMediaChoices = false, metaLabel = "post"),
            playlistLabels(listOf(ShareMediaKind.GIF), listOf(ShareMediaKind.GIF)),
        )
        assertEquals(
            PlaylistLabels("GIFs", "stash 2 GIFs", "Choose GIFs", hasMediaChoices = false, metaLabel = "post"),
            playlistLabels(listOf(ShareMediaKind.GIF, ShareMediaKind.GIF), listOf(ShareMediaKind.GIF, ShareMediaKind.GIF)),
        )
    }

    @Test fun singleLineTitleHugsCardHeightWithoutEmptyBand() {
        val oneLineBody = cardBodyHeightForLines(titleLines = 1, baseNonTitleBodyHeight = 77, singleLineHeight = 24)
        val twoLineBody = cardBodyHeightForLines(titleLines = 2, baseNonTitleBodyHeight = 77, singleLineHeight = 24)
        assertEquals(101, oneLineBody)
        assertEquals(125, twoLineBody)
        val oneLineCard = computeCardTotalHeight(pictureHeight = 200, bodyHeight = oneLineBody, flapOverlap = 50, deckGap = 14, isDeck = false)
        val twoLineCard = computeCardTotalHeight(pictureHeight = 200, bodyHeight = twoLineBody, flapOverlap = 50, deckGap = 14, isDeck = false)
        assertEquals(251, oneLineCard)
        assertEquals(275, twoLineCard)
        assertEquals(265, computeCardTotalHeight(pictureHeight = 200, bodyHeight = oneLineBody, flapOverlap = 50, deckGap = 14, isDeck = true))
    }

    @Test fun portraitCustomizeFitsSingleVideoOnNormalPhoneAndCapsOnSmallScreen() {
        // Normal phone (~840dp usable height): single-video Customize (~690dp total) fits without scrolling
        val normal = computePortraitExpandedHeight(
            sheetMaxHeight = 840,
            compactHeight = 510,
            headerHeight = 60,
            contentHeight = 526,
            bottomBarHeight = 80,
            bottomPadding = 24,
        )
        assertEquals(690, normal)
        // Small screen (~640dp usable height): caps sensibly at 94% (~602dp) and scrolls
        val small = computePortraitExpandedHeight(
            sheetMaxHeight = 640,
            compactHeight = 460,
            headerHeight = 60,
            contentHeight = 526,
            bottomBarHeight = 80,
            bottomPadding = 24,
        )
        assertEquals(602, small)
        // A short page is shorter than the sheet it came from: no empty space above the button
        assertEquals(264, computePortraitExpandedHeight(840, 510, 60, 100, 80, 24))
    }

    @Test fun landscapePopupFitsContentAndCapsOnShortScreen() {
        // Short landscape page stays at its content height (below the old fixed 262dp)
        assertEquals(210, computeLandscapeExpandedHeight(390, 180, 198, 12))
        // Tall landscape list caps at 94% of usable height and scrolls
        assertEquals(367, computeLandscapeExpandedHeight(390, 180, 600, 12))
    }

    @Test fun notificationProgressMappingAndCoreDeltaFeed() {
        val feed = CoreJobFeed()
        val jobs1 = feed.applyDelta(
            nextRev = 1L,
            full = true,
            changed = listOf(
                CoreJobSnapshot(
                    id = 1L,
                    kind = "download",
                    url = "https://x.com/u/status/1",
                    state = "running",
                    title = "Clip",
                    site = "x",
                    parent = null,
                    progress = null,
                    bytes = 0L,
                    liveRadio = false,
                ),
            ),
        )
        val model1 = mapJobsToOngoingNotification(jobs1)!!
        assertTrue(model1.indeterminate)
        assertEquals("Stashing", model1.title)
        assertEquals("", model1.chipText)
        assertEquals("x.com", model1.subText)

        val jobs2 = feed.applyDelta(
            nextRev = 2L,
            full = false,
            changed = listOf(
                CoreJobSnapshot(
                    id = 1L,
                    kind = "download",
                    url = "https://x.com/u/status/1",
                    state = "running",
                    title = "Clip",
                    site = "x",
                    parent = null,
                    progress = 0.584,
                    bytes = 5840L,
                    liveRadio = false,
                ),
            ),
        )
        val model2 = mapJobsToOngoingNotification(jobs2)!!
        assertFalse(model2.indeterminate)
        assertEquals("Stashing · 58%", model2.title)
        assertEquals("58%", model2.chipText)
        assertEquals(58, model2.progress)
        assertEquals(100, model2.max)

        val playlistFeed = CoreJobFeed()
        val plJobs = playlistFeed.applyDelta(
            nextRev = 3L,
            full = true,
            changed = listOf(
                CoreJobSnapshot(10L, "download", "https://youtube.com/watch?v=1", "done", "One", "youtube", null, 1.0, 100L, false),
                CoreJobSnapshot(11L, "download", "https://youtube.com/watch?v=2", "failed", "Two", "youtube", null, 0.2, 20L, false),
                CoreJobSnapshot(12L, "download", "https://youtube.com/watch?v=3", "running", "Three", "youtube", null, 0.4, 40L, false),
                CoreJobSnapshot(13L, "download", "https://youtube.com/watch?v=4", "queued", "Four", "youtube", null, null, 0L, false),
            ),
        )
        val plModel = mapJobsToOngoingNotification(plJobs)!!
        assertFalse(plModel.indeterminate)
        assertEquals("Stashing · 1 of 4", plModel.title)
        assertEquals("1/4", plModel.chipText)
        assertEquals("Three · 1 couldn't be saved", plModel.text)
        assertEquals(1, plModel.doneSegments)
        assertEquals(1, plModel.failedSegments)
        assertEquals(2, plModel.pendingSegments)
    }
}
