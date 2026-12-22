package dev.download.app

import org.json.JSONArray
import org.json.JSONObject
import java.net.URLDecoder

/**
 * Pure JSON shaping for [StashBridge] (no Android types), so it runs in JVM unit tests:
 * the call arguments the web app sends, and engine jobs in the shape `web/app/HOST.md` lists.
 */
internal object BridgeJson {
    /**
     * The web app sends a method's arguments as a JSON array (positional, as in HOST.md) or as one
     * object (named). [Args] reads either.
     */
    class Args(private val list: JSONArray?, private val named: JSONObject?) {
        val size: Int get() = list?.length() ?: if (named == null) 0 else 1

        fun opt(index: Int, name: String): Any? {
            val v = when {
                list != null -> if (index < list.length()) list.opt(index) else null
                named != null && named.has(name) -> named.opt(name)
                // A lone object is also the first argument itself, e.g. submit({url}).
                named != null && index == 0 -> named
                else -> null
            }
            return if (v == null || v == JSONObject.NULL) null else v
        }

        fun string(index: Int, name: String): String? = when (val v = opt(index, name)) {
            null -> null
            is JSONObject, is JSONArray -> null
            else -> v.toString()
        }

        fun long(index: Int, name: String): Long? = when (val v = opt(index, name)) {
            is Number -> if (v.toDouble() == Math.floor(v.toDouble())) v.toLong() else null
            is String -> v.trim().toLongOrNull()
            else -> null
        }

        fun bool(index: Int, name: String): Boolean? = when (val v = opt(index, name)) {
            is Boolean -> v
            "true" -> true
            "false" -> false
            else -> null
        }

        fun obj(index: Int, name: String): JSONObject? = opt(index, name) as? JSONObject

        fun requireString(index: Int, name: String): String =
            string(index, name)?.takeIf { it.isNotBlank() } ?: throw CoreError("Missing $name")

        fun requireLong(index: Int, name: String): Long = long(index, name) ?: throw CoreError("Missing $name")
    }

    fun args(json: String?): Args {
        val text = json?.trim().orEmpty()
        if (text.isEmpty() || text == "null") return Args(JSONArray(), null)
        return when {
            text.startsWith("[") -> Args(JSONArray(text), null)
            text.startsWith("{") -> Args(null, JSONObject(text))
            else -> throw CoreError("Bad arguments")
        }
    }

    val CONTROL_ACTIONS = setOf("pause", "resume", "retry", "cancel", "remove", "now", "stop")

    /** Engine options from a submit call: `{mode?, max_height?, playlist?}` over `prefs`. */
    fun submitOptions(prefs: JSONObject, req: JSONObject): JSONObject {
        val o = JSONObject(prefs.toString())
        req.optString("mode").takeIf { it == "video" || it == "audio" }?.let { o.put("mode", it) }
        if (req.has("max_height")) {
            val h = req.opt("max_height")
            when {
                h == null || h == JSONObject.NULL -> o.put("max_height", JSONObject.NULL)
                h is Number && h.toInt() > 0 -> o.put("max_height", h.toInt())
                else -> throw CoreError("max_height must be a positive number")
            }
        }
        // The engine checks their values. A saved wish for whole playlists does not apply to a part of one video.
        for (key in listOf("start", "end")) if (req.has(key)) o.put(key, req.get(key))
        for (key in listOf("stop_after", "stop_at")) if (req.has(key)) o.put(key, (req.get(key) as? Number)?.toLong() ?: req.get(key))
        if (o.optDouble("start", 0.0) > 0.0 || !o.isNull("end")) o.put("playlist", false)
        (req.opt("playlist") as? Boolean)?.let { o.put("playlist", it) }
        return o
    }

    /**
     * One engine job (`Core.jobs`/`Core.changes` JSON) in the host shape. `rel` turns a saved result (a
     * content URI) into its path below the base folder, or null when it is not inside it.
     */
    fun job(j: JSONObject, rel: (String) -> String?): JSONObject {
        val results = j.optJSONArray("results") ?: JSONArray()
        val paths = JSONArray()
        val files = JSONArray()
        for (i in 0 until results.length()) {
            val r = results.optString(i)
            val p = rel(r)
            if (p != null) paths.put(p)
            files.put((p ?: r).substringAfterLast('/').let(::decodeName))
        }
        val o = JSONObject()
        for (key in listOf("id", "kind", "state", "url", "title", "site", "progress", "bytes", "error", "error_code",
            "stage", "thumbnail", "options", "parent", "index", "created", "updated", "folder")) {
            o.put(key, if (j.has(key)) j.get(key) else JSONObject.NULL)
        }
        if (!j.has("bytes")) o.put("bytes", 0)
        o.put("attempts", j.optInt("attempts"))
        o.put("missing_subtitles", j.optJSONArray("missing_subtitles") ?: JSONArray())
        o.put("live", j.optBoolean("live_radio", j.optBoolean("live", false)))
        o.put("priority", j.optBoolean("priority", false))
        o.put("files", files)
        o.put("paths", paths)
        j.optJSONObject("items")?.let { o.put("items", it) }
        return o
    }

