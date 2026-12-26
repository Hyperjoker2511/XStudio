package com.xstudio.app.data

import android.content.Context
import com.xstudio.app.core.BuildRecord
import com.xstudio.app.core.SavedSiteRecord
import com.xstudio.app.core.XStudioNative
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.builtins.ListSerializer
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import java.io.File

/**
 * Stores blueprints, last-working rollback snapshots, and build history as atomic JSON files
 * (write temp file -> rename) to avoid DataStore bloat and prevent corruption on crashes.
 */
class BlueprintStore(private val context: Context) {
    private val dir = File(context.filesDir, "blueprints").apply { mkdirs() }
    private val snapshotDir = File(context.filesDir, "snapshots").apply { mkdirs() }
    private val buildsFile = File(context.filesDir, "builds.json")

    private fun safeId(raw: String): String =
        raw.replace(Regex("[^a-zA-Z0-9._-]"), "_").ifBlank { "custom" }

    private fun writeAtomic(target: File, content: String) {
        val tmp = File(target.parentFile, "${target.name}.tmp")
        tmp.writeText(content)
        if (!tmp.renameTo(target)) {
            target.writeText(content)
            tmp.delete()
        }
    }

    suspend fun listSites(): List<SavedSiteRecord> = withContext(Dispatchers.IO) {
        dir.listFiles { f -> f.extension == "json" }
            ?.mapNotNull { file ->
                runCatching {
                    val raw = file.readText()
                    val meta = XStudioNative.json.parseToJsonElement(raw).jsonObject["meta"]?.jsonObject
                    val id = meta?.get("id")?.jsonPrimitive?.content ?: file.nameWithoutExtension
                    val name = meta?.get("name")?.jsonPrimitive?.content ?: id
                    val mediaType = meta?.get("mediaType")?.jsonPrimitive?.content ?: "anime"
                    val baseUrl = meta?.get("baseUrl")?.jsonPrimitive?.content ?: ""
                    val hasSnap = File(snapshotDir, "${safeId(id)}.bak.json").exists()
                    SavedSiteRecord(
                        id = id,
                        name = name,
                        mediaType = mediaType,
                        baseUrl = baseUrl,
                        updatedAtMs = file.lastModified(),
                        blueprintJson = raw,
                        hasSnapshot = hasSnap,
                    )
                }.getOrNull()
            }
            ?.sortedByDescending { it.updatedAtMs }
            ?: emptyList()
    }

    suspend fun saveSite(blueprintJson: String, createSnapshot: Boolean = false) =
        withContext(Dispatchers.IO) {
            val meta = XStudioNative.json.parseToJsonElement(blueprintJson).jsonObject["meta"]?.jsonObject
            val id = safeId(meta?.get("id")?.jsonPrimitive?.content ?: "custom")
            val target = File(dir, "$id.json")
            if (createSnapshot && target.exists()) {
                writeAtomic(File(snapshotDir, "$id.bak.json"), target.readText())
            }
            writeAtomic(target, blueprintJson)
        }

    suspend fun rollbackSite(siteId: String): String? = withContext(Dispatchers.IO) {
        val id = safeId(siteId)
        val snap = File(snapshotDir, "$id.bak.json")
        if (!snap.exists()) return@withContext null
        val restored = snap.readText()
        writeAtomic(File(dir, "$id.json"), restored)
        restored
    }

    suspend fun deleteSite(siteId: String) = withContext(Dispatchers.IO) {
        val id = safeId(siteId)
        File(dir, "$id.json").delete()
        File(snapshotDir, "$id.bak.json").delete()
    }

    suspend fun listBuilds(): List<BuildRecord> = withContext(Dispatchers.IO) {
        if (!buildsFile.exists()) return@withContext emptyList()
        runCatching {
            XStudioNative.json.decodeFromString(
                ListSerializer(BuildRecord.serializer()),
                buildsFile.readText(),
            )
        }.getOrDefault(emptyList())
    }

    suspend fun upsertBuild(record: BuildRecord) = withContext(Dispatchers.IO) {
        val current = listBuilds().filterNot { it.id == record.id }
        val updated = (listOf(record) + current).take(60)
        writeAtomic(
            buildsFile,
            XStudioNative.json.encodeToString(ListSerializer(BuildRecord.serializer()), updated),
        )
    }

    suspend fun saveExportedJs(filename: String, content: String): File = withContext(Dispatchers.IO) {
        val outDir = File(context.filesDir, "exports").apply { mkdirs() }
        val out = File(outDir, safeId(filename))
        writeAtomic(out, content)
        out
    }
}
