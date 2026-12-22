package dev.stash.app

import android.content.ContentUris
import android.content.Context
import android.net.Uri
import android.os.Environment
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.provider.MediaStore
import org.json.JSONObject

/**
 * The Vault on Android: what is inside the base folder. That is the folder the user chose (a
 * persisted Storage Access Framework tree), or by default Downloads/Stash, which the app writes
 * through MediaStore and can list without a storage permission (it sees the files it saved).
 */
object Vault {
    const val DEFAULT_FOLDER = "stash"
    const val LEGACY_FOLDER = "Stash"

    /** Relative path of the default base folder in shared storage, with MediaStore's trailing slash. */
    val DEFAULT_RELATIVE: String = "${Environment.DIRECTORY_DOWNLOADS}/$DEFAULT_FOLDER/"

    @Volatile
    private var cachedDefaultFolder: String? = null

    /**
     * Picks the default folder name under [downloadsDir], keeping an existing `Stash` folder
     * without moving or renaming anyone's files.
     */
    internal fun resolveDefaultFolder(downloadsDir: String, existingRelativePaths: Sequence<String>): String {
        val legacyPrefix = "$downloadsDir/$LEGACY_FOLDER/"
        val currentPrefix = "$downloadsDir/$DEFAULT_FOLDER/"
        for (raw in existingRelativePaths) {
            if (raw.startsWith(legacyPrefix, ignoreCase = false)) return LEGACY_FOLDER
            if (raw.startsWith(currentPrefix, ignoreCase = false)) return DEFAULT_FOLDER
        }
        return DEFAULT_FOLDER
    }

    /** Active default folder name: `Stash` if it already exists in shared storage, else `stash`. */
    fun activeFolder(ctx: Context): String {
        cachedDefaultFolder?.let { return it }
        val downloads = Environment.DIRECTORY_DOWNLOADS
        val existing = mutableListOf<String>()
        runCatching {
            ctx.contentResolver.query(
                MediaStore.Downloads.EXTERNAL_CONTENT_URI,
                arrayOf(MediaStore.Downloads.RELATIVE_PATH),
                "${MediaStore.Downloads.RELATIVE_PATH} LIKE ?",
                arrayOf("$downloads/$DEFAULT_FOLDER/%"),
                null,
            )?.use { c ->
                while (c.moveToNext()) {
                    c.getString(0)?.let(existing::add)
                }
            }
        }
        if (existing.isEmpty()) {
            runCatching {
                val parent = Environment.getExternalStoragePublicDirectory(downloads)
                parent.list()?.firstOrNull { it.equals(LEGACY_FOLDER, ignoreCase = true) }?.let {
                    existing.add("$downloads/$it/")
                }
            }
        }
        return resolveDefaultFolder(downloads, existing.asSequence()).also { cachedDefaultFolder = it }
    }

    fun activeRelative(ctx: Context): String = "${Environment.DIRECTORY_DOWNLOADS}/${activeFolder(ctx)}/"

    fun baseName(ctx: Context): String = Store.folderName(ctx) ?: "Downloads/${activeFolder(ctx)}"

    fun list(ctx: Context, rel: String): JSONObject {
        val tree = Store.folder(ctx)
        val entries = if (tree != null) safEntries(ctx, tree, rel) else mediaEntries(ctx, rel)
        val folders = Core.ok(Core.folders())
        return BridgeJson.vault(rel, entries, folders, Core::safeName)
    }

    /** Files seen by the last listings, so a grid of pictures does not walk the folder once per file. */
    private val seen = object : LinkedHashMap<String, Pair<Uri, String>>(256, .75f, true) {
        override fun removeEldestEntry(eldest: MutableMap.MutableEntry<String, Pair<Uri, String>>?) = size > 2000
    }

    private fun seenKey(tree: Uri?, dir: String, name: String) = "$tree\n" + if (dir.isEmpty()) name else "$dir/$name"

