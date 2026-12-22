package dev.download.app

import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class BridgeJsonTest {
    @Test fun positionalAndNamedArguments() {
        val list = BridgeJson.args("""[7, "now"]""")
        assertEquals(7L, list.requireLong(0, "id"))
        assertEquals("now", list.requireString(1, "action"))
        assertNull(list.string(2, "extra"))

        val named = BridgeJson.args("""{"id": "7", "action": "pause"}""")
        assertEquals(7L, named.requireLong(0, "id"))
        assertEquals("pause", named.requireString(1, "action"))

        // A lone object is the first argument itself: submit({url}).
        val req = BridgeJson.args("""{"url": "https://x.com/a"}""").obj(0, "request")
        assertEquals("https://x.com/a", req!!.getString("url"))

        assertEquals(0, BridgeJson.args("").size)
        assertEquals(0, BridgeJson.args("null").size)
        assertNull(BridgeJson.args("[null]").long(0, "since"))
        assertNull(BridgeJson.args("[1.5]").long(0, "id"))
        assertEquals(false, BridgeJson.args("[3, false]").bool(1, "keepContents"))
    }

    @Test(expected = CoreError::class)
    fun missingArgumentIsAUserError() {
        BridgeJson.args("[]").requireLong(0, "id")
    }

    @Test(expected = CoreError::class)
    fun garbageArgumentsAreRefused() {
        BridgeJson.args("alert(1)")
    }

    @Test fun submitOptionsOverlayPrefs() {
        val prefs = JSONObject("""{"mode":"video","max_height":1080,"compat":false,"subtitles":true,"playlist":null}""")
        val o = BridgeJson.submitOptions(prefs, JSONObject("""{"url":"u","mode":"audio","max_height":null}"""))
        assertEquals("audio", o.getString("mode"))
        assertTrue(o.isNull("max_height"))
        assertTrue(o.getBoolean("subtitles"))
        // The saved prefs are not changed.
        assertEquals("video", prefs.getString("mode"))
        assertEquals(720, BridgeJson.submitOptions(prefs, JSONObject("""{"max_height":720}""")).getInt("max_height"))
        assertEquals("video", BridgeJson.submitOptions(prefs, JSONObject("""{"mode":"rm -rf"}""")).getString("mode"))
        assertTrue(BridgeJson.submitOptions(prefs, JSONObject("""{"playlist":true}""")).getBoolean("playlist"))
        assertTrue(o.isNull("playlist"))
    }

    @Test fun submitOptionsCarryAPartAndAStopTime() {
        val prefs = JSONObject("""{"mode":"video","playlist":true}""")
        val part = BridgeJson.submitOptions(prefs, JSONObject("""{"start":12.5,"end":90}"""))
        assertEquals(12.5, part.getDouble("start"), 0.0)
        assertEquals(90, part.getInt("end"))
        assertFalse(part.getBoolean("playlist"))
        val live = BridgeJson.submitOptions(prefs, JSONObject("""{"stop_after":60.0,"stop_at":1800000000}"""))
        assertEquals("60", live.get("stop_after").toString())
        assertEquals(1800000000L, live.getLong("stop_at"))
        assertTrue(live.getBoolean("playlist"))
    }

    @Test(expected = CoreError::class)
    fun badHeightIsRefused() {
        BridgeJson.submitOptions(JSONObject(), JSONObject("""{"max_height":-4}"""))
    }

    private val tree = "content://com.android.externalstorage.documents/tree/primary%3ADownload%2FStash"

    @Test fun jobHasTheHostShape() {
        val engine = JSONObject("""{"id":4,"kind":"download","url":"https://youtu.be/x","options":{"mode":"video","start":750.0,"end":1085.0},
            "state":"done","stage":null,"thumbnail":"https://i.ytimg.com/a.jpg","title":"Clip","site":"youtube","folder":"YouTube","index":null,"parent":null,
            "created":1,"updated":2,"progress":1.0,"bytes":900,"live_radio":true,"error":null,"attempts":2,"missing_subtitles":["de"],
            "formats":[],"output":null,"rev":9,"priority":true,
            "results":["$tree/document/primary%3ADownload%2FStash%2FYouTube%2FClip.mp4","content://media/external/downloads/12"]}""")
        val j = BridgeJson.job(engine) { BridgeJson.relBelowTree(tree, it) }
        for (key in listOf("id", "kind", "state", "url", "title", "site", "progress", "bytes", "live", "files", "error",
            "error_code", "stage", "thumbnail", "attempts", "missing_subtitles", "options", "parent", "index", "created", "updated", "folder", "priority", "paths")) {
            assertTrue("missing $key", j.has(key))
        }
        // A chosen part comes back, for "12:30–18:05" next to the length.
        assertEquals(750.0, j.getJSONObject("options").getDouble("start"), 0.0)
        assertEquals(1085.0, j.getJSONObject("options").getDouble("end"), 0.0)
        assertTrue(j.getBoolean("live"))
        assertEquals(2, j.getInt("attempts"))
        assertTrue(j.isNull("error_code"))
        assertEquals("de", j.getJSONArray("missing_subtitles").getString(0))
        assertTrue(j.getBoolean("priority"))
        assertEquals("YouTube", j.getString("folder"))
        assertEquals(JSONArray(listOf("YouTube/Clip.mp4")).toString(), j.getJSONArray("paths").toString())
        assertEquals("Clip.mp4", j.getJSONArray("files").getString(0))
        assertEquals("12", j.getJSONArray("files").getString(1))
        assertFalse(j.has("items"))
        assertFalse(j.has("results"))
        assertFalse(j.has("output"))
    }

    @Test fun playlistKeepsTheEnginesCounts() {
        val list = JSONObject("""{"id":1,"kind":"playlist","state":"running","url":"u","results":[],
            "items":{"total":3,"saved":1,"failed":1}}""")
        val items = BridgeJson.job(list) { null }.getJSONObject("items")
        assertEquals(3, items.getInt("total"))
        assertEquals(1, items.getInt("saved"))
        assertEquals(1, items.getInt("failed"))
    }

    @Test fun changesKeepRevAndRemovals() {
        val c = JSONObject("""{"rev":12,"full":false,"jobs":[{"id":3,"kind":"download","state":"queued","url":"u"}],"removed":[7],"prefs":{}}""")
        val out = BridgeJson.changes(c) { null }
        assertEquals(12L, out.getLong("rev"))
        assertFalse(out.getBoolean("full"))
        assertEquals(7, out.getJSONArray("removed").getInt(0))
        assertEquals(0, out.getJSONArray("jobs").getJSONObject(0).getLong("bytes"))
        assertFalse(out.has("prefs"))
    }

    @Test fun pathsBelowTheTree() {
        assertEquals("a/b.mp4", BridgeJson.relBelowTree(tree, "$tree/document/primary%3ADownload%2FStash%2Fa%2Fb.mp4"))
        assertNull(BridgeJson.relBelowTree(tree, "$tree/document/primary%3ADownload%2FStashed%2Fb.mp4"))
        assertNull(BridgeJson.relBelowTree(tree, "content://other/tree/x/document/primary%3ADownload%2FStash%2Fb.mp4"))
        assertNull(BridgeJson.relBelowTree(tree, "content://media/external/downloads/3"))
        val root = "content://com.android.externalstorage.documents/tree/primary%3A"
        assertEquals("Movies/m.mkv", BridgeJson.relBelowTree(root, "$root/document/primary%3AMovies%2Fm.mkv"))
    }

    @Test fun relativePathsStayInside() {
        assertEquals("", BridgeJson.cleanRel(null))
        assertEquals("", BridgeJson.cleanRel("/"))
        assertEquals("a/b", BridgeJson.cleanRel("a//b/"))
        assertEquals("a/b", BridgeJson.cleanRel("a\\b"))
        assertNull(BridgeJson.cleanRel("../x"))
        assertNull(BridgeJson.cleanRel("a/../../x"))
        assertNull(BridgeJson.cleanRel(".hidden"))
    }

    @Test fun typesFollowTheEngineTable() {
        assertEquals("video", BridgeJson.typeOf("MKV"))
        assertEquals("audio", BridgeJson.typeOf("opus"))
        assertEquals("photo", BridgeJson.typeOf("heic"))
        assertEquals("gif", BridgeJson.typeOf("gif"))
        assertEquals("captions", BridgeJson.typeOf("vtt"))
        assertEquals("playlist", BridgeJson.typeOf("m3u8"))
        assertNull(BridgeJson.typeOf("pdf"))
    }

    @Test fun vaultListingMergesTheTree() {
        val tree = JSONObject("""{"next_id":3,"folders":[
            {"id":1,"parent":null,"name":"YouTube","order":1,"rule":{"host":"youtube.com","origin":"inferred"},"colour":"poster-2"},
            {"id":2,"parent":null,"name":"Music","order":2,"rule":{"type":"audio","origin":"inferred"}},
            {"id":3,"parent":1,"name":"Live","order":3}]}""")
        val entries = listOf(
            BridgeJson.RawEntry("youtube", true, 300, 5, 2),
            BridgeJson.RawEntry("old.mp3", false, 10, 1),
            BridgeJson.RawEntry("new.mp4", false, 20, 9),
            BridgeJson.RawEntry(".dlpart-1", false, 5, 10),
        )
        val v = BridgeJson.vault("", entries, tree) { it }
        val folders = v.getJSONArray("folders")
        assertEquals(2, folders.length())
        assertEquals("Music", folders.getJSONObject(0).getString("name"))
        assertEquals(0, folders.getJSONObject(0).getInt("items"))
        val yt = folders.getJSONObject(1)
        assertEquals("youtube", yt.getString("name"))
        assertEquals(1L, yt.getLong("id"))
        assertEquals("poster-2", yt.getString("colour"))
        assertEquals("youtube.com", yt.getJSONObject("rule").getString("host"))
        val files = v.getJSONArray("files")
        assertEquals(2, files.length())
        assertEquals("new.mp4", files.getJSONObject(0).getString("name"))
        assertEquals("video", files.getJSONObject(0).getString("type"))
        assertEquals("mp4", files.getJSONObject(0).getString("ext"))

        val inside = BridgeJson.vault("YouTube", emptyList(), tree) { it }
        assertEquals("YouTube/Live", inside.getJSONArray("folders").getJSONObject(0).getString("path"))
        assertEquals("YouTube", inside.getString("path"))
    }

    @Test fun resolveScriptQuotesEverything() {
        val js = BridgeJson.resolveScript("c\"1", false, "bad </script> \u2028 'x'")
        assertTrue(js.startsWith("window.__stashResolve&&window.__stashResolve(\"c\\\"1\",false,\""))
        assertFalse(js.contains("</script>"))
    }

    @Test fun settingsMergeValidates() {
        val v = AppSettings.Values().merge(JSONObject("""{"atOnce":5,"wifiOnly":true,"tabBar":"flush","onboarded":true,"other":1}"""))
        assertEquals(5, v.atOnce)
        assertTrue(v.wifiOnly)
        assertTrue(v.background)
        assertEquals("flush", v.tabBar)
        assertTrue(v.onboarded)
        assertEquals(3, AppSettings.Values().json().getInt("atOnce"))
        assertEquals("island", AppSettings.Values().json().getString("tabBar"))
        for (bad in listOf("""{"atOnce":0}""", """{"atOnce":2.5}""", """{"atOnce":"x"}""", """{"tabBar":"side"}""", """{"wifiOnly":"yes"}""")) {
            try {
                AppSettings.Values().merge(JSONObject(bad))
                throw AssertionError("accepted $bad")
            } catch (_: CoreError) {
            }
        }
    }

    @Test fun settingsKeepEveryKey() {
        val first = AppSettings.Values().merge(JSONObject("""{"sounds":false,"nfail":false,"less":true,"saves":4,"maxAtOnce":99}"""))
        val v = first.merge(JSONObject("""{"coffeeNo":true}""")).json()
        assertFalse(v.getBoolean("sounds"))
        assertFalse(v.getBoolean("nfail"))
        assertTrue(v.getBoolean("less"))
        assertTrue(v.getBoolean("haptics"))
        assertEquals(4, v.getInt("saves"))
        assertTrue(v.getBoolean("coffeeNo"))
        assertEquals(AppSettings.MAX_AT_ONCE, v.getInt("maxAtOnce"))
    }

    @Test fun onlyAWatchedDownloadCountsAsFinished() {
        fun job(id: Long, state: String, parent: Long? = null, items: Items? = null) =
            CoreJobSnapshot(id, "download", null, state, null, null, parent, null, 0, false, items)
        val watch = Watch()
        fun news(vararg jobs: CoreJobSnapshot) = watch.see(jobs.toList())
        assertEquals(Watch.News(emptyList(), emptyList(), false), news(job(1, "done"), job(2, "running"), job(3, "running", parent = 9)))
        assertEquals(Watch.News(emptyList(), emptyList(), false), news(job(2, "running"), job(3, "done", parent = 9), job(4, "queued")))
        assertEquals(Watch.News(listOf(2), emptyList(), false), news(job(2, "done"), job(4, "running")))
        // A playlist with a failed item needs the person; the second ending with nothing left is "all done".
        assertEquals(Watch.News(emptyList(), listOf(4), true), news(job(2, "done"), job(4, "done", items = Items(3, 2, 1))))
        assertEquals(Watch.News(emptyList(), emptyList(), false), news(job(2, "done")))
    }

    @Test fun soundsThatLandTogetherAreOne() {
        var time = 10_000L
        val waiting = mutableListOf<Pair<Long, Runnable>>()
        val played = mutableListOf<String>()
        val sounder = Sounder({ played += it }, { task, delay -> waiting += time + delay to task }, { time })
        fun pass(ms: Long) {
            time += ms
            waiting.filter { it.first <= time }.also { waiting.removeAll(it) }.forEach { it.second.run() }
        }
        sounder.sound("stash")
        sounder.sound("done")
        sounder.sound("fail")
        sounder.sound("all-done")
        sounder.sound("stash") // something is playing
        pass(300)
        assertEquals(listOf("stash", "fail"), played)
        pass(1000)
        sounder.sound("done") // inside the 4 s of quiet: dropped
        sounder.sound("all-done") // waits them out
        pass(5000)
        assertEquals(listOf("stash", "fail", "all-done"), played)
    }

    @Test fun pageBackgroundColour() {
        assertEquals(0xFF111111.toInt(), BridgeJson.cssColour("rgb(17, 17, 17)"))
        assertEquals(0xFF0B0B0B.toInt(), BridgeJson.cssColour("rgba(11, 11, 11, 1)"))
        assertNull(BridgeJson.cssColour("rgba(0, 0, 0, 0)"))
        assertNull(BridgeJson.cssColour("rgb(300, 0, 0)"))
        assertNull(BridgeJson.cssColour("transparent"))
        assertNull(BridgeJson.cssColour(null))
    }
}
