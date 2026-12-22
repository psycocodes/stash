package dev.stash.app

import android.content.Context
import android.content.ContentValues
import android.content.Intent
import android.net.Uri
import android.os.Environment
import android.provider.DocumentsContract
import android.provider.MediaStore
import android.util.Log
import org.json.JSONObject
import java.io.InputStream

/** The user's chosen output folder (a persisted Storage Access Framework tree grant). */
object Store {
    private fun prefs(ctx: Context) = ctx.getSharedPreferences("settings", Context.MODE_PRIVATE)

    fun folder(ctx: Context): Uri? {
        val s = prefs(ctx).getString("tree", null) ?: return null
        val uri = Uri.parse(s)
        return if (hasWriteGrant(ctx, uri)) uri else null
    }

    fun setFolder(ctx: Context, uri: Uri) {
        val flags = Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
        ctx.contentResolver.takePersistableUriPermission(uri, flags)
        prefs(ctx).edit().putString("tree", uri.toString()).apply()
        runCatching { resumeAfterFolder(ctx, uri) }.onFailure { Log.w("Store", "resume after folder", it) }
    }

    /** What waited for a folder that could no longer be opened now saves into [tree]. */
    private fun resumeAfterFolder(ctx: Context, tree: Uri) {
        synchronized(shareSubmission) {
            val prefs = sharePrefs(ctx)
            val edit = prefs.edit()
            for ((key, value) in prefs.all) {
                if (!key.startsWith("job:")) continue
                val output = ShareOutput.read(JSONObject(value as String))
                if (output.tree != null && Finalizer.folderGone(ctx, output.tree)) {
                    edit.putString(key, output.copy(tree = tree).json().toString())
                }
            }
            edit.commit()
        }
        Core.ensure(ctx)
        val lost = Finalizer.folderLost(Core.ok(Core.jobs()).getJSONArray("jobs").objects())
        lost.forEach { Core.control(it, "retry") }
        if (lost.isNotEmpty()) DownloadWorker.kick(ctx)
    }

    /**
     * Files saved for job [id] and not yet reported to the engine, so a run that dies can take them back.
     * shortcut: a kill inside one file's copy can leave its `.dlpart-` document in a picked folder.
     */
    internal fun recordPublished(ctx: Context, id: Long, uri: Uri) {
        val prefs = sharePrefs(ctx)
        prefs.edit().putStringSet("saved:$id", prefs.getStringSet("saved:$id", emptySet()).orEmpty() + uri.toString()).commit()
    }

    internal fun takePublished(ctx: Context, id: Long): List<Uri> {
        val prefs = sharePrefs(ctx)
        val saved = prefs.getStringSet("saved:$id", null) ?: return emptyList()
        prefs.edit().remove("saved:$id").apply()
        return saved.map(Uri::parse)
    }

    fun folderName(ctx: Context): String? {
        val uri = folder(ctx) ?: return null
        val id = DocumentsContract.getTreeDocumentId(uri)
        return id.substringAfterLast(':').ifEmpty { id.substringBefore(':') }.substringAfterLast('/').ifEmpty { "Storage root" }
    }

