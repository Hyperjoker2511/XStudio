package com.xstudio.app.github

import com.xstudio.app.core.GitHubRepo
import com.xstudio.app.core.GitHubUser
import com.xstudio.app.core.XStudioNative
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import okhttp3.FormBody
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import java.io.File
import java.util.Base64
import java.util.concurrent.TimeUnit

data class DeviceCodeResponse(
    val deviceCode: String,
    val userCode: String,
    val verificationUri: String,
    val intervalSeconds: Int,
)

class GitHubUnauthorizedException : Exception("GitHub session expired (HTTP 401). Please sign in again.")

class GitHubClient {
    private val client = OkHttpClient.Builder()
        .connectTimeout(20, TimeUnit.SECONDS)
        .readTimeout(45, TimeUnit.SECONDS)
        .build()

    private val jsonMedia = "application/json; charset=utf-8".toMediaType()

    private fun authReq(url: String, token: String): Request.Builder = Request.Builder()
        .url(url)
        .header("Accept", "application/vnd.github+json")
        .header("Authorization", "Bearer $token")
        .header("X-GitHub-Api-Version", "2022-11-28")

    private fun execText(req: Request): String {
        client.newCall(req).execute().use { resp ->
            val body = resp.body?.string().orEmpty()
            if (resp.code == 401) throw GitHubUnauthorizedException()
            if (!resp.isSuccessful) {
                throw IllegalStateException("GitHub API HTTP ${resp.code}: ${body.take(240)}")
            }
            return body
        }
    }

    suspend fun requestDeviceCode(clientId: String): DeviceCodeResponse = withContext(Dispatchers.IO) {
        val form = FormBody.Builder()
            .add("client_id", clientId)
            .add("scope", "repo workflow read:user")
            .build()
        val req = Request.Builder()
            .url("https://github.com/login/device/code")
            .header("Accept", "application/json")
            .post(form)
            .build()
        val obj = XStudioNative.json.parseToJsonElement(execText(req)).jsonObject
        DeviceCodeResponse(
            deviceCode = obj["device_code"]!!.jsonPrimitive.content,
            userCode = obj["user_code"]!!.jsonPrimitive.content,
            verificationUri = obj["verification_uri"]?.jsonPrimitive?.content ?: "https://github.com/login/device",
            intervalSeconds = obj["interval"]?.jsonPrimitive?.content?.toIntOrNull() ?: 5,
        )
    }

    suspend fun pollDeviceToken(clientId: String, deviceCode: String): String? = withContext(Dispatchers.IO) {
        val form = FormBody.Builder()
            .add("client_id", clientId)
            .add("device_code", deviceCode)
            .add("grant_type", "urn:ietf:params:oauth:grant-type:device_code")
            .build()
        val req = Request.Builder()
            .url("https://github.com/login/oauth/access_token")
            .header("Accept", "application/json")
            .post(form)
            .build()
        val obj = XStudioNative.json.parseToJsonElement(execText(req)).jsonObject
        obj["access_token"]?.jsonPrimitive?.content?.takeIf { it.isNotBlank() }
    }

    suspend fun getCurrentUser(token: String): GitHubUser = withContext(Dispatchers.IO) {
        val raw = execText(authReq("https://api.github.com/user", token).get().build())
        XStudioNative.json.decodeFromString(GitHubUser.serializer(), raw)
    }

    suspend fun listRepos(token: String): List<GitHubRepo> = withContext(Dispatchers.IO) {
        val raw = execText(
            authReq("https://api.github.com/user/repos?sort=updated&per_page=50", token).get().build(),
        )
        XStudioNative.json.decodeFromString(
            kotlinx.serialization.builtins.ListSerializer(GitHubRepo.serializer()),
            raw,
        )
    }

    suspend fun createExtensionsRepo(token: String, name: String, isPrivate: Boolean): GitHubRepo =
        withContext(Dispatchers.IO) {
            val payload = buildJsonObject {
                put("name", name)
                put("description", "Extensions built automatically by XStudio Android")
                put("private", isPrivate)
                put("auto_init", true)
            }.toString()
            val raw = execText(
                authReq("https://api.github.com/user/repos", token)
                    .post(payload.toRequestBody(jsonMedia))
                    .build(),
            )
            XStudioNative.json.decodeFromString(GitHubRepo.serializer(), raw)
        }

