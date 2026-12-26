package com.xstudio.app.ui.browser

import android.annotation.SuppressLint
import android.graphics.Bitmap
import android.view.HapticFeedbackConstants
import android.webkit.CookieManager
import android.webkit.JavascriptInterface
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.ArrowForward
import androidx.compose.material.icons.filled.AutoFixHigh
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Cookie
import androidx.compose.material.icons.filled.NetworkCheck
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.TouchApp
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import com.xstudio.app.core.CapturedRequest
import com.xstudio.app.core.CookieEntry
import com.xstudio.app.core.PickedElement
import com.xstudio.app.core.XStudioNative
import com.xstudio.app.ui.theme.StudioBlack
import com.xstudio.app.ui.theme.StudioBorder
import com.xstudio.app.ui.theme.StudioCard
import com.xstudio.app.ui.theme.StudioMuted
import com.xstudio.app.ui.theme.StudioSubtext
import com.xstudio.app.ui.theme.StudioSuccess
import com.xstudio.app.ui.theme.StudioSurface
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import java.net.URI
import java.util.UUID

@OptIn(ExperimentalMaterial3Api::class)
@SuppressLint("SetJavaScriptEnabled")
@Composable
fun BrowserScreen(
    currentUrl: String,
    pickerField: String?,
    capturedRequests: List<CapturedRequest>,
    capturedApiCount: Int,
    capturedStreamCount: Int,
    cookiesCount: Int,
    onUrlChange: (String) -> Unit,
    onCapturedRequest: (CapturedRequest) -> Unit,
    onElementPicked: (PickedElement) -> Unit,
    onDomSnapshot: (url: String, html: String) -> Unit,
    onAutoBuild: (url: String, html: String, cookies: List<CookieEntry>, userAgent: String) -> Unit,
    onSyncCookies: (List<CookieEntry>, userAgent: String) -> Unit,
    onImportRequest: (CapturedRequest) -> Unit,
    onClearRequests: () -> Unit,
    onStopPicker: () -> Unit,
    onStartQuickPick: () -> Unit,
) {
    val context = LocalContext.current
    val view = LocalView.current
    var address by remember(currentUrl) { mutableStateOf(currentUrl) }
    var progress by remember { mutableIntStateOf(0) }
    var showNetworkSheet by remember { mutableStateOf(false) }
    var pendingPicked by remember { mutableStateOf<PickedElement?>(null) }

    val webView = remember {
        WebView(context).apply {
            settings.javaScriptEnabled = true
            settings.domStorageEnabled = true
            settings.databaseEnabled = true
            settings.mixedContentMode = WebSettings.MIXED_CONTENT_COMPATIBILITY_MODE
            settings.useWideViewPort = true
            settings.loadWithOverviewMode = true
            settings.userAgentString =
                "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36"

            CookieManager.getInstance().setAcceptCookie(true)
            CookieManager.getInstance().setAcceptThirdPartyCookies(this, true)

            addJavascriptInterface(
                object {
                    @JavascriptInterface
                    fun post(type: String, payloadJson: String) {
                        this@apply.post {
                            runCatching {
                                when (type) {
                                    "pick" -> {
                                        val picked = XStudioNative.json.decodeFromString(
                                            PickedElement.serializer(),
                                            payloadJson,
                                        )
                                        view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                                        pendingPicked = picked
                                    }
                                    "net" -> {
                                        val req = XStudioNative.json.decodeFromString(
                                            CapturedRequest.serializer(),
                                            payloadJson,
                                        )
                                        onCapturedRequest(req)
                                    }
                                    "dom" -> {
                                        val obj = XStudioNative.json.parseToJsonElement(payloadJson).jsonObject
                                        val u = obj["url"]?.jsonPrimitive?.content ?: ""
                                        val h = obj["html"]?.jsonPrimitive?.content ?: ""
                                        onDomSnapshot(u, h)
                                    }
                                    "autobuild" -> {
                                        val obj = XStudioNative.json.parseToJsonElement(payloadJson).jsonObject
                                        val u = obj["url"]?.jsonPrimitive?.content ?: (this@apply.url ?: "")
                                        val h = obj["html"]?.jsonPrimitive?.content ?: ""
                                        val entries = collectCookies(this@apply.url, currentUrl, capturedRequests)
                                        onAutoBuild(u, h, entries, this@apply.settings.userAgentString)
                                    }
                                }
                            }
                        }
                    }
                },
                "XStudioBridge",
            )

            webChromeClient = object : WebChromeClient() {
                override fun onProgressChanged(view: WebView?, newProgress: Int) {
                    progress = newProgress
                }
            }

            webViewClient = object : WebViewClient() {
                override fun onPageStarted(view: WebView?, url: String?, favicon: Bitmap?) {
                    url?.let {
                        address = it
                        onUrlChange(it)
                    }
                    view?.evaluateJavascript(InspectorJs.SCRIPT, null)
                }

                override fun onPageFinished(view: WebView?, url: String?) {
                    view?.evaluateJavascript(InspectorJs.SCRIPT, null)
                    if (!pickerField.isNullOrBlank()) {
                        view?.evaluateJavascript(
                            "window.__xstudioSetPicker && window.__xstudioSetPicker(true, '${pickerField.replace("'", "")}');",
                            null,
                        )
                    }
                }

                override fun shouldInterceptRequest(
                    view: WebView?,
                    request: WebResourceRequest?,
                ): WebResourceResponse? {
                    val reqUrl = request?.url?.toString() ?: return null
                    val low = reqUrl.lowercase()
                    val isMedia = low.contains(".m3u8") || low.contains(".mp4") || low.contains(".mpd") || low.contains(".webm")
                    val isSub = low.contains(".vtt") || low.contains(".srt") || low.contains(".ass")
                    if (isMedia || isSub) {
                        val reqHost = runCatching { URI(reqUrl).host }.getOrNull().orEmpty()
                        val pageHost = runCatching { URI(currentUrl).host }.getOrNull().orEmpty()
                        val reqOrigin = runCatching {
                            val u = URI(reqUrl)
                            "${u.scheme}://${u.host}"
                        }.getOrNull().orEmpty()
                        val captured = CapturedRequest(
                            id = UUID.randomUUID().toString().take(8),
                            method = request.method ?: "GET",
                            url = reqUrl,
                            origin = reqOrigin,
                            isCrossDomain = reqHost.isNotEmpty() && reqHost != pageHost,
                            kind = if (isMedia) "media" else "subtitle",
                            source = "native",
                        )
                        view?.post { onCapturedRequest(captured) }
                    }
                    return null
                }
            }
        }
    }

    LaunchedEffect(currentUrl) {
        if (currentUrl.isNotBlank() && webView.url != currentUrl) {
            webView.loadUrl(normalizeUrl(currentUrl))
        }
    }

    LaunchedEffect(pickerField) {
        val enabled = !pickerField.isNullOrBlank()
        val key = (pickerField ?: "").replace("'", "")
        webView.evaluateJavascript("window.__xstudioSetPicker && window.__xstudioSetPicker($enabled, '$key');", null)
    }

    DisposableEffect(Unit) {
        onDispose {
            // Keep memory lean when leaving composition if needed
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(StudioBlack),
    ) {
        // Address Bar
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(StudioSurface)
                .padding(horizontal = 8.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconButton(onClick = { if (webView.canGoBack()) webView.goBack() }, modifier = Modifier.size(34.dp)) {
                Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back", tint = StudioSubtext, modifier = Modifier.size(18.dp))
            }
            IconButton(onClick = { if (webView.canGoForward()) webView.goForward() }, modifier = Modifier.size(34.dp)) {
                Icon(Icons.AutoMirrored.Filled.ArrowForward, contentDescription = "Forward", tint = StudioSubtext, modifier = Modifier.size(18.dp))
            }
            OutlinedTextField(
                value = address,
                onValueChange = { address = it },
                singleLine = true,
                placeholder = { Text("Paste site URL...", fontSize = 12.sp, color = StudioMuted) },
                textStyle = MaterialTheme.typography.bodySmall.copy(fontFamily = FontFamily.Monospace, color = Color.White),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Go),
                keyboardActions = KeyboardActions(onGo = {
                    val target = normalizeUrl(address)
                    onUrlChange(target)
                    webView.loadUrl(target)
                }),
                colors = OutlinedTextFieldDefaults.colors(
                    focusedContainerColor = StudioBlack,
                    unfocusedContainerColor = StudioBlack,
                    focusedBorderColor = Color.White,
                    unfocusedBorderColor = StudioBorder,
                ),
                modifier = Modifier.weight(1f).height(48.dp),
            )
            IconButton(onClick = { webView.reload() }, modifier = Modifier.size(34.dp)) {
                Icon(Icons.Default.Refresh, contentDescription = "Reload", tint = StudioSubtext, modifier = Modifier.size(18.dp))
            }
        }

        if (progress in 1..99) {
            LinearProgressIndicator(
                progress = { progress / 100f },
                modifier = Modifier.fillMaxWidth().height(2.dp),
                color = Color.White,
                trackColor = StudioBorder,
            )
        }

        // Action Bar
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(StudioSurface)
                .border(width = 0.5.dp, color = StudioBorder)
                .padding(horizontal = 8.dp, vertical = 6.dp),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            OutlinedButton(
                onClick = {
                    val cm = CookieManager.getInstance()
                    cm.flush()
                    val hosts = buildSet {
                        webView.url?.let { add(it) }
                        if (currentUrl.isNotBlank()) add(currentUrl)
                        capturedRequests.filter { it.isCrossDomain && it.origin.isNotBlank() }.take(8).forEach { add(it.origin) }
                    }
                    val entries = mutableListOf<CookieEntry>()
                    for (hostUrl in hosts) {
                        val raw = cm.getCookie(hostUrl).orEmpty()
                        raw.split(";").forEach { pair ->
                            val idx = pair.indexOf('=')
                            if (idx > 0) {
                                entries.add(
                                    CookieEntry(
                                        url = hostUrl,
                                        name = pair.substring(0, idx).trim(),
                                        value = pair.substring(idx + 1).trim(),
                                    ),
                                )
                            }
                        }
                    }
                    onSyncCookies(entries, webView.settings.userAgentString)
                    view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                },
                shape = RoundedCornerShape(8.dp),
                modifier = Modifier.height(34.dp),
                contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 10.dp, vertical = 0.dp),
            ) {
                Icon(Icons.Default.Cookie, contentDescription = null, modifier = Modifier.size(14.dp))
                Spacer(Modifier.width(4.dp))
                Text(if (cookiesCount > 0) "Sync ($cookiesCount)" else "Sync", fontSize = 11.sp)
            }

            OutlinedButton(
                onClick = { webView.evaluateJavascript("window.__xstudioSnapshot && window.__xstudioSnapshot();", null) },
                shape = RoundedCornerShape(8.dp),
                modifier = Modifier.height(34.dp),
                contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 10.dp, vertical = 0.dp),
            ) {
                Icon(Icons.Default.AutoFixHigh, contentDescription = null, modifier = Modifier.size(14.dp))
                Spacer(Modifier.width(4.dp))
                Text("Scan DOM", fontSize = 11.sp)
            }

            if (pickerField != null) {
                Button(
                    onClick = onStopPicker,
                    shape = RoundedCornerShape(8.dp),
                    colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                    modifier = Modifier.height(34.dp),
                    contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 10.dp, vertical = 0.dp),
                ) {
                    Icon(Icons.Default.Close, contentDescription = null, modifier = Modifier.size(14.dp))
                    Spacer(Modifier.width(4.dp))
                    Text("Cancel Pick", fontSize = 11.sp)
                }
            } else {
                OutlinedButton(
                    onClick = onStartQuickPick,
                    shape = RoundedCornerShape(8.dp),
                    modifier = Modifier.height(34.dp),
                    contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 10.dp, vertical = 0.dp),
                ) {
                    Icon(Icons.Default.TouchApp, contentDescription = null, modifier = Modifier.size(14.dp))
                    Spacer(Modifier.width(4.dp))
                    Text("Pick", fontSize = 11.sp)
                }
            }

            Spacer(Modifier.weight(1f))

            OutlinedButton(
                onClick = { showNetworkSheet = true },
                shape = RoundedCornerShape(8.dp),
                modifier = Modifier.height(34.dp),
                contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 10.dp, vertical = 0.dp),
            ) {
                Icon(Icons.Default.NetworkCheck, contentDescription = null, modifier = Modifier.size(14.dp))
                Spacer(Modifier.width(4.dp))
                Text("${capturedRequests.size}", fontSize = 11.sp)
            }
        }

        if (pickerField != null) {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(Color(0xFF1F1F23))
                    .padding(horizontal = 12.dp, vertical = 6.dp),
            ) {
                Text(
                    "Tap any element on the page to pick: $pickerField",
                    color = Color.White,
                    style = MaterialTheme.typography.bodySmall,
                )
            }
        }

        AndroidView(
            factory = { webView },
            modifier = Modifier.weight(1f).fillMaxWidth(),
        )

        // Live Recorder & 1-Tap Auto-Build Strip
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(StudioSurface)
                .border(width = 0.5.dp, color = StudioBorder)
                .padding(horizontal = 10.dp, vertical = 7.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Column(Modifier.weight(1f)) {
                Text(
                    "Auto-Recorder",
                    fontSize = 10.sp,
                    color = StudioMuted,
                    fontWeight = FontWeight.Medium,
                )
                Text(
                    "APIs: $capturedApiCount  ·  Streams: $capturedStreamCount  ·  Cookies: $cookiesCount",
                    fontSize = 11.sp,
                    fontFamily = FontFamily.Monospace,
                    color = if (capturedApiCount > 0 || capturedStreamCount > 0) StudioSuccess else StudioSubtext,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            Button(
                onClick = {
                    view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                    webView.evaluateJavascript("window.__xstudioSnapshot && window.__xstudioSnapshot('autobuild');", null)
                },
                colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                shape = RoundedCornerShape(8.dp),
                contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 14.dp, vertical = 6.dp),
            ) {
                Icon(Icons.Default.AutoFixHigh, contentDescription = null, modifier = Modifier.size(15.dp))
                Spacer(Modifier.width(5.dp))
                Text("Auto-Build", fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
            }
        }
    }

    // Touch Pick Confirmation Sheet
    pendingPicked?.let { picked ->
        ModalBottomSheet(
            onDismissRequest = { pendingPicked = null },
            containerColor = StudioSurface,
        ) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 8.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text("Picked Element", style = MaterialTheme.typography.titleMedium, color = Color.White)
                Surface(
                    color = StudioCard,
                    shape = RoundedCornerShape(10.dp),
                    modifier = Modifier.fillMaxWidth().border(1.dp, StudioBorder, RoundedCornerShape(10.dp)),
                ) {
                    Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        Text("Target: ${picked.targetField}", style = MaterialTheme.typography.labelMedium, color = StudioSubtext)
                        Text(
                            "List Selector: ${picked.listSelector ?: picked.selector} (${picked.matchCount} match${if (picked.matchCount == 1) "" else "es"})",
                            fontFamily = FontFamily.Monospace,
                            fontSize = 11.sp,
                            color = StudioSuccess,
                        )
                        if (picked.sampleText.isNotBlank()) {
                            Text("Sample: ${picked.sampleText}", style = MaterialTheme.typography.bodySmall, color = Color.White, maxLines = 2, overflow = TextOverflow.Ellipsis)
                        }
                    }
                }
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(onClick = { pendingPicked = null }, modifier = Modifier.weight(1f)) {
                        Text("Retry")
                    }
                    Button(
                        onClick = {
                            onElementPicked(picked)
                            pendingPicked = null
                        },
                        colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                        modifier = Modifier.weight(1f),
                    ) {
                        Text("Apply Selector", fontWeight = FontWeight.SemiBold)
                    }
                }
                Spacer(Modifier.height(16.dp))
            }
        }
    }

    // Cross-Domain Network Sniffer Sheet
    if (showNetworkSheet) {
        ModalBottomSheet(
            onDismissRequest = { showNetworkSheet = false },
            containerColor = StudioSurface,
        ) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp),
            ) {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                    Text("Captured Network (${capturedRequests.size})", style = MaterialTheme.typography.titleMedium, color = Color.White)
                    Spacer(Modifier.weight(1f))
                    TextButton(onClick = onClearRequests) { Text("Clear", color = StudioSubtext) }
                }
                Text(
                    "Captures Fetch/XHR APIs plus cross-iframe .m3u8, .mp4, and .vtt streams.",
                    style = MaterialTheme.typography.bodySmall,
                    color = StudioMuted,
                )
                Spacer(Modifier.height(10.dp))
                if (capturedRequests.isEmpty()) {
                    Box(Modifier.fillMaxWidth().padding(vertical = 32.dp), contentAlignment = Alignment.Center) {
                        Text("Browse or play an episode to capture requests.", color = StudioMuted, style = MaterialTheme.typography.bodySmall)
                    }
                } else {
                    LazyColumn(
                        modifier = Modifier.fillMaxWidth().height(340.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        items(capturedRequests, key = { it.id }) { req ->
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .background(StudioCard, RoundedCornerShape(8.dp))
                                    .border(1.dp, StudioBorder, RoundedCornerShape(8.dp))
                                    .padding(10.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Column(Modifier.weight(1f)) {
                                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                                        Text(req.method, fontFamily = FontFamily.Monospace, fontSize = 10.sp, color = Color.White, fontWeight = FontWeight.Bold)
                                        if (req.isCrossDomain) {
                                            Text("External", fontSize = 10.sp, color = StudioSubtext)
                                        }
                                        if (req.kind == "media" || req.kind == "subtitle") {
                                            Text(req.kind.uppercase(), fontSize = 10.sp, color = StudioSuccess, fontWeight = FontWeight.SemiBold)
                                        }
                                        if (req.source == "native") {
                                            Text("iframe", fontSize = 10.sp, color = StudioMuted)
                                        }
                                    }
                                    Text(
                                        req.url,
                                        fontFamily = FontFamily.Monospace,
                                        fontSize = 10.sp,
                                        color = StudioSubtext,
                                        maxLines = 2,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                                Button(
                                    onClick = {
                                        onImportRequest(req)
                                        showNetworkSheet = false
                                    },
                                    colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                                    shape = RoundedCornerShape(6.dp),
                                    contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 10.dp, vertical = 4.dp),
                                ) {
                                    Text("Use", fontSize = 11.sp, fontWeight = FontWeight.SemiBold)
                                }
                            }
                        }
                    }
                }
                Spacer(Modifier.height(20.dp))
            }
        }
    }
}

private fun collectCookies(
    activeUrl: String?,
    fallbackUrl: String,
    capturedRequests: List<CapturedRequest>,
): List<CookieEntry> {
    val cm = CookieManager.getInstance()
    cm.flush()
    val hosts = buildSet {
        activeUrl?.takeIf { it.isNotBlank() }?.let { add(it) }
        if (fallbackUrl.isNotBlank()) add(fallbackUrl)
        capturedRequests.filter { it.isCrossDomain && it.origin.isNotBlank() }.take(8).forEach { add(it.origin) }
    }
    val entries = mutableListOf<CookieEntry>()
    for (hostUrl in hosts) {
        val raw = cm.getCookie(hostUrl).orEmpty()
        raw.split(";").forEach { pair ->
            val idx = pair.indexOf('=')
            if (idx > 0) {
                entries.add(
                    CookieEntry(
                        url = hostUrl,
                        name = pair.substring(0, idx).trim(),
                        value = pair.substring(idx + 1).trim(),
                    ),
                )
            }
        }
    }
    return entries
}

private fun normalizeUrl(raw: String): String {
    val t = raw.trim()
    if (t.isEmpty()) return "https://example.com"
    return if (t.startsWith("http://", true) || t.startsWith("https://", true)) t else "https://$t"
}
