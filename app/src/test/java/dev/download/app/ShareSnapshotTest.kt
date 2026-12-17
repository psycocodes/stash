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
            PlaylistLabels("Photos", "Stash 2 photos", "Choose photos", hasMediaChoices = false, metaLabel = "post"),
            playlistLabels(twoPhotos, twoPhotos),
        )
        assertEquals(
            PlaylistLabels("Photos", "Stash 1 photo", "Choose photos", hasMediaChoices = false, metaLabel = "post"),
            playlistLabels(twoPhotos, listOf(ShareMediaKind.PHOTO)),
        )
        assertEquals(
            PlaylistLabels("Photos", "Stash", "Choose photos", hasMediaChoices = false, metaLabel = "post"),
            playlistLabels(twoPhotos, emptyList()),
        )

        val twoVideos = listOf(ShareMediaKind.VIDEO, ShareMediaKind.VIDEO)
        assertEquals(
            PlaylistLabels("Videos", "Stash 2 videos", "Choose videos", hasMediaChoices = true, metaLabel = "playlist"),
            playlistLabels(twoVideos, twoVideos),
        )
        assertEquals(
            PlaylistLabels("Videos", "Stash 1 video", "Choose videos", hasMediaChoices = true, metaLabel = "playlist"),
            playlistLabels(twoVideos, listOf(ShareMediaKind.VIDEO)),
        )

        val mixed = listOf(ShareMediaKind.PHOTO, ShareMediaKind.VIDEO)
        assertEquals(
            PlaylistLabels("Items", "Stash post", "Choose items", hasMediaChoices = true, metaLabel = "post"),
            playlistLabels(mixed, mixed),
        )
        assertEquals(
            PlaylistLabels("Photos", "Stash 1 photo", "Choose items", hasMediaChoices = false, metaLabel = "post"),
            playlistLabels(mixed, listOf(ShareMediaKind.PHOTO)),
        )
        assertEquals(
            PlaylistLabels("Videos", "Stash 1 video", "Choose items", hasMediaChoices = true, metaLabel = "post"),
            playlistLabels(mixed, listOf(ShareMediaKind.VIDEO)),
        )

        val audioAndVideo = listOf(ShareMediaKind.AUDIO, ShareMediaKind.VIDEO)
        assertEquals(
            PlaylistLabels("Items", "Stash post", "Choose items", hasMediaChoices = true, metaLabel = "post"),
            playlistLabels(audioAndVideo, audioAndVideo),
        )

        val twoAudio = listOf(ShareMediaKind.AUDIO, ShareMediaKind.AUDIO)
        assertEquals(
            PlaylistLabels("Items", "Stash 2 items", "Choose items", hasMediaChoices = true, metaLabel = "playlist"),
            playlistLabels(twoAudio, twoAudio),
        )
    }

    @Test fun buttonWordingW2AcrossAllKinds() {
        assertEquals("Stash video", stashActionLabel(ShareKind.VIDEO, listOf(ShareMediaKind.VIDEO), listOf(ShareMediaKind.VIDEO), 1, false))
        assertEquals("Stash GIF", stashActionLabel(ShareKind.VIDEO, listOf(ShareMediaKind.VIDEO), listOf(ShareMediaKind.VIDEO), 1, false, isGif = true))
        assertEquals("Record live", stashActionLabel(ShareKind.LIVE, listOf(ShareMediaKind.AUDIO), listOf(ShareMediaKind.AUDIO), 1, false))
        assertEquals("Stash file", stashActionLabel(ShareKind.FILE, listOf(ShareMediaKind.VIDEO), listOf(ShareMediaKind.VIDEO), 1, true))
        assertEquals("Stash 3 links", stashActionLabel(ShareKind.LINKS, listOf(ShareMediaKind.VIDEO, ShareMediaKind.VIDEO, ShareMediaKind.VIDEO), listOf(ShareMediaKind.VIDEO, ShareMediaKind.VIDEO, ShareMediaKind.VIDEO), 3, false))
        assertEquals("Stash 3 files", stashActionLabel(ShareKind.LINKS, listOf(ShareMediaKind.VIDEO, ShareMediaKind.VIDEO, ShareMediaKind.VIDEO), listOf(ShareMediaKind.VIDEO, ShareMediaKind.VIDEO, ShareMediaKind.VIDEO), 3, true))
        assertEquals("Stash", stashActionLabel(ShareKind.PLAYLIST, listOf(ShareMediaKind.VIDEO), emptyList(), 0, false))
    }

    @Test fun loadingSplitStateFollowsSpecD1() {
        // Single link: disabled "Stash" until 2s, then split Notify me | Stash anyway
        assertEquals(
            LoadingButtonState("Stash", singleEnabled = false, split = false, leftLabel = "Notify me", rightLabel = "Stash anyway"),
            loadingButtonState(hasAttachments = false, linkCount = 1, looksLikePlaylist = false, slowElapsed = false),
        )
        assertEquals(
            LoadingButtonState("Stash", singleEnabled = false, split = true, leftLabel = "Notify me", rightLabel = "Stash anyway"),
            loadingButtonState(hasAttachments = false, linkCount = 1, looksLikePlaylist = false, slowElapsed = true),
        )
        // Playlist still listing: "Stash all" works at once, splits at 2s
        assertEquals(
            LoadingButtonState("Stash all", singleEnabled = true, split = false, leftLabel = "Notify me", rightLabel = "Stash all"),
            loadingButtonState(hasAttachments = false, linkCount = 1, looksLikePlaylist = true, slowElapsed = false),
        )
        assertEquals(
            LoadingButtonState("Stash all", singleEnabled = true, split = true, leftLabel = "Notify me", rightLabel = "Stash all"),
            loadingButtonState(hasAttachments = false, linkCount = 1, looksLikePlaylist = true, slowElapsed = true),
        )
        // Several links: split immediately while any link is being read
        assertEquals(
            LoadingButtonState("Stash 3 links", singleEnabled = true, split = true, leftLabel = "Notify me", rightLabel = "Stash 3 links"),
            loadingButtonState(hasAttachments = false, linkCount = 3, looksLikePlaylist = false, slowElapsed = false),
        )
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

        val partial = buildCompletionNotificationModel(38, 2, 40, "Rust course", "Private", "youtube.com")
        assertEquals("Stashed 38 of 40", partial.title)
        assertEquals("2 couldn't be saved", partial.text)
        assertEquals("Retry 2", partial.primaryAction)

        val failed = buildCompletionNotificationModel(0, 1, 1, "Video", "Removed", "x.com")
        assertEquals("Couldn't stash", failed.title)
        assertEquals("Removed", failed.text)
        assertEquals("Retry", failed.primaryAction)

        val liveDone = buildCompletionNotificationModel(1, 0, 1, "Lo-fi radio", null, "youtube.com", liveElapsedSec = 50)
        assertEquals("Saved · 50 s", liveDone.title)

        val segs = buildPlaylistSegmentSpecs(12, 2, 26)
        assertEquals(40, segs.size)
        assertEquals(12, segs.count { it.color == 0xFFF2F2F0.toInt() })
        assertEquals(2, segs.count { it.color == 0xFFF2766B.toInt() })
        assertEquals(26, segs.count { it.color == 0xFF3A3A3C.toInt() })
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
            "Stash GIF",
            stashActionLabel(ShareKind.VIDEO, listOf(ShareMediaKind.GIF), listOf(ShareMediaKind.GIF), 1, hasAttachments = false, isGif = true),
        )
        assertEquals(
            PlaylistLabels("GIF", "Stash GIF", "Choose GIFs", hasMediaChoices = false, metaLabel = "post"),
            playlistLabels(listOf(ShareMediaKind.GIF), listOf(ShareMediaKind.GIF)),
        )
        assertEquals(
            PlaylistLabels("GIFs", "Stash 2 GIFs", "Choose GIFs", hasMediaChoices = false, metaLabel = "post"),
            playlistLabels(listOf(ShareMediaKind.GIF, ShareMediaKind.GIF), listOf(ShareMediaKind.GIF, ShareMediaKind.GIF)),
        )
    }
}