    suspend fun putFile(
        token: String,
        repoFullName: String,
        path: String,
        content: String,
        message: String,
        branch: String = "main",
    ) = withContext(Dispatchers.IO) {
        val existingSha = runCatching {
            val raw = execText(
                authReq("https://api.github.com/repos/$repoFullName/contents/$path?ref=$branch", token).get().build(),
            )
            XStudioNative.json.parseToJsonElement(raw).jsonObject["sha"]?.jsonPrimitive?.content
        }.getOrNull()

        val encoded = Base64.getEncoder().encodeToString(content.toByteArray(Charsets.UTF_8))
        val payload = buildJsonObject {
            put("message", message)
            put("content", encoded)
            put("branch", branch)
            if (existingSha != null) put("sha", existingSha)
        }.toString()

        execText(
            authReq("https://api.github.com/repos/$repoFullName/contents/$path", token)
                .put(payload.toRequestBody(jsonMedia))
                .build(),
        )
    }

    /** Uploads an encrypted GitHub Actions secret using pure-Rust NaCl sealed-box via XStudioNative. */
    suspend fun putRepoSecret(
        token: String,
        repoFullName: String,
        secretName: String,
        secretValue: String,
    ) = withContext(Dispatchers.IO) {
        val keyRaw = execText(
            authReq("https://api.github.com/repos/$repoFullName/actions/secrets/public-key", token).get().build(),
        )
        val keyObj = XStudioNative.json.parseToJsonElement(keyRaw).jsonObject
        val keyId = keyObj["key_id"]!!.jsonPrimitive.content
        val pubKeyB64 = keyObj["key"]!!.jsonPrimitive.content
        val encrypted = XStudioNative.sealGitHubSecret(pubKeyB64, secretValue)

        val payload = buildJsonObject {
            put("encrypted_value", encrypted)
            put("key_id", keyId)
        }.toString()
        execText(
            authReq("https://api.github.com/repos/$repoFullName/actions/secrets/$secretName", token)
                .put(payload.toRequestBody(jsonMedia))
                .build(),
        )
    }

    /** Atomically commits multiple generated files into a subfolder using the Git Trees API. */
    suspend fun pushProjectAtomic(
        token: String,
        repoFullName: String,
        branch: String,
        folderPrefix: String,
        files: Map<String, String>,
        commitMessage: String,
    ) = withContext(Dispatchers.IO) {
        val refRaw = execText(
            authReq("https://api.github.com/repos/$repoFullName/git/ref/heads/$branch", token).get().build(),
        )
        val headSha = XStudioNative.json.parseToJsonElement(refRaw).jsonObject["object"]!!.jsonObject["sha"]!!.jsonPrimitive.content

        val commitRaw = execText(
            authReq("https://api.github.com/repos/$repoFullName/git/commits/$headSha", token).get().build(),
        )
        val baseTreeSha = XStudioNative.json.parseToJsonElement(commitRaw).jsonObject["tree"]!!.jsonObject["sha"]!!.jsonPrimitive.content

        val treeItems = buildJsonArray {
            for ((rel, content) in files) {
                val blobPayload = buildJsonObject {
                    put("content", content)
                    put("encoding", "utf-8")
                }.toString()
                val blobRaw = execText(
                    authReq("https://api.github.com/repos/$repoFullName/git/blobs", token)
                        .post(blobPayload.toRequestBody(jsonMedia))
                        .build(),
                )
                val blobSha = XStudioNative.json.parseToJsonElement(blobRaw).jsonObject["sha"]!!.jsonPrimitive.content
                add(
                    buildJsonObject {
                        put("path", "${folderPrefix.trim('/')}/$rel")
                        put("mode", "100644")
                        put("type", "blob")
                        put("sha", blobSha)
                    },
                )
            }
        }

        val treePayload = buildJsonObject {
            put("base_tree", baseTreeSha)
            put("tree", treeItems)
        }.toString()
        val treeRaw = execText(
            authReq("https://api.github.com/repos/$repoFullName/git/trees", token)
                .post(treePayload.toRequestBody(jsonMedia))
                .build(),
        )
        val newTreeSha = XStudioNative.json.parseToJsonElement(treeRaw).jsonObject["sha"]!!.jsonPrimitive.content

        val newCommitPayload = buildJsonObject {
            put("message", commitMessage)
            put("tree", newTreeSha)
            put("parents", JsonArray(listOf(JsonPrimitive(headSha))))
        }.toString()
        val newCommitRaw = execText(
            authReq("https://api.github.com/repos/$repoFullName/git/commits", token)
                .post(newCommitPayload.toRequestBody(jsonMedia))
                .build(),
        )
        val newCommitSha = XStudioNative.json.parseToJsonElement(newCommitRaw).jsonObject["sha"]!!.jsonPrimitive.content

        val patchRefPayload = buildJsonObject { put("sha", newCommitSha) }.toString()
        execText(
            authReq("https://api.github.com/repos/$repoFullName/git/refs/heads/$branch", token)
                .patch(patchRefPayload.toRequestBody(jsonMedia))
                .build(),
        )
    }

