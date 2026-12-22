package dev.download.app

import android.content.Context
import org.json.JSONObject

class CoreError(message: String) : Exception(message)

/** JNI bridge to the shared Rust engine (rust/android). Calls exchange JSON strings. */
object Core {
    init {
        System.loadLibrary("download_core")
    }

    @JvmStatic external fun init(dir: String, caps: String): String
    @JvmStatic external fun preview(text: String, opts: String): String
    @JvmStatic external fun probeShare(url: String, opts: String): String
    @JvmStatic external fun safeName(name: String): String
    @JvmStatic external fun submit(text: String, opts: String): String
    /** Queue the links in `text` with exactly `opts` into `folder` ("": the Vault rules choose): `{jobs, skipped}`. */
    @JvmStatic external fun stash(text: String, opts: String, folder: String): String
    /** `{links:[{url, site}], options}`: what [stash] would take from `text`. No network. */
    @JvmStatic external fun links(text: String): String
    /** `{title, site, thumbnail, duration, kind, count}` of a link, read from its site. */
    @JvmStatic external fun probe(url: String): String
    /** The Vault folder tree `{next_id, folders}`. */
    @JvmStatic external fun folders(): String
    /** One folder operation (create, edit, remove, restore; see rust/android/src/folders.rs); answers with `tree`. */
    @JvmStatic external fun editFolders(op: String): String
    /** `{folder, id, rule}` a new download of `url` is routed to; `type` may be "" (null folder: the base folder). */
    @JvmStatic external fun route(url: String, type: String): String
    /** `{rules}` in the order they win. */
    @JvmStatic external fun rules(): String
    @JvmStatic external fun jobs(): String
    @JvmStatic external fun changes(since: Long): String
    @JvmStatic external fun setPrefs(opts: String): String
    @JvmStatic external fun control(id: Long, action: String): String
    @JvmStatic external fun runNext(): String
    /** How many workers call [runNext], so "Do it now" knows when it must make room. */
    @JvmStatic external fun slots(n: Int): String
    /** The finaliser's stage of a job: `joining` or `saving`. */
    @JvmStatic external fun stage(id: Long, stage: String): String
    @JvmStatic external fun ready(): String
    @JvmStatic external fun finalized(id: Long, result: String): String
    @JvmStatic external fun recordImport(result: String): String
    @JvmStatic external fun clearFinished(): String
    @JvmStatic external fun hasWork(): String
    @JvmStatic external fun sites(): String
    @JvmStatic external fun cutSubtitle(path: String, from: Double, to: Double): String
    @JvmStatic external fun gifBegin(path: String, width: Int, height: Int, delayCs: Int): Long
    @JvmStatic external fun gifFrame(handle: Long, argb: IntArray): String
    @JvmStatic external fun gifEnd(handle: Long): String

    @Volatile private var started = false

    /** Open the engine once per process; data lives in app-private storage. */
    fun ensure(ctx: Context) {
        if (started) return
        synchronized(this) {
            if (started) return
            // MediaMuxer merges H.264/H.265+AAC (MP4) and VP9+Opus (WebM). AV1-in-MP4 stays off: unverified on devices.
            ok(init(ctx.applicationContext.filesDir.resolve("engine").path, ""))
            started = true
        }
    }

    /** Parse an engine response, turning `{"error": ...}` into [CoreError]. */
    fun ok(response: String): JSONObject {
        val o = JSONObject(response)
        if (o.has("error")) throw CoreError(o.getString("error"))
        return o
    }
}