    /** `Core.changes` → `{rev, full, jobs, removed}` in the host shape. */
    fun changes(c: JSONObject, rel: (String) -> String?): JSONObject {
        val jobs = JSONArray()
        c.optJSONArray("jobs")?.let { a -> for (i in 0 until a.length()) jobs.put(job(a.getJSONObject(i), rel)) }
        return JSONObject()
            .put("rev", c.optLong("rev"))
            .put("full", c.optBoolean("full"))
            .put("jobs", jobs)
            .put("removed", c.optJSONArray("removed") ?: JSONArray())
    }

    private fun decodeName(s: String): String = if (s.contains('%')) runCatching { URLDecoder.decode(s, "UTF-8") }.getOrDefault(s) else s

    /**
     * Path of a Storage Access Framework document below a tree, from their URIs alone:
     * `content://a/tree/primary%3ADownload%2FStash/document/primary%3ADownload%2FStash%2FYouTube%2Fx.mp4`
     * with tree `content://a/tree/primary%3ADownload%2FStash` gives `YouTube/x.mp4`. Works for
     * providers whose document IDs are paths (shared storage); others give null.
     */
    fun relBelowTree(tree: String, doc: String): String? {
        val treeAuthority = tree.substringAfter("content://", "").substringBefore('/')
        val docAuthority = doc.substringAfter("content://", "").substringBefore('/')
        if (treeAuthority.isEmpty() || treeAuthority != docAuthority) return null
        val treeId = segmentAfter(tree, "/tree/") ?: return null
        val docId = segmentAfter(doc, "/document/") ?: return null
        val prefix = if (treeId.endsWith("/") || treeId.endsWith(":")) treeId else "$treeId/"
        if (!docId.startsWith(prefix)) return null
        return docId.removePrefix(prefix).trim('/').ifEmpty { null }
    }

    private fun segmentAfter(uri: String, marker: String): String? {
        val i = uri.indexOf(marker)
        if (i < 0) return null
        val raw = uri.substring(i + marker.length).substringBefore('/')
        return runCatching { URLDecoder.decode(raw, "UTF-8") }.getOrNull()
    }

    /** Media type of a file name's extension, as `rust/engine/src/rules.rs` `MediaType::of_extension`. */
    fun typeOf(ext: String): String? = when (ext.lowercase()) {
        "mp4", "mkv", "webm", "mov", "m4v", "avi", "ts", "flv", "3gp" -> "video"
        "mp3", "m4a", "aac", "opus", "ogg", "oga", "flac", "wav", "weba", "alac" -> "audio"
        "jpg", "jpeg", "png", "webp", "heic", "avif", "bmp" -> "photo"
        "gif" -> "gif"
        "srt", "vtt", "ass", "ssa", "ttml", "lrc" -> "captions"
        "m3u", "m3u8", "pls" -> "playlist"
        else -> null
    }

    /** A path below the base folder from the web app, normalised to `a/b`; null when it would leave it. */
    fun cleanRel(rel: String?): String? {
        val parts = rel.orEmpty().replace('\\', '/').split('/').filter { it.isNotEmpty() && it != "." }
        if (parts.any { it == ".." || it.startsWith(".") || it.contains('\u0000') }) return null
        return parts.joinToString("/")
    }

    /** One entry of a Vault directory as the platform lists it; `modified` is in Unix seconds. */
    data class RawEntry(val name: String, val dir: Boolean, val size: Long, val modified: Long, val items: Int = 0)

