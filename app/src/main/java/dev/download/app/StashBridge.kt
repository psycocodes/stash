package dev.download.app

import android.content.ClipboardManager
import android.content.Intent
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.webkit.JavascriptInterface
import android.webkit.WebView
import org.json.JSONArray
import org.json.JSONObject
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors

/**
 * The Android side of `web/app/HOST.md`. The web app calls
 * `window.StashNative.call(callId, method, argsJson)`; each call runs off the main thread (the main
 * thread only where Android requires it) and is settled with
 * `window.__stashResolve(callId, ok, payload)`: the result's JSON text on success, else the
 * user-facing error message.
 */
class StashBridge(private val host: HostActivity, private val web: WebView) {
    private val main = Handler(Looper.getMainLooper())
    private val io: ExecutorService = Executors.newFixedThreadPool(3) { r -> Thread(r, "stash-bridge").apply { isDaemon = true } }
    @Volatile private var closed = false

    /** Calls answered later by the activity (permission prompts, the folder picker). */
    private var pendingPermission: Pair<String, String>? = null
    private var pendingFolder: String? = null

    @JavascriptInterface
    fun call(callId: String?, method: String?, argsJson: String?) {
        val id = callId ?: return
        val name = method.orEmpty()
        if (name !in METHODS) {
            fail(id, "Unknown method $name")
            return
        }
        when (name) {
            // Main-thread calls: clipboard access and anything that starts another screen.
            "clipboard", "requestPermission", "chooseFolder", "open" -> main.post { guard(id) { onMain(id, name, BridgeJson.args(argsJson)) } }
            else -> io.execute { guard(id) { done(id, invoke(name, BridgeJson.args(argsJson))) } }
        }
    }

    fun close() {
        closed = true
        io.shutdownNow()
    }

    private inline fun guard(id: String, block: () -> Unit) {
        try {
            block()
        } catch (e: CoreError) {
            fail(id, e.message ?: "Something went wrong")
        } catch (e: Exception) {
            Log.w("StashBridge", "call failed", e)
            fail(id, e.message ?: "Something went wrong")
        }
    }

    private fun done(id: String, result: Any?) = settle(id, true, when (result) {
        null -> "null"
        is JSONObject, is JSONArray -> result.toString()
        is String -> JSONObject.quote(result)
        else -> result.toString()
    })

    private fun fail(id: String, message: String) = settle(id, false, message)

    private fun settle(id: String, ok: Boolean, payload: String) {
        if (closed) return
        val script = BridgeJson.resolveScript(id, ok, payload)
        main.post { if (!closed) web.evaluateJavascript(script, null) }
    }

    private fun ctx() = host.applicationContext

    private fun prefs(): JSONObject = Core.ok(Core.jobs()).getJSONObject("prefs")

    /** Saved results as paths below the base folder. A MediaStore result costs a query, so answers are kept. */
    private val rels = object : LinkedHashMap<String, String>(64, .75f, true) {
        override fun removeEldestEntry(eldest: MutableMap.MutableEntry<String, String>?) = size > 512
    }

    private fun rel(result: String): String? {
        val app = ctx()
        val key = (Store.folder(app)?.toString() ?: "") + "\n" + result
        synchronized(rels) { rels[key]?.let { return it.ifEmpty { null } } }
        val r = Vault.relOf(app, result)
        synchronized(rels) { rels[key] = r ?: "" }
        return r
    }

    private fun mapJobs(c: JSONObject): JSONObject {
        val changed = c.optJSONArray("jobs")?.objects().orEmpty()
        val all = if (changed.any { it.optString("kind") == "playlist" }) Core.ok(Core.jobs()).getJSONArray("jobs").objects() else null
        return BridgeJson.changes(c, all, ::rel)
    }

    private fun job(id: Long): JSONObject? {
        val all = Core.ok(Core.jobs()).getJSONArray("jobs").objects()
        val j = all.firstOrNull { it.optLong("id") == id } ?: return null
        return BridgeJson.job(j, all, ::rel)
    }

