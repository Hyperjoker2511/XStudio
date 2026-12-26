package com.xstudio.app.core

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

object XStudioNative {
    val isLoaded: Boolean = try {
        System.loadLibrary("xstudio_core")
        true
    } catch (_: UnsatisfiedLinkError) {
        false
    }

    val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
        isLenient = true
    }

    @JvmStatic
    private external fun nativeVersion(): String

    @JvmStatic
    private external fun nativeStarterBlueprint(mediaType: String): String

    @JvmStatic
    private external fun nativeValidateBlueprint(blueprintJson: String): String

    @JvmStatic
    private external fun nativeAutoDetectHtml(url: String, html: String, status: Int): String

    @JvmStatic
    private external fun nativeAutoDetectUrl(url: String, userAgent: String, cookiesJson: String): String

    @JvmStatic
    private external fun nativePreviewStage(
        blueprintJson: String,
        stage: String,
        target: String,
        page: Int,
        cookiesJson: String,
    ): String

    @JvmStatic
    private external fun nativeRunHealthCheck(
        blueprintJson: String,
        searchQuery: String,
        cookiesJson: String,
    ): String

    @JvmStatic
    private external fun nativeGenerateLnReaderJs(blueprintJson: String): String

    @JvmStatic
    private external fun nativeGenerateAndroidProject(
        blueprintJson: String,
        target: String,
        compileSdk: Int,
    ): String

    @JvmStatic
    private external fun nativeSealGitHubSecret(publicKeyBase64: String, secretValue: String): String

    private fun ensureLoaded() {
        check(isLoaded) {
            "XStudio Rust core (libxstudio_core.so) is not bundled in this build."
        }
    }

    private fun unwrap(raw: String): JsonElement {
        val obj: JsonObject = json.parseToJsonElement(raw).jsonObject
        val ok = obj["ok"]?.jsonPrimitive?.booleanOrNull == true
        if (!ok) {
            val err = obj["error"]?.jsonPrimitive?.content ?: "Unknown Rust core error"
            throw IllegalStateException(err)
        }
        return obj["data"] ?: throw IllegalStateException("Missing data payload from Rust core")
    }

    suspend fun version(): String = withContext(Dispatchers.IO) {
        ensureLoaded()
        unwrap(nativeVersion()).jsonObject["version"]?.jsonPrimitive?.content ?: "0.1.0"
    }

    suspend fun starterBlueprint(mediaType: String): String = withContext(Dispatchers.IO) {
        ensureLoaded()
        unwrap(nativeStarterBlueprint(mediaType)).toString()
    }

    suspend fun validateBlueprint(blueprintJson: String): JsonObject = withContext(Dispatchers.IO) {
        ensureLoaded()
        unwrap(nativeValidateBlueprint(blueprintJson)).jsonObject
    }

    suspend fun autoDetectHtml(url: String, html: String, status: Int): SiteDetectionReport =
        withContext(Dispatchers.IO) {
            ensureLoaded()
            val data = unwrap(nativeAutoDetectHtml(url, html, status))
            json.decodeFromJsonElement(SiteDetectionReport.serializer(), data)
        }

    suspend fun autoDetectUrl(
        url: String,
        userAgent: String = "",
        cookies: List<CookieEntry> = emptyList(),
    ): SiteDetectionReport = withContext(Dispatchers.IO) {
        ensureLoaded()
        val ck = json.encodeToString(kotlinx.serialization.builtins.ListSerializer(CookieEntry.serializer()), cookies)
        val data = unwrap(nativeAutoDetectUrl(url, userAgent, ck))
        json.decodeFromJsonElement(SiteDetectionReport.serializer(), data)
    }

    suspend fun previewStage(
        blueprintJson: String,
        stage: String,
        target: String = "",
        page: Int = 1,
        cookies: List<CookieEntry> = emptyList(),
    ): JsonElement = withContext(Dispatchers.IO) {
        ensureLoaded()
        val ck = json.encodeToString(kotlinx.serialization.builtins.ListSerializer(CookieEntry.serializer()), cookies)
        unwrap(nativePreviewStage(blueprintJson, stage, target, page, ck))
    }

    suspend fun runHealthCheck(
        blueprintJson: String,
        searchQuery: String = "one",
        cookies: List<CookieEntry> = emptyList(),
    ): HealthReport = withContext(Dispatchers.IO) {
        ensureLoaded()
        val ck = json.encodeToString(kotlinx.serialization.builtins.ListSerializer(CookieEntry.serializer()), cookies)
        val data = unwrap(nativeRunHealthCheck(blueprintJson, searchQuery, ck))
        json.decodeFromJsonElement(HealthReport.serializer(), data)
    }

    suspend fun generateLnReaderJs(blueprintJson: String): GeneratedProject =
        withContext(Dispatchers.IO) {
            ensureLoaded()
            val data = unwrap(nativeGenerateLnReaderJs(blueprintJson))
            json.decodeFromJsonElement(GeneratedProject.serializer(), data)
        }

    suspend fun generateAndroidProject(
        blueprintJson: String,
        target: String,
        compileSdk: Int = 35,
    ): GeneratedProject = withContext(Dispatchers.IO) {
        ensureLoaded()
        val data = unwrap(nativeGenerateAndroidProject(blueprintJson, target, compileSdk))
        json.decodeFromJsonElement(GeneratedProject.serializer(), data)
    }

    suspend fun sealGitHubSecret(publicKeyBase64: String, secretValue: String): String =
        withContext(Dispatchers.IO) {
            ensureLoaded()
            val data = unwrap(nativeSealGitHubSecret(publicKeyBase64, secretValue))
            data.jsonObject["encrypted"]?.jsonPrimitive?.content
                ?: throw IllegalStateException("Missing encrypted secret value")
        }
}
