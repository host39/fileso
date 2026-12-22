package com.host39.fileso

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.ClipData
import android.content.Intent
import android.net.Uri
import android.os.Environment
import android.os.storage.StorageManager
import android.provider.Settings
import androidx.core.content.FileProvider
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File

@InvokeArg
class FilesArgs {
    lateinit var paths: List<String>
}

/** What only Android can tell or do. `src/device.rs` calls it, the page cannot. */
@TauriPlugin
class DevicePlugin(private val activity: Activity) : Plugin(activity) {
    @Command
    fun volumes(invoke: Invoke) {
        val volumes = JSArray()
        for (volume in activity.getSystemService(StorageManager::class.java).storageVolumes) {
            // Not mounted.
            val directory = volume.directory ?: continue
            volumes.put(
                JSObject()
                    .put("id", volume.uuid)
                    .put("name", volume.getDescription(activity))
                    .put("path", directory.path)
                    .put("primary", volume.isPrimary)
            )
        }
        invoke.resolve(
            JSObject()
                .put("allowed", Environment.isExternalStorageManager())
                .put("volumes", volumes)
        )
    }

    @Command
    fun openAccessSettings(invoke: Invoke) {
        val page = Intent(
            Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION,
            Uri.fromParts("package", activity.packageName, null)
        )
        try {
            activity.startActivity(page)
        } catch (_: ActivityNotFoundException) {
            // Some phones only have the list of all apps.
            activity.startActivity(Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION))
        }
        invoke.resolve()
    }

    @Command
    fun openFile(invoke: Invoke) {
        val uri = invoke.parseArgs(FilesArgs::class.java).paths.map(::uriOf).single()
        start(Intent(Intent.ACTION_VIEW).setDataAndType(uri, typeOf(uri)))
        invoke.resolve()
    }

    @Command
    fun shareFiles(invoke: Invoke) {
        val uris = invoke.parseArgs(FilesArgs::class.java).paths.map(::uriOf)
        val type = uris.map(::typeOf).distinct().singleOrNull() ?: "*/*"
        val intent = Intent(Intent.ACTION_SEND_MULTIPLE)
            .setType(type)
            .putParcelableArrayListExtra(Intent.EXTRA_STREAM, ArrayList(uris))
        // The right to read goes to the files named here.
        intent.clipData = ClipData.newRawUri(null, uris.first()).apply {
            uris.drop(1).forEach { addItem(ClipData.Item(it)) }
        }
        start(intent)
        invoke.resolve()
    }

    private fun uriOf(path: String): Uri =
        FileProvider.getUriForFile(activity, "${activity.packageName}.files", File(path))

    /** Android offers every app for a file of an unknown kind. */
    private fun typeOf(uri: Uri): String =
        activity.contentResolver.getType(uri)?.takeIf { it != "application/octet-stream" } ?: "*/*"

    private fun start(intent: Intent) {
        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        activity.startActivity(Intent.createChooser(intent, null))
    }
}