    fun pickIntent(): Intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).addFlags(
        Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION,
    )

    fun needsShareFolder(ctx: Context): Boolean = prefs(ctx).contains("tree") && folder(ctx) == null

    fun shareFolderName(ctx: Context): String = folderName(ctx)
        ?: if (needsShareFolder(ctx)) "Choose a folder" else "Downloads/${Vault.activeFolder(ctx)}"

    fun useDownloads(ctx: Context) {
        // Existing Stash jobs retain their captured tree, so leave its persisted grant alone.
        prefs(ctx).edit().remove("tree").apply()
    }

    internal fun shareOutput(ctx: Context, fileName: String? = null): ShareOutput {
        val tree = folder(ctx)
        if (tree == null && needsShareFolder(ctx)) throw CoreError("Choose your output folder again")
        return ShareOutput(tree, fileName)
    }

    internal fun sharePreferences(ctx: Context, siteKey: String): ShareSettings? = sharePrefs(ctx)
        .getString("site:$siteKey", null)?.let { ShareSettings.read(JSONObject(it), remember = true) }

    internal fun rememberShare(ctx: Context, siteKey: String, settings: ShareSettings) {
        val edit = sharePrefs(ctx).edit()
        if (settings.remember) edit.putString("site:$siteKey",
            settings.engineOptions().put("embed_thumbnail", settings.embedThumbnail).toString())
        else edit.remove("site:$siteKey")
        edit.apply()
    }

    internal val shareSubmission = Any()

    internal fun recordShareOutput(ctx: Context, ids: List<Long>, output: ShareOutput) {
        val edit = sharePrefs(ctx).edit()
        ids.forEach { edit.putString("job:$it", output.json().toString()) }
        if (!edit.commit()) throw CoreError("Could not save the output location")
    }

    internal fun shareOutputForJob(ctx: Context, job: JSONObject): ShareOutput? = synchronized(shareSubmission) {
        val prefs = sharePrefs(ctx)
        val text = prefs.getString("job:${job.getLong("id")}", null)
            ?: job.longOrNull("parent")?.let { prefs.getString("job:$it", null) }
        text?.let { ShareOutput.read(JSONObject(it)) }
    }

    /** Job [id] asked for a GIF and was saved as its MP4: the result notification says so. */
    internal fun recordKeptMp4(ctx: Context, id: Long) = sharePrefs(ctx).edit().putBoolean("mp4:$id", true).apply()

    internal fun keptMp4(ctx: Context, id: Long): Boolean = sharePrefs(ctx).getBoolean("mp4:$id", false)

    internal fun forgetShareOutput(ctx: Context, id: Long) {
        sharePrefs(ctx).edit().remove("job:$id").apply()
    }

    internal fun recordDraftJobs(ctx: Context, requestId: String, ids: List<Long>) {
        val edit = sharePrefs(ctx).edit()
        if (ids.isEmpty()) edit.remove("draft:$requestId") else edit.putString("draft:$requestId", ids.joinToString(","))
        edit.apply()
    }

    internal fun takeOrphanedDraftJobs(ctx: Context, activeIds: Set<String>): List<Long> {
        val prefs = sharePrefs(ctx)
        val all = prefs.all
        val orphans = mutableListOf<Long>()
        val edit = prefs.edit()
        for ((key, value) in all) {
            if (!key.startsWith("draft:")) continue
            val reqId = key.removePrefix("draft:")
            if (reqId in activeIds) continue
            (value as? String)?.split(',')?.mapNotNull { it.toLongOrNull() }?.let { orphans += it }
            edit.remove(key)
        }
        if (orphans.isNotEmpty()) edit.apply()
        return orphans
    }

    private fun sharePrefs(ctx: Context) = ctx.getSharedPreferences("stash", Context.MODE_PRIVATE)

    internal fun hasWriteGrant(ctx: Context, uri: Uri): Boolean =
        ctx.contentResolver.persistedUriPermissions.any { it.uri == uri && it.isWritePermission }
}

/** A Stash destination captured when the user confirms. A revoked custom grant fails closed. */
internal data class ShareOutput(
    val tree: Uri?,
    val fileName: String?,
    val coverUrl: String? = null,
    val subfolder: String? = null,
) {
    fun json() = JSONObject().put("tree", tree?.toString() ?: JSONObject.NULL)
        .put("fileName", fileName ?: JSONObject.NULL)
        .put("coverUrl", coverUrl ?: JSONObject.NULL)
        .put("subfolder", subfolder ?: JSONObject.NULL)

    fun stem(default: String, ext: String): String {
        val custom = fileName ?: return default
        val suffix = ".$ext"
        return if (ext.isNotEmpty() && custom.endsWith(suffix, ignoreCase = true) && custom.length > suffix.length)
            custom.dropLast(suffix.length) else custom
    }

    fun write(ctx: Context, folder: String?, stem: String, ext: String, mime: String, input: InputStream): Uri {
        val cr = ctx.contentResolver
        if (tree != null) {
            if (!Store.hasWriteGrant(ctx, tree)) throw CoreError("Choose your output folder again and retry")
            return Saf.write(cr, tree, Saf.dir(cr, tree, folder), stem, ext, mime, input)
        }

        val name = if (ext.isEmpty()) stem else "$stem.$ext"
        // The default base folder is Downloads/stash (or existing Downloads/Stash); Vault rules route into folders below it.
        val path = listOfNotNull(Environment.DIRECTORY_DOWNLOADS, Vault.activeFolder(ctx), folder).joinToString("/")
        val values = ContentValues().apply {
            put(MediaStore.Downloads.DISPLAY_NAME, name)
            put(MediaStore.Downloads.MIME_TYPE, mime)
            put(MediaStore.Downloads.RELATIVE_PATH, path)
            put(MediaStore.Downloads.IS_PENDING, 1)
        }
        val doc = cr.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values)
            ?: throw CoreError("Cannot create $name in Downloads")
        try {
            (cr.openOutputStream(doc, "w") ?: throw CoreError("Cannot write $name")).use { out -> input.copyTo(out, 256 * 1024) }
            val published = ContentValues().apply { put(MediaStore.Downloads.IS_PENDING, 0) }
            if (cr.update(doc, published, null, null) != 1) throw CoreError("Cannot publish $name")
            return doc
        } catch (e: Exception) {
            runCatching { cr.delete(doc, null, null) }
            throw e
        }
    }

    companion object {
        fun read(o: JSONObject) = ShareOutput(
            o.str("tree")?.let(Uri::parse),
            o.str("fileName"),
            o.str("coverUrl"),
            o.str("subfolder"),
        )
    }
}
