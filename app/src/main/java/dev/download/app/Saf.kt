package dev.download.app

import android.content.ContentResolver
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.webkit.MimeTypeMap
import java.io.File
import java.io.InputStream
import java.util.UUID

/** Writing into the user's folder through the Storage Access Framework. */
object Saf {
    fun mimeFor(ext: String): String =
        MimeTypeMap.getSingleton().getMimeTypeFromExtension(ext.lowercase()) ?: "application/octet-stream"

    fun root(tree: Uri): Uri = DocumentsContract.buildDocumentUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree))

    private fun children(cr: ContentResolver, tree: Uri, dir: Uri): List<Triple<String, String, String>> {
        val uri = DocumentsContract.buildChildDocumentsUriUsingTree(tree, DocumentsContract.getDocumentId(dir))
        val out = mutableListOf<Triple<String, String, String>>()
        cr.query(uri, arrayOf(Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE), null, null, null)?.use { c ->
            while (c.moveToNext()) out += Triple(c.getString(0), c.getString(1) ?: "", c.getString(2) ?: "")
        }
        return out
    }

    /** Find or create the nested folder `path` ("a/b") under the tree root. */
    fun dir(cr: ContentResolver, tree: Uri, path: String?): Uri {
        var dir = root(tree)
        for (name in path.orEmpty().split('/').filter { it.isNotBlank() }) {
            val existing = children(cr, tree, dir).firstOrNull { it.second == name && it.third == Document.MIME_TYPE_DIR }
            dir = if (existing != null) {
                DocumentsContract.buildDocumentUriUsingTree(tree, existing.first)
            } else {
                DocumentsContract.createDocument(cr, dir, Document.MIME_TYPE_DIR, name) ?: throw CoreError("Cannot create folder \"$name\"")
            }
        }
        return dir
    }

    /** `stem.ext`, or `stem (n).ext` if taken. */
    fun uniqueName(cr: ContentResolver, tree: Uri, dir: Uri, stem: String, ext: String): String {
        val taken = children(cr, tree, dir).map { it.second }.toSet()
        var n = 0
        while (true) {
            val base = if (n == 0) stem else "$stem ($n)"
            val name = if (ext.isEmpty()) base else "$base.$ext"
            if (name !in taken) return name
            n++
        }
    }

    /** Publish a completed copy by rename when the provider supports it. */
    fun write(cr: ContentResolver, tree: Uri, dir: Uri, stem: String, ext: String, mime: String, input: InputStream): Uri {
        val name = uniqueName(cr, tree, dir, stem, ext)
        val temp = DocumentsContract.createDocument(cr, dir, mime, ".dlpart-${UUID.randomUUID()}")
            ?: throw CoreError("Cannot create temporary document in the output folder")
        var published = false
        try {
            (cr.openOutputStream(temp, "w") ?: throw CoreError("Cannot write \"$name\"")).use { out -> input.copyTo(out, 256 * 1024) }
            val renamed = try {
                DocumentsContract.renameDocument(cr, temp, name)
            } catch (_: Exception) {
                null
            }
            if (renamed != null) {
                published = true
                return renamed
            }

            // Some providers cannot rename documents. Fall back to a direct final copy.
            val doc = DocumentsContract.createDocument(cr, dir, mime, name)
                ?: throw CoreError("Cannot create \"$name\" in the output folder")
            try {
                (cr.openInputStream(temp) ?: throw CoreError("Cannot read temporary document")).use { source ->
                    (cr.openOutputStream(doc, "w") ?: throw CoreError("Cannot write \"$name\"")).use { out -> source.copyTo(out, 256 * 1024) }
                }
                return doc
            } catch (e: Exception) {
                runCatching { DocumentsContract.deleteDocument(cr, doc) }
                throw e
            }
        } finally {
            if (!published) runCatching { DocumentsContract.deleteDocument(cr, temp) }
        }
    }

    fun name(cr: ContentResolver, doc: Uri): String? =
        cr.query(doc, arrayOf(DocumentsContract.Document.COLUMN_DISPLAY_NAME), null, null, null)?.use { c ->
            if (c.moveToFirst()) c.getString(0) else null
        }

    fun writeFile(cr: ContentResolver, tree: Uri, dir: Uri, stem: String, ext: String, file: File): Uri =
        file.inputStream().use { write(cr, tree, dir, stem, ext, mimeFor(ext), it) }
}