    suspend fun getLatestWorkflowRun(token: String, repoFullName: String): Triple<Long, String, String>? =
        withContext(Dispatchers.IO) {
            val raw = execText(
                authReq("https://api.github.com/repos/$repoFullName/actions/runs?per_page=1", token).get().build(),
            )
            val runs = XStudioNative.json.parseToJsonElement(raw).jsonObject["workflow_runs"]?.jsonArray
                ?: return@withContext null
            val first = runs.firstOrNull()?.jsonObject ?: return@withContext null
            val id = first["id"]!!.jsonPrimitive.content.toLong()
            val status = first["status"]?.jsonPrimitive?.content ?: "queued"
            val conclusion = first["conclusion"]?.jsonPrimitive?.content.orEmpty()
            Triple(id, status, conclusion)
        }

    suspend fun findLatestReleaseApkUrl(token: String, repoFullName: String, slug: String): String? =
        withContext(Dispatchers.IO) {
            val raw = execText(
                authReq("https://api.github.com/repos/$repoFullName/releases?per_page=5", token).get().build(),
            )
            val releases = XStudioNative.json.parseToJsonElement(raw).jsonArray
            for (rel in releases) {
                val assets = rel.jsonObject["assets"]?.jsonArray ?: continue
                for (asset in assets) {
                    val obj = asset.jsonObject
                    val name = obj["name"]?.jsonPrimitive?.content.orEmpty()
                    if (name.endsWith(".apk") && (slug.isBlank() || name.contains(slug, ignoreCase = true))) {
                        return@withContext obj["url"]?.jsonPrimitive?.content
                    }
                }
            }
            null
        }

    suspend fun downloadFile(token: String, apiAssetUrl: String, destFile: File): File =
        withContext(Dispatchers.IO) {
            val req = Request.Builder()
                .url(apiAssetUrl)
                .header("Authorization", "Bearer $token")
                .header("Accept", "application/octet-stream")
                .build()
            client.newCall(req).execute().use { resp ->
                if (resp.code == 401) throw GitHubUnauthorizedException()
                if (!resp.isSuccessful) throw IllegalStateException("APK download failed: HTTP ${resp.code}")
                destFile.parentFile?.mkdirs()
                resp.body!!.byteStream().use { input ->
                    destFile.outputStream().use { output -> input.copyTo(output) }
                }
            }
            destFile
        }

    suspend fun bootstrapExtensionRepo(token: String, repoFullName: String, branch: String = "main") {
        putFile(
            token = token,
            repoFullName = repoFullName,
            path = ".github/workflows/build-extension.yml",
            content = EXTENSION_WORKFLOW_YAML,
            message = "ci: install XStudio cloud extension builder workflow",
            branch = branch,
        )
    }

    companion object {
        val EXTENSION_WORKFLOW_YAML = """
name: Build XStudio Extension APK
on:
  push:
    paths:
      - 'extensions/**'
  workflow_dispatch:
permissions:
  contents: write
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-java@v4
        with:
          distribution: temurin
          java-version: '17'
      - uses: gradle/actions/setup-gradle@v4
        with:
          gradle-version: '8.8'
      - name: Restore Persistent Signing Keystore
        env:
          KEYSTORE_BASE64: ${'$'}{{ secrets.KEYSTORE_BASE64 }}
        run: |
          if [ -n "${'$'}KEYSTORE_BASE64" ]; then
            echo "${'$'}KEYSTORE_BASE64" | base64 -d > "${'$'}RUNNER_TEMP/release.jks"
          fi
      - name: Build Extension APKs
        env:
          KS_PASS: ${'$'}{{ secrets.KEYSTORE_PASSWORD }}
          KEY_ALIAS: ${'$'}{{ secrets.KEY_ALIAS }}
          KEY_PASS: ${'$'}{{ secrets.KEY_PASSWORD }}
        run: |
          mkdir -p out
          for dir in extensions/*; do
            if [ -f "${'$'}dir/settings.gradle.kts" ]; then
              name=${'$'}(basename "${'$'}dir")
              echo "Building ${'$'}name..."
              (cd "${'$'}dir" && gradle assembleDebug --no-daemon --build-cache)
              cp "${'$'}dir"/app/build/outputs/apk/debug/*.apk "out/${'$'}name.apk" || true
            fi
          done
      - name: Publish Release APKs
        uses: softprops/action-gh-release@v2
        with:
          tag_name: latest-builds
          name: XStudio Latest Extension APKs
          files: out/*.apk
        env:
          GITHUB_TOKEN: ${'$'}{{ secrets.GITHUB_TOKEN }}
""".trimIndent()
    }
}