    private fun remember(key: String, uri: Uri, size: Long, modified: Long) {
        synchronized(seen) { seen[key] = uri to "$size $modified" }
    }

    /** A listed file's URI and a stamp that changes with its content, or null when it was not listed. */
    fun listed(ctx: Context, rel: String): Pair<Uri, String>? {
        val key = seenKey(Store.folder(ctx), rel.substringBeforeLast('/', ""), rel.substringAfterLast('/'))
        return synchronized(seen) { seen[key] }
    }

    /** The content URI of a file at `rel` below the base folder, or null when there is none. */
    fun uri(ctx: Context, rel: String): Uri? {
        val tree = Store.folder(ctx)
        if (tree != null) return safFind(ctx, tree, rel)
        val dir = rel.substringBeforeLast('/', "")
        val name = rel.substringAfterLast('/')
        val relative = activeRelative(ctx) + if (dir.isEmpty()) "" else "$dir/"
        ctx.contentResolver.query(
            MediaStore.Downloads.EXTERNAL_CONTENT_URI,
            arrayOf(MediaStore.Downloads._ID),
            "${MediaStore.Downloads.RELATIVE_PATH} = ? AND ${MediaStore.Downloads.DISPLAY_NAME} = ?",
            arrayOf(relative, name), null,
        )?.use { c -> if (c.moveToFirst()) return ContentUris.withAppendedId(MediaStore.Downloads.EXTERNAL_CONTENT_URI, c.getLong(0)) }
        return null
    }

    /** A saved result (content URI) as a path below the base folder, or null when it is elsewhere. */
    fun relOf(ctx: Context, result: String): String? {
        val tree = Store.folder(ctx)
        if (tree != null) BridgeJson.relBelowTree(tree.toString(), result)?.let { return it }
        val uri = Uri.parse(result)
        if (uri.authority != MediaStore.AUTHORITY) return null
        return runCatching {
            ctx.contentResolver.query(uri, arrayOf(MediaStore.MediaColumns.RELATIVE_PATH, MediaStore.MediaColumns.DISPLAY_NAME), null, null, null)?.use { c ->
                if (!c.moveToFirst()) return null
                val relative = c.getString(0).orEmpty()
                if (!relative.startsWith(DEFAULT_RELATIVE, ignoreCase = true)) return null
                (relative.substring(DEFAULT_RELATIVE.length) + c.getString(1).orEmpty()).trim('/')
            }
        }.getOrNull()
    }

    private class Doc(val id: String, val name: String, val mime: String, val size: Long, val modified: Long)

    private fun safChildren(ctx: Context, tree: Uri, docId: String): List<Doc> {
        val uri = DocumentsContract.buildChildDocumentsUriUsingTree(tree, docId)
        val cols = arrayOf(Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE,
            Document.COLUMN_SIZE, Document.COLUMN_LAST_MODIFIED)
        val out = mutableListOf<Doc>()
        ctx.contentResolver.query(uri, cols, null, null, null)?.use { c ->
            while (c.moveToNext()) out += Doc(
                c.getString(0), c.getString(1).orEmpty(), c.getString(2).orEmpty(),
                if (c.isNull(3)) 0 else c.getLong(3), if (c.isNull(4)) 0 else c.getLong(4) / 1000,
            )
        }
        return out
    }

    /** The document ID at `rel`, walking names from the tree root; null when a part is missing. */
    private fun safWalk(ctx: Context, tree: Uri, rel: String): Doc? {
        var cur = Doc(DocumentsContract.getTreeDocumentId(tree), "", Document.MIME_TYPE_DIR, 0, 0)
        for (name in rel.split('/').filter { it.isNotEmpty() }) {
            cur = safChildren(ctx, tree, cur.id).firstOrNull { it.name == name }
                ?: safChildren(ctx, tree, cur.id).firstOrNull { it.name.equals(name, ignoreCase = true) }
                ?: return null
        }
        return cur
    }

