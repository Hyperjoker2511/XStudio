package com.xstudio.app.ui.builds

import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.Logout
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.ContentPaste
import androidx.compose.material.icons.filled.Download
import androidx.compose.material.icons.filled.ErrorOutline
import androidx.compose.material.icons.filled.ExpandLess
import androidx.compose.material.icons.filled.ExpandMore
import androidx.compose.material.icons.filled.Key
import androidx.compose.material.icons.filled.Login
import androidx.compose.material.icons.filled.OpenInBrowser
import androidx.compose.material.icons.filled.Share
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil.compose.AsyncImage
import com.xstudio.app.BuildConfig
import com.xstudio.app.core.BuildRecord
import com.xstudio.app.core.GitHubUser
import com.xstudio.app.core.XStudioNative
import com.xstudio.app.data.LogLine
import com.xstudio.app.ui.theme.StudioBlack
import com.xstudio.app.ui.theme.StudioBorder
import com.xstudio.app.ui.theme.StudioCard
import com.xstudio.app.ui.theme.StudioError
import com.xstudio.app.ui.theme.StudioMuted
import com.xstudio.app.ui.theme.StudioSubtext
import com.xstudio.app.ui.theme.StudioSuccess
import com.xstudio.app.ui.theme.StudioSurface
import com.xstudio.app.ui.theme.StudioWarning
import java.io.File