    private fun invoke(method: String, a: BridgeJson.Args): Any? {
        val app = ctx()
        Core.ensure(app)
        return when (method) {
            "info" -> JSONObject().put("app", "stash").put("version", host.versionName()).put("folder", Vault.baseName(app))
            "launch" -> host.takeLaunch()
            "submit" -> submit(a.obj(0, "request") ?: throw CoreError("Missing link"))
            "control" -> {
                val id = a.requireLong(0, "id")
                val action = a.requireString(1, "action")
                if (action !in BridgeJson.CONTROL_ACTIONS) throw CoreError("Unknown action $action")
                Core.ok(Core.control(id, action))
                if (action in setOf("resume", "retry", "now")) DownloadWorker.kick(app)
                if (action == "remove") JSONObject().put("removed", id) else job(id) ?: JSONObject().put("removed", id)
            }
            "changes" -> mapJobs(Core.ok(Core.changes(a.long(0, "since") ?: 0L)))
            "vault" -> {
                val rel = BridgeJson.cleanRel(a.string(0, "path")) ?: throw CoreError("That folder is outside the base folder")
                Vault.list(app, rel)
            }
            "folders" -> Core.ok(Core.folders())
            "createFolder" -> {
                val req = a.obj(0, "folder") ?: throw CoreError("Missing folder")
                val op = JSONObject().put("op", "create")
                for (k in listOf("name", "parent", "rule", "colour")) if (req.has(k)) op.put(k, req.get(k))
                val r = Core.ok(Core.editFolders(op.toString()))
                JSONObject().put("id", r.get("id")).put("tree", r.get("tree"))
            }
            "editFolder" -> {
                val op = JSONObject().put("op", "edit").put("id", a.requireLong(0, "id"))
                val edit = a.obj(1, "edit") ?: JSONObject()
                for (k in listOf("name", "rule", "colour", "move", "take")) if (edit.has(k)) op.put(k, edit.get(k))
                Core.ok(Core.editFolders(op.toString())).get("tree")
            }
            "removeFolder" -> {
                val op = JSONObject().put("op", "remove").put("id", a.requireLong(0, "id"))
                    .put("keep", a.bool(1, "keepContents") ?: true)
                val r = Core.ok(Core.editFolders(op.toString()))
                JSONObject().put("removed", r.get("removed")).put("tree", r.get("tree"))
            }
            "prefs" -> prefs()
            "setPrefs" -> {
                val o = a.obj(0, "options") ?: throw CoreError("Missing options")
                val merged = JSONObject(prefs().toString())
                for (k in o.keys()) merged.put(k, o.get(k))
                Core.ok(Core.setPrefs(merged.toString()))
                prefs()
            }
            "permission" -> host.permissionState(a.requireString(0, "kind"))
            "settings" -> AppSettings.read(app).json()
            "setSettings" -> {
                val o = a.obj(0, "settings") ?: throw CoreError("Missing settings")
                val before = AppSettings.read(app)
                val after = before.merge(o)
                AppSettings.write(app, after)
                if (after.atOnce != before.atOnce || after.wifiOnly != before.wifiOnly || after.background != before.background) {
                    if (runCatching { Core.ok(Core.hasWork()).getBoolean("work") }.getOrDefault(false)) DownloadWorker.kick(app)
                }
                if (after.onboarded && !before.onboarded) main.post { host.onOnboarded() }
                after.json()
            }
            else -> throw CoreError("Unknown method $method")
        }
    }

    private fun submit(req: JSONObject): JSONObject {
        val app = ctx()
        val url = req.optString("url").trim()
        if (url.isEmpty()) throw CoreError("Paste a link first")
        if (Store.needsShareFolder(app)) throw CoreError("stash lost access to your folder. Choose it again in Settings")
        val opts = BridgeJson.submitOptions(prefs(), req)
        val folder = req.optString("folder").let { if (req.isNull("folder")) "" else it }
        val folderRel = BridgeJson.cleanRel(folder) ?: throw CoreError("That folder is outside the base folder")
        val jobs = Core.ok(Core.submitTo(url, opts.toString(), folderRel)).getJSONArray("jobs").objects()
        DownloadWorker.kick(app)
        val first = jobs.firstOrNull() ?: throw CoreError("No link found in the text")
        return job(first.getLong("id")) ?: BridgeJson.job(first, null) { null }
    }

    private fun onMain(id: String, method: String, a: BridgeJson.Args) {
        when (method) {
            "clipboard" -> {
                // Android lets the app in focus read the clipboard (and shows its own notice); otherwise "".
                val text = runCatching {
                    host.getSystemService(ClipboardManager::class.java).primaryClip
                        ?.takeIf { it.itemCount > 0 }?.getItemAt(0)?.coerceToText(host)?.toString()
                }.getOrNull().orEmpty()
                done(id, text)
            }
            "open" -> {
                val rel = BridgeJson.cleanRel(a.string(0, "path"))?.takeIf { it.isNotEmpty() }
                    ?: throw CoreError("No such file")
                io.execute {
                    guard(id) {
                        val uri = Vault.uri(ctx(), rel) ?: throw CoreError("That file is no longer there")
                        main.post {
                            guard(id) {
                                host.openFile(uri, rel)
                                done(id, JSONObject())
                            }
                        }
                    }
                }
            }
            "requestPermission" -> {
                val kind = a.requireString(0, "kind")
                if (pendingPermission != null) throw CoreError("Already asking")
                val now = host.permissionState(kind)
                if (now == "granted") done(id, now) else {
                    pendingPermission = id to kind
                    if (!host.requestPermission(kind)) {
                        pendingPermission = null
                        done(id, host.permissionState(kind))
                    }
                }
            }
            "chooseFolder" -> {
                if (pendingFolder != null) throw CoreError("The folder picker is already open")
                pendingFolder = id
                host.chooseFolder()
            }
        }
    }

    /** The activity reports back: a permission prompt or the settings screen returned. */
    fun permissionResult() {
        val (id, kind) = pendingPermission ?: return
        pendingPermission = null
        io.execute { guard(id) { done(id, host.permissionState(kind)) } }
    }

    fun hasPendingPermission() = pendingPermission != null

    /** The folder picker returned: the new folder's label, or null when nothing was chosen. */
    fun folderResult(label: String?) {
        val id = pendingFolder ?: return
        pendingFolder = null
        done(id, label?.let { JSONObject().put("label", it) })
    }

    companion object {
        val METHODS = setOf(
            "info", "launch", "submit", "control", "changes", "vault", "open", "folders", "createFolder", "editFolder",
            "removeFolder", "prefs", "setPrefs", "clipboard", "permission", "requestPermission", "chooseFolder",
            "settings", "setSettings",
        )
    }
}
