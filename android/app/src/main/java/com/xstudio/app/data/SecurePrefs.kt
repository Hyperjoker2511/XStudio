package com.xstudio.app.data

import android.content.Context
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import androidx.security.crypto.EncryptedSharedPreferences
import androidx.security.crypto.MasterKey
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map

private val Context.settingsStore by preferencesDataStore(name = "xstudio_settings")

class SecurePrefs(private val context: Context) {
    private val keyDynamicColor = booleanPreferencesKey("dynamic_color")
    private val keyRepoFullName = stringPreferencesKey("github_repo_full_name")
    private val keyRepoBranch = stringPreferencesKey("github_repo_branch")
    private val keyTemplateIndexUrl = stringPreferencesKey("template_index_url")
    private val keyKeystoreReady = booleanPreferencesKey("keystore_ready")
    private val keyOauthClientId = stringPreferencesKey("github_oauth_client_id")

    private val encryptedPrefs by lazy {
        val masterKey = MasterKey.Builder(context)
            .setKeyScheme(MasterKey.KeyScheme.AES256_GCM)
            .build()
        EncryptedSharedPreferences.create(
            context,
            "xstudio_secrets",
            masterKey,
            EncryptedSharedPreferences.PrefKeyEncryptionScheme.AES256_SIV,
            EncryptedSharedPreferences.PrefValueEncryptionScheme.AES256_GCM,
        )
    }

    var githubToken: String?
        get() = runCatching { encryptedPrefs.getString("gh_token", null) }.getOrNull()
        set(value) {
            runCatching {
                encryptedPrefs.edit().apply {
                    if (value.isNullOrBlank()) remove("gh_token") else putString("gh_token", value.trim())
                }.apply()
            }
        }

    var keystorePassword: String?
        get() = runCatching { encryptedPrefs.getString("ks_pass", null) }.getOrNull()
        set(value) {
            runCatching {
                encryptedPrefs.edit().apply {
                    if (value.isNullOrBlank()) remove("ks_pass") else putString("ks_pass", value)
                }.apply()
            }
        }

    val dynamicColor: Flow<Boolean> = context.settingsStore.data.map { it[keyDynamicColor] ?: false }
    val repoFullName: Flow<String> = context.settingsStore.data.map { it[keyRepoFullName] ?: "" }
    val repoBranch: Flow<String> = context.settingsStore.data.map { it[keyRepoBranch] ?: "main" }
    val templateIndexUrl: Flow<String> = context.settingsStore.data.map { it[keyTemplateIndexUrl] ?: "" }
    val keystoreReady: Flow<Boolean> = context.settingsStore.data.map { it[keyKeystoreReady] ?: false }
    val oauthClientId: Flow<String> = context.settingsStore.data.map { it[keyOauthClientId] ?: "" }

    suspend fun setDynamicColor(enabled: Boolean) {
        context.settingsStore.edit { it[keyDynamicColor] = enabled }
    }

    suspend fun setRepo(fullName: String, branch: String = "main") {
        context.settingsStore.edit {
            it[keyRepoFullName] = fullName
            it[keyRepoBranch] = branch
        }
    }

    suspend fun setKeystoreReady(ready: Boolean) {
        context.settingsStore.edit { it[keyKeystoreReady] = ready }
    }

    suspend fun setOauthClientId(clientId: String) {
        context.settingsStore.edit { it[keyOauthClientId] = clientId.trim() }
    }

    suspend fun setTemplateIndexUrl(url: String) {
        context.settingsStore.edit { it[keyTemplateIndexUrl] = url.trim() }
    }

    fun clearGitHubSession() {
        githubToken = null
    }
}