    /** Path of each folder in a Vault tree (`Core.folders`), by sanitised names as on disk. */
    fun treePaths(tree: JSONObject, sanitize: (String) -> String): Map<Long, String> {
        val folders = tree.optJSONArray("folders") ?: JSONArray()
        val byId = (0 until folders.length()).map { folders.getJSONObject(it) }.associateBy { it.optLong("id") }
        val out = mutableMapOf<Long, String>()
        for ((id, _) in byId) {
            val names = mutableListOf<String>()
            var cur: JSONObject? = byId[id]
            var whole = true
            while (cur != null) {
                if (names.size >= byId.size) { whole = false; break } // a cycle
                names += sanitize(cur.optString("name"))
                val parent = if (!cur.has("parent") || cur.isNull("parent")) null else cur.optLong("parent")
                cur = if (parent == null) null else byId[parent].also { if (it == null) whole = false }
            }
            if (whole) out[id] = names.reversed().joinToString("/")
        }
        return out
    }

    /**
     * The Vault listing of `rel` in the host shape, as `rust/engine/src/vault.rs` `list` builds it:
     * hidden names skipped, folders by name with their rule and colour from the tree (folders made in
     * the app before anything was saved into them included), files newest first.
     */
    fun vault(rel: String, entries: List<RawEntry>, tree: JSONObject, sanitize: (String) -> String): JSONObject {
        val folders = tree.optJSONArray("folders") ?: JSONArray()
        val byId = (0 until folders.length()).map { folders.getJSONObject(it) }.associateBy { it.optLong("id") }
        val paths = treePaths(tree, sanitize)
        fun folderAt(path: String): JSONObject? =
            paths.entries.firstOrNull { it.value.equals(path, ignoreCase = true) }?.let { byId[it.key] }
        fun join(name: String) = if (rel.isEmpty()) name else "$rel/$name"
        fun folderJson(name: String, items: Int, size: Long): JSONObject {
            val o = JSONObject().put("name", name).put("path", join(name)).put("items", items).put("size", size)
            folderAt(join(name))?.let { f ->
                o.put("id", f.optLong("id"))
                f.optJSONObject("rule")?.let { o.put("rule", it) }
                if (f.has("colour") && !f.isNull("colour")) o.put("colour", f.optString("colour"))
            }
            return o
        }
        val outFolders = mutableListOf<JSONObject>()
        val outFiles = mutableListOf<JSONObject>()
        for (e in entries) {
            if (e.name.isEmpty() || e.name.startsWith(".")) continue
            if (e.dir) outFolders += folderJson(e.name, e.items, e.size)
            else {
                val ext = e.name.substringAfterLast('.', "").lowercase()
                val f = JSONObject().put("name", e.name).put("path", join(e.name)).put("ext", ext)
                    .put("size", e.size).put("modified", e.modified)
                typeOf(ext)?.let { f.put("type", it) }
                outFiles += f
            }
        }
        val parent: Long? = if (rel.isEmpty()) null else folderAt(rel)?.optLong("id")
        if (rel.isEmpty() || parent != null) {
            for (f in byId.values.sortedBy { it.optLong("order") }) {
                val p = if (f.isNull("parent") || !f.has("parent")) null else f.optLong("parent")
                if (p != parent) continue
                val name = sanitize(f.optString("name"))
                if (outFolders.none { it.optString("name").equals(name, ignoreCase = true) }) outFolders += folderJson(name, 0, 0)
            }
        }
        outFolders.sortBy { it.optString("name").lowercase() }
        outFiles.sortWith(compareByDescending<JSONObject> { it.optLong("modified") }.thenBy { it.optString("name") })
        return JSONObject().put("path", rel).put("folders", JSONArray(outFolders)).put("files", JSONArray(outFiles))
    }

    /** An opaque CSS `rgb(r, g, b)` / `rgba(r, g, b, 1)` colour as an ARGB int; null for anything else. */
    fun cssColour(css: String?): Int? {
        val m = Regex("""rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*(?:,\s*([\d.]+)\s*)?\)""").matchEntire(css?.trim().orEmpty()) ?: return null
        val (r, g, b) = m.destructured.toList().take(3).map { it.toInt() }
        if (listOf(r, g, b).any { it > 255 }) return null
        val a = m.groupValues[4]
        if (a.isNotEmpty() && a.toDoubleOrNull() != 1.0) return null
        return (0xFF shl 24) or (r shl 16) or (g shl 8) or b
    }

    /** The JS snippet that settles a pending bridge call. Every value is a JSON literal. */
    fun resolveScript(callId: String, ok: Boolean, payload: String): String =
        "window.__stashResolve&&window.__stashResolve(${JSONObject.quote(callId)},$ok,${JSONObject.quote(payload)})"
}
