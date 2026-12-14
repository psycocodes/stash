package dev.download.app

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract

/** The user's chosen output folder (a persisted Storage Access Framework tree grant). */
object Store {
    private fun prefs(ctx: Context) = ctx.getSharedPreferences("settings", Context.MODE_PRIVATE)

    fun folder(ctx: Context): Uri? {
        val s = prefs(ctx).getString("tree", null) ?: return null
        val uri = Uri.parse(s)
        val granted = ctx.contentResolver.persistedUriPermissions.any { it.uri == uri && it.isWritePermission }
        return if (granted) uri else null
    }

    fun setFolder(ctx: Context, uri: Uri) {
        val flags = Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
        ctx.contentResolver.takePersistableUriPermission(uri, flags)
        prefs(ctx).edit().putString("tree", uri.toString()).apply()
    }

    fun folderName(ctx: Context): String? {
        val uri = folder(ctx) ?: return null
        val id = DocumentsContract.getTreeDocumentId(uri)
        return id.substringAfterLast(':').ifEmpty { id.substringBefore(':') }.substringAfterLast('/').ifEmpty { "Storage root" }
    }

    fun pickIntent(): Intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).addFlags(
        Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION,
    )
}