    private fun safEntries(ctx: Context, tree: Uri, rel: String): List<BridgeJson.RawEntry> {
        val dir = safWalk(ctx, tree, rel) ?: return emptyList()
        if (dir.mime != Document.MIME_TYPE_DIR) throw CoreError("That is not a folder")
        return safChildren(ctx, tree, dir.id).map { d ->
            if (d.mime == Document.MIME_TYPE_DIR) {
                val inside = runCatching { safChildren(ctx, tree, d.id) }.getOrDefault(emptyList())
                    .filter { !it.name.startsWith(".") }
                BridgeJson.RawEntry(d.name, true, inside.filter { it.mime != Document.MIME_TYPE_DIR }.sumOf { it.size },
                    d.modified, inside.size)
            } else {
                remember(seenKey(tree, rel, d.name), DocumentsContract.buildDocumentUriUsingTree(tree, d.id), d.size, d.modified)
                BridgeJson.RawEntry(d.name, false, d.size, d.modified)
            }
        }
    }

    private fun safFind(ctx: Context, tree: Uri, rel: String): Uri? {
        val doc = safWalk(ctx, tree, rel) ?: return null
        if (doc.mime == Document.MIME_TYPE_DIR) return null
        return DocumentsContract.buildDocumentUriUsingTree(tree, doc.id)
    }

    /** Files the app saved below Downloads/stash (or an existing Downloads/Stash), as MediaStore lists them. */
    private fun mediaEntries(ctx: Context, rel: String): List<BridgeJson.RawEntry> {
        data class Row(val dir: String, val name: String, val size: Long, val modified: Long, val id: Long)
        val rows = mutableListOf<Row>()
        ctx.contentResolver.query(
            MediaStore.Downloads.EXTERNAL_CONTENT_URI,
            arrayOf(MediaStore.Downloads.RELATIVE_PATH, MediaStore.Downloads.DISPLAY_NAME, MediaStore.Downloads.SIZE,
                MediaStore.Downloads.DATE_MODIFIED, MediaStore.Downloads._ID),
            "${MediaStore.Downloads.RELATIVE_PATH} LIKE ? AND ${MediaStore.Downloads.IS_PENDING} = 0",
            arrayOf("$DEFAULT_RELATIVE%"), null,
        )?.use { c ->
            while (c.moveToNext()) {
                val raw = c.getString(0).orEmpty()
                val tail = if (raw.startsWith(DEFAULT_RELATIVE, ignoreCase = true)) raw.substring(DEFAULT_RELATIVE.length) else raw
                rows += Row(
                    tail.trim('/'), c.getString(1).orEmpty(),
                    if (c.isNull(2)) 0 else c.getLong(2), if (c.isNull(3)) 0 else c.getLong(3), c.getLong(4),
                )
            }
        }
        val out = mutableListOf<BridgeJson.RawEntry>()
        rows.filter { it.dir.equals(rel, ignoreCase = true) }.forEach {
            remember(seenKey(null, rel, it.name), ContentUris.withAppendedId(MediaStore.Downloads.EXTERNAL_CONTENT_URI, it.id), it.size, it.modified)
            out += BridgeJson.RawEntry(it.name, false, it.size, it.modified)
        }
        val prefix = if (rel.isEmpty()) "" else "$rel/"
        rows.filter { it.dir.startsWith(prefix, ignoreCase = true) && it.dir.length > prefix.length }
            .groupBy { it.dir.substring(prefix.length).substringBefore('/') }
            .forEach { (name, inside) ->
                val direct = inside.filter { it.dir.length == prefix.length + name.length }
                val subfolders = inside.map { it.dir.substring(prefix.length) }.filter { it.contains('/') }
                    .map { it.substringAfter('/').substringBefore('/') }.toSet()
                out += BridgeJson.RawEntry(name, true, direct.sumOf { it.size }, inside.maxOf { it.modified },
                    direct.size + subfolders.size)
            }
        return out
    }
}