@Composable
fun BuildsScreen(
    builds: List<BuildRecord>,
    logs: List<LogLine>,
    gitHubUser: GitHubUser?,
    activeRepo: String,
    keystoreReady: Boolean,
    dynamicColor: Boolean,
    savedOauthClientId: String,
    deviceCodePrompt: String?,
    signInError: String?,
    isBusy: Boolean,
    onStartDeviceLogin: (String) -> Unit,
    onSaveOauthClientId: (String) -> Unit,
    onSavePat: (String) -> Unit,
    onSignOut: () -> Unit,
    onAutoSetupRepo: (repoName: String, isPrivate: Boolean) -> Unit,
    onUploadSigningPassword: (String) -> Unit,
    onInstallApk: (File) -> Unit,
    onShareFile: (File, String) -> Unit,
    onToggleDynamicColor: (Boolean) -> Unit,
    onClearLogs: () -> Unit,
) {
    val context = LocalContext.current
    var patInput by remember { mutableStateOf("") }
    var clientIdInput by remember(savedOauthClientId) { mutableStateOf(savedOauthClientId) }
    var repoName by remember { mutableStateOf("xstudio-extensions") }
    var signingPass by remember { mutableStateOf("") }
    var isPrivateRepo by remember { mutableStateOf(true) }
    var showLogs by remember { mutableStateOf(false) }
    var showOauthSetup by remember { mutableStateOf(false) }
    val hasOauthClientId = savedOauthClientId.isNotBlank() || BuildConfig.GITHUB_OAUTH_CLIENT_ID.isNotBlank()

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(StudioBlack)
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text("Builds & GitHub", style = MaterialTheme.typography.titleLarge, color = Color.White)

        if (!XStudioNative.isLoaded) {
            Surface(
                color = Color(0xFF23180A),
                shape = RoundedCornerShape(10.dp),
                modifier = Modifier.fillMaxWidth().border(1.dp, StudioWarning.copy(alpha = 0.4f), RoundedCornerShape(10.dp)),
            ) {
                Text(
                    "Rust core (libxstudio_core.so) is not loaded in this APK build. Install the official arm64-v8a release APK.",
                    fontSize = 11.sp,
                    color = StudioWarning,
                    modifier = Modifier.padding(12.dp),
                )
            }
        }

        // GitHub Account Card
        Surface(
            color = StudioCard,
            shape = RoundedCornerShape(12.dp),
            modifier = Modifier.fillMaxWidth().border(1.dp, StudioBorder, RoundedCornerShape(12.dp)),
        ) {
            Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                if (gitHubUser == null) {
                    Text("Sign in to GitHub", style = MaterialTheme.typography.titleMedium, color = Color.White)
                    Text(
                        "Connect once and XStudio automatically creates your extensions repo, builds signed APKs in the cloud, and downloads them to your phone.",
                        fontSize = 11.sp,
                        color = StudioSubtext,
                        lineHeight = 15.sp,
                    )

                    if (hasOauthClientId) {
                        Button(
                            onClick = { onStartDeviceLogin(clientIdInput) },
                            enabled = !isBusy,
                            colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(8.dp),
                        ) {
                            Icon(Icons.Default.Login, contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(6.dp))
                            Text("Sign in with GitHub", fontWeight = FontWeight.SemiBold)
                        }
                    }

                    deviceCodePrompt?.let { code ->
                        Surface(
                            color = StudioBlack,
                            shape = RoundedCornerShape(8.dp),
                            modifier = Modifier.fillMaxWidth().border(1.dp, StudioSuccess.copy(alpha = 0.5f), RoundedCornerShape(8.dp)),
                        ) {
                            Column(Modifier.padding(12.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                                Text("Code copied! Paste it on GitHub:", fontSize = 11.sp, color = StudioSubtext)
                                Text(code, fontFamily = FontFamily.Monospace, fontSize = 24.sp, fontWeight = FontWeight.Bold, color = Color.White)
                            }
                        }
                    }

                    // 10-Second Pre-Filled Token Flow (No OAuth App Required)
                    Surface(
                        color = StudioBlack,
                        shape = RoundedCornerShape(10.dp),
                        modifier = Modifier.fillMaxWidth().border(1.dp, StudioBorder, RoundedCornerShape(10.dp)),
                    ) {
                        Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text(
                                if (hasOauthClientId) "Or quick connect with a token (10s)" else "Quick Sign-In (10 seconds)",
                                fontSize = 12.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = Color.White,
                            )
                            Text(
                                "1. Tap Open GitHub (permissions pre-checked)\n2. Scroll down and tap Generate token\n3. Copy it, come back, and tap Paste",
                                fontSize = 11.sp,
                                color = StudioSubtext,
                                lineHeight = 16.sp,
                            )
                            OutlinedButton(
                                onClick = {
                                    val url = "https://github.com/settings/tokens/new?description=XStudio+Android&scopes=repo,workflow,read:user"
                                    context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
                                },
                                modifier = Modifier.fillMaxWidth(),
                                shape = RoundedCornerShape(8.dp),
                            ) {
                                Icon(Icons.Default.OpenInBrowser, contentDescription = null, modifier = Modifier.size(16.dp))
                                Spacer(Modifier.width(6.dp))
                                Text("1. Open GitHub (Pre-filled)", fontSize = 12.sp)
                            }

                            OutlinedTextField(
                                value = patInput,
                                onValueChange = { patInput = it },
                                singleLine = true,
                                visualTransformation = PasswordVisualTransformation(),
                                label = { Text("2. Paste GitHub Token", fontSize = 11.sp) },
                                trailingIcon = {
                                    IconButton(
                                        onClick = {
                                            val cm = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                                            val clip = cm.primaryClip?.getItemAt(0)?.text?.toString()?.trim().orEmpty()
                                            if (clip.isNotBlank()) patInput = clip
                                        },
                                    ) {
                                        Icon(Icons.Default.ContentPaste, contentDescription = "Paste", tint = Color.White, modifier = Modifier.size(18.dp))
                                    }
                                },
                                colors = OutlinedTextFieldDefaults.colors(
                                    focusedContainerColor = StudioSurface,
                                    unfocusedContainerColor = StudioSurface,
                                    focusedBorderColor = Color.White,
                                    unfocusedBorderColor = StudioBorder,
                                ),
                                modifier = Modifier.fillMaxWidth(),
                            )

                            Button(
                                onClick = {
                                    if (patInput.isNotBlank()) {
                                        onSavePat(patInput)
                                        patInput = ""
                                    }
                                },
                                enabled = !isBusy && patInput.isNotBlank(),
                                colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                                modifier = Modifier.fillMaxWidth(),
                                shape = RoundedCornerShape(8.dp),
                            ) {
                                if (isBusy) CircularProgressIndicator(Modifier.size(14.dp), strokeWidth = 2.dp, color = StudioBlack)
                                else Icon(Icons.Default.Key, contentDescription = null, modifier = Modifier.size(15.dp))
                                Spacer(Modifier.width(6.dp))
                                Text("3. Connect GitHub", fontWeight = FontWeight.SemiBold)
                            }
                        }
                    }

                    signInError?.let { err ->
                        Surface(
                            color = Color(0xFF231215),
                            shape = RoundedCornerShape(8.dp),
                            modifier = Modifier.fillMaxWidth().border(1.dp, StudioError.copy(alpha = 0.4f), RoundedCornerShape(8.dp)),
                        ) {
                            Text(err, color = Color(0xFFFECDD3), fontSize = 11.sp, lineHeight = 15.sp, modifier = Modifier.padding(10.dp))
                        }
                    }

                    // Optional Device Flow OAuth Client ID
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(8.dp))
                            .clickable { showOauthSetup = !showOauthSetup }
                            .padding(vertical = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text("Optional: Enable Browser OAuth Sign-In", fontSize = 11.sp, color = StudioMuted, modifier = Modifier.weight(1f))
                        Icon(if (showOauthSetup) Icons.Default.ExpandLess else Icons.Default.ExpandMore, contentDescription = null, tint = StudioMuted, modifier = Modifier.size(16.dp))
                    }
                    if (showOauthSetup) {
                        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Text(
                                "Create a free GitHub OAuth App with Device Flow enabled and paste only its public Client ID here (no secret needed).",
                                fontSize = 10.sp,
                                color = StudioSubtext,
                                lineHeight = 14.sp,
                            )
                            TextButton(
                                onClick = {
                                    context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("https://github.com/settings/applications/new")))
                                },
                            ) {
                                Text("Open GitHub OAuth App Settings", fontSize = 11.sp)
                            }
                            OutlinedTextField(
                                value = clientIdInput,
                                onValueChange = { clientIdInput = it },
                                singleLine = true,
                                label = { Text("OAuth App Client ID (Ov23...)", fontSize = 11.sp) },
                                colors = OutlinedTextFieldDefaults.colors(
                                    focusedContainerColor = StudioBlack,
                                    unfocusedContainerColor = StudioBlack,
                                    focusedBorderColor = Color.White,
                                    unfocusedBorderColor = StudioBorder,
                                ),
                                modifier = Modifier.fillMaxWidth(),
                            )
                            OutlinedButton(
                                onClick = { onSaveOauthClientId(clientIdInput) },
                                enabled = clientIdInput.isNotBlank(),
                                shape = RoundedCornerShape(8.dp),
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Text("Save Client ID", fontSize = 11.sp)
                            }
                        }
                    }
                } else {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        AsyncImage(
                            model = gitHubUser.avatarUrl,
                            contentDescription = null,
                            modifier = Modifier.size(36.dp).clip(CircleShape).background(StudioBlack),
                        )
                        Spacer(Modifier.width(10.dp))
                        Column(Modifier.weight(1f)) {
                            Text(gitHubUser.name ?: gitHubUser.login, style = MaterialTheme.typography.titleSmall, color = Color.White)
                            Text("@${gitHubUser.login}", fontSize = 11.sp, color = StudioSubtext, fontFamily = FontFamily.Monospace)
                        }
                        IconButton(onClick = onSignOut) {
                            Icon(Icons.AutoMirrored.Filled.Logout, contentDescription = "Sign out", tint = StudioSubtext)
                        }
                    }

                    if (activeRepo.isBlank()) {
                        OutlinedTextField(
                            value = repoName,
                            onValueChange = { repoName = it },
                            singleLine = true,
                            label = { Text("Extensions Repo Name", fontSize = 11.sp) },
                            colors = OutlinedTextFieldDefaults.colors(
                                focusedContainerColor = StudioBlack,
                                unfocusedContainerColor = StudioBlack,
                                focusedBorderColor = Color.White,
                                unfocusedBorderColor = StudioBorder,
                            ),
                            modifier = Modifier.fillMaxWidth(),
                        )
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                            Text("Private repo (only visible to you)", fontSize = 11.sp, color = StudioSubtext, modifier = Modifier.weight(1f))
                            Switch(checked = isPrivateRepo, onCheckedChange = { isPrivateRepo = it })
                        }
                        Button(
                            onClick = { onAutoSetupRepo(repoName.trim(), isPrivateRepo) },
                            enabled = !isBusy && repoName.isNotBlank(),
                            colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(8.dp),
                        ) {
                            if (isBusy) CircularProgressIndicator(Modifier.size(14.dp), strokeWidth = 2.dp, color = StudioBlack)
                            Text(if (isBusy) " Setting up..." else "1-Tap Setup Repo & Workflow", fontWeight = FontWeight.SemiBold)
                        }
                    } else {
                        Text("Repo: $activeRepo", fontFamily = FontFamily.Monospace, fontSize = 11.sp, color = StudioSuccess)
                        Text(
                            if (keystoreReady) "Signing secrets configured" else "Optional: save persistent signing secret so rebuilds update cleanly",
                            fontSize = 11.sp,
                            color = if (keystoreReady) StudioSubtext else StudioWarning,
                        )
                        if (!keystoreReady) {
                            OutlinedTextField(
                                value = signingPass,
                                onValueChange = { signingPass = it },
                                singleLine = true,
                                visualTransformation = PasswordVisualTransformation(),
                                label = { Text("Keystore / Secret Password", fontSize = 11.sp) },
                                colors = OutlinedTextFieldDefaults.colors(
                                    focusedContainerColor = StudioBlack,
                                    unfocusedContainerColor = StudioBlack,
                                    focusedBorderColor = Color.White,
                                    unfocusedBorderColor = StudioBorder,
                                ),
                                modifier = Modifier.fillMaxWidth(),
                            )
                            OutlinedButton(
                                onClick = {
                                    onUploadSigningPassword(signingPass.trim())
                                    signingPass = ""
                                },
                                enabled = !isBusy && signingPass.trim().length >= 6,
                                shape = RoundedCornerShape(8.dp),
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Text("Upload Encrypted Secret Key", fontSize = 11.sp)
                            }
                        }
                    }
                }
            }
        }

        // Build History
        Text("Recent Builds (${builds.size})", style = MaterialTheme.typography.titleSmall, color = Color.White)
        if (builds.isEmpty()) {
            Surface(
                color = StudioSurface,
                shape = RoundedCornerShape(10.dp),
                modifier = Modifier.fillMaxWidth().border(1.dp, StudioBorder, RoundedCornerShape(10.dp)),
            ) {
                Text("No builds yet. Tap Build & Ship in Step 5.", fontSize = 12.sp, color = StudioMuted, modifier = Modifier.padding(16.dp))
            }
        } else {
            builds.forEach { b ->
                Surface(
                    color = StudioCard,
                    shape = RoundedCornerShape(10.dp),
                    modifier = Modifier.fillMaxWidth().border(1.dp, StudioBorder, RoundedCornerShape(10.dp)),
                ) {
                    Row(Modifier.padding(12.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        Icon(
                            when (b.status) {
                                "success", "local_ready" -> Icons.Default.CheckCircle
                                "failed" -> Icons.Default.ErrorOutline
                                else -> Icons.Default.Download
                            },
                            contentDescription = null,
                            tint = when (b.status) {
                                "success", "local_ready" -> StudioSuccess
                                "failed" -> StudioError
                                else -> StudioWarning
                            },
                            modifier = Modifier.size(18.dp),
                        )
                        Column(Modifier.weight(1f)) {
                            Text(b.siteName, style = MaterialTheme.typography.titleSmall, color = Color.White, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text(b.message.ifBlank { b.status }, fontSize = 11.sp, color = StudioSubtext)
                        }
                        val localFile = b.localPath?.let { File(it) }?.takeIf { it.exists() }
                        if (localFile != null && localFile.name.endsWith(".apk")) {
                            Button(
                                onClick = { onInstallApk(localFile) },
                                colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                                shape = RoundedCornerShape(6.dp),
                                contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 10.dp, vertical = 4.dp),
                            ) {
                                Text("Install", fontSize = 11.sp, fontWeight = FontWeight.SemiBold)
                            }
                        } else if (localFile != null) {
                            IconButton(onClick = { onShareFile(localFile, "application/javascript") }) {
                                Icon(Icons.Default.Share, contentDescription = "Share JS", tint = Color.White, modifier = Modifier.size(18.dp))
                            }
                        } else if (!b.runUrl.isNullOrBlank()) {
                            OutlinedButton(
                                onClick = {
                                    context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(b.runUrl)))
                                },
                                shape = RoundedCornerShape(6.dp),
                                contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 8.dp, vertical = 4.dp),
                            ) {
                                Text("Run", fontSize = 10.sp)
                            }
                        }
                    }
                }
            }
        }

        // Settings
        Surface(
            color = StudioCard,
            shape = RoundedCornerShape(12.dp),
            modifier = Modifier.fillMaxWidth().border(1.dp, StudioBorder, RoundedCornerShape(12.dp)),
        ) {
            Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text("Preferences", style = MaterialTheme.typography.titleSmall, color = Color.White)
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text("Material You Dynamic Color", fontSize = 12.sp, color = Color.White)
                        Text("Off by default to keep crisp monochrome AMOLED theme.", fontSize = 10.sp, color = StudioMuted)
                    }
                    Switch(checked = dynamicColor, onCheckedChange = onToggleDynamicColor)
                }
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(onClick = { showLogs = !showLogs }, modifier = Modifier.weight(1f), shape = RoundedCornerShape(8.dp)) {
                        Text(if (showLogs) "Hide Logs (${logs.size})" else "Show Logs (${logs.size})", fontSize = 11.sp)
                    }
                    if (showLogs && logs.isNotEmpty()) {
                        OutlinedButton(onClick = onClearLogs, shape = RoundedCornerShape(8.dp)) {
                            Text("Clear", fontSize = 11.sp)
                        }
                    }
                }
                if (showLogs) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .background(StudioBlack, RoundedCornerShape(8.dp))
                            .border(1.dp, StudioBorder, RoundedCornerShape(8.dp))
                            .padding(8.dp),
                        verticalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        if (logs.isEmpty()) {
                            Text("No log lines yet.", fontSize = 10.sp, color = StudioMuted, fontFamily = FontFamily.Monospace)
                        } else {
                            logs.take(40).forEach { l ->
                                Text(
                                    "[${l.timestamp}] ${l.tag}: ${l.message}",
                                    fontFamily = FontFamily.Monospace,
                                    fontSize = 10.sp,
                                    color = when (l.level) {
                                        "ERR" -> StudioError
                                        "WARN" -> StudioWarning
                                        else -> StudioSubtext
                                    },
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}
