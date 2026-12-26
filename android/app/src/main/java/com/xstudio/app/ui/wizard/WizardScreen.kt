package com.xstudio.app.ui.wizard

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.ArrowForward
import androidx.compose.material.icons.filled.Api
import androidx.compose.material.icons.filled.AutoFixHigh
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.CloudUpload
import androidx.compose.material.icons.filled.ErrorOutline
import androidx.compose.material.icons.filled.ExpandLess
import androidx.compose.material.icons.filled.ExpandMore
import androidx.compose.material.icons.filled.HealthAndSafety
import androidx.compose.material.icons.filled.OpenInBrowser
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.SwapHoriz
import androidx.compose.material.icons.filled.TouchApp
import androidx.compose.material.icons.filled.WarningAmber
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil.compose.AsyncImage
import com.xstudio.app.core.CapturedRequest
import com.xstudio.app.core.HealthReport
import com.xstudio.app.core.PreviewCard
import com.xstudio.app.core.SiteDetectionReport
import com.xstudio.app.ui.theme.StudioBlack
import com.xstudio.app.ui.theme.StudioBorder
import com.xstudio.app.ui.theme.StudioCard
import com.xstudio.app.ui.theme.StudioError
import com.xstudio.app.ui.theme.StudioMuted
import com.xstudio.app.ui.theme.StudioSubtext
import com.xstudio.app.ui.theme.StudioSuccess
import com.xstudio.app.ui.theme.StudioSurface
import com.xstudio.app.ui.theme.StudioWarning

data class WizardSummary(
    val name: String = "",
    val baseUrl: String = "",
    val lang: String = "en",
    val mediaType: String = "anime",
    val packageId: String = "",
    val popularUrl: String = "",
    val popularItemSel: String = "",
    val popularTitleSel: String = "",
    val popularUrlSel: String = "",
    val popularCoverSel: String = "",
    val searchUrl: String = "",
    val detailsTitleSel: String = "",
    val detailsCoverSel: String = "",
    val detailsSynopsisSel: String = "",
    val detailsGenresSel: String = "",
    val entriesItemSel: String = "",
    val entriesNameSel: String = "",
    val entriesUrlSel: String = "",
    val reverseEntries: Boolean = true,
    val contentSel: String = "",
)

@Composable
fun WizardScreen(
    step: Int,
    summary: WizardSummary,
    sampleUrl: String,
    detectionReport: SiteDetectionReport?,
    healthReport: HealthReport?,
    capturedApis: List<CapturedRequest>,
    stagePreviewTitle: String?,
    stagePreviewBody: String?,
    previewCards: List<PreviewCard>,
    previewEmptyHint: String?,
    stageError: String?,
    isBusy: Boolean,
    cookiesCount: Int,
    onStepChange: (Int) -> Unit,
    onUpdateField: (field: String, value: String) -> Unit,
    onToggleReverse: (Boolean) -> Unit,
    onSampleUrlChange: (String) -> Unit,
    onOpenInBrowser: (String) -> Unit,
    onAutoDetect: () -> Unit,
    onApplyDetection: (SiteDetectionReport) -> Unit,
    onSwitchMirror: (newHost: String) -> Unit,
    onImportApi: (CapturedRequest) -> Unit,
    onResetSearchToGet: () -> Unit,
    onAutoFillStage: (stage: String) -> Unit,
    onStartPick: (fieldKey: String) -> Unit,
    onTestStage: (stage: String, target: String) -> Unit,
    onRunHealthCheck: () -> Unit,
    onBuildAndShip: () -> Unit,
    onExportNovelJs: () -> Unit,
) {
    val stepLabels = listOf("1. Site", "2. List", "3. Info", "4. Ep/Ch", "5. Build")
    var searchQuery by remember { mutableStateOf("one") }
    var advancedMode by remember { mutableStateOf(false) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(StudioBlack),
    ) {
        // Stepper Tabs + Simple / Adv Toggle
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(StudioSurface)
                .border(0.5.dp, StudioBorder)
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 12.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            stepLabels.forEachIndexed { idx, label ->
                val num = idx + 1
                val active = step == num
                Surface(
                    color = if (active) Color.White else StudioCard,
                    shape = RoundedCornerShape(8.dp),
                    modifier = Modifier
                        .border(1.dp, if (active) Color.White else StudioBorder, RoundedCornerShape(8.dp))
                        .clickable { onStepChange(num) },
                ) {
                    Text(
                        label,
                        color = if (active) StudioBlack else StudioSubtext,
                        fontSize = 11.sp,
                        fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium,
                        modifier = Modifier.padding(horizontal = 11.dp, vertical = 6.dp),
                    )
                }
            }
            Spacer(Modifier.width(4.dp))
            Surface(
                color = if (advancedMode) Color(0xFF27272A) else Color.Transparent,
                shape = RoundedCornerShape(8.dp),
                modifier = Modifier
                    .border(1.dp, if (advancedMode) Color.White else StudioBorder, RoundedCornerShape(8.dp))
                    .clickable { advancedMode = !advancedMode },
            ) {
                Text(
                    if (advancedMode) "Adv: ON" else "Simple",
                    color = if (advancedMode) Color.White else StudioMuted,
                    fontSize = 10.sp,
                    fontWeight = FontWeight.Medium,
                    modifier = Modifier.padding(horizontal = 9.dp, vertical = 6.dp),
                )
            }
        }

        // At-a-glance Setup Checklist (Beginners & Advanced Users)
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(StudioBlack)
                .border(0.5.dp, StudioBorder)
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 12.dp, vertical = 6.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            val checks = listOf(
                Triple("Site", summary.baseUrl.isNotBlank() && !summary.baseUrl.contains("example.com"), 1),
                Triple("List", summary.popularUrl.isNotBlank() && !summary.popularUrl.contains("example.com"), 2),
                Triple("Search", summary.searchUrl.isNotBlank(), 2),
                Triple("Info", summary.detailsTitleSel.isNotBlank(), 3),
                Triple(if (summary.mediaType == "anime") "Episodes" else "Chapters", summary.entriesItemSel.isNotBlank(), 4),
            )
            checks.forEach { (label, ok, targetStep) ->
                Row(
                    modifier = Modifier.clickable { onStepChange(targetStep) },
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Icon(
                        if (ok) Icons.Default.CheckCircle else Icons.Default.ErrorOutline,
                        contentDescription = null,
                        tint = if (ok) StudioSuccess else StudioMuted,
                        modifier = Modifier.size(12.dp),
                    )
                    Text(label, fontSize = 10.sp, color = if (ok) Color.White else StudioMuted, fontWeight = if (ok) FontWeight.Medium else FontWeight.Normal)
                }
            }
        }

        Column(
            modifier = Modifier
                .weight(1f)
                .verticalScroll(rememberScrollState())
                .padding(14.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            when (step) {
                1 -> {
                    StudioCard("Target Website") {
                        Text(
                            "Paste any site link and tap Auto-Detect. For JavaScript or Cloudflare sites, tap Open Browser.",
                            fontSize = 11.sp,
                            color = StudioSubtext,
                            lineHeight = 15.sp,
                        )
                        LabeledInput("Website URL", summary.baseUrl, { onUpdateField("meta.baseUrl", it) }, "https://example.com", mono = true)
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            OutlinedButton(
                                onClick = { onOpenInBrowser(summary.baseUrl) },
                                modifier = Modifier.weight(1f),
                                shape = RoundedCornerShape(8.dp),
                            ) {
                                Icon(Icons.Default.OpenInBrowser, contentDescription = null, modifier = Modifier.size(16.dp))
                                Spacer(Modifier.width(6.dp))
                                Text("Open Browser", fontSize = 12.sp)
                            }
                            Button(
                                onClick = onAutoDetect,
                                enabled = !isBusy,
                                colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                                modifier = Modifier.weight(1f),
                                shape = RoundedCornerShape(8.dp),
                            ) {
                                if (isBusy) {
                                    CircularProgressIndicator(modifier = Modifier.size(14.dp), strokeWidth = 2.dp, color = StudioBlack)
                                } else {
                                    Icon(Icons.Default.AutoFixHigh, contentDescription = null, modifier = Modifier.size(16.dp))
                                }
                                Spacer(Modifier.width(6.dp))
                                Text("Auto-Detect", fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                            }
                        }

                        if (cookiesCount > 0) {
                            Text("Synced $cookiesCount session cookie(s) from built-in browser.", fontSize = 11.sp, color = StudioSuccess)
                        }
                    }

                    detectionReport?.let { rep ->
                        DiagnosisCard(
                            report = rep,
                            onApply = { onApplyDetection(rep) },
                            onSwitchMirror = { newHost -> onSwitchMirror(newHost) },
                            onOpenBrowser = { onOpenInBrowser(rep.finalUrl.ifBlank { summary.baseUrl }) },
                        )
                    }

                    StudioCard("Extension Name") {
                        LabeledInput("Name", summary.name, { onUpdateField("meta.name", it) }, "My Site")
                        AdvancedSection("Advanced ID & Language", initiallyExpanded = advancedMode) {
                            LabeledInput("Language", summary.lang, { onUpdateField("meta.lang", it) }, "en", mono = true)
                            LabeledInput("Package ID", summary.packageId, { onUpdateField("meta.id", it) }, "eu.kanade...", mono = true)
                        }
                    }
                }

                2 -> {
                    if (capturedApis.isNotEmpty()) {
                        StudioCard("Captured APIs Found (${capturedApis.size})") {
                            Text(
                                "Your browser detected real JSON API data. Tap Use to auto-map it with one click:",
                                fontSize = 11.sp,
                                color = StudioSubtext,
                                lineHeight = 15.sp,
                            )
                            capturedApis.take(4).forEach { api ->
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .background(StudioBlack, RoundedCornerShape(8.dp))
                                        .border(1.dp, StudioBorder, RoundedCornerShape(8.dp))
                                        .padding(10.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    Icon(Icons.Default.Api, contentDescription = null, tint = StudioSuccess, modifier = Modifier.size(16.dp))
                                    Text(
                                        api.url,
                                        fontFamily = FontFamily.Monospace,
                                        fontSize = 10.sp,
                                        color = Color.White,
                                        maxLines = 2,
                                        overflow = TextOverflow.Ellipsis,
                                        modifier = Modifier.weight(1f),
                                    )
                                    Button(
                                        onClick = { onImportApi(api) },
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

                    StudioCard("Popular & Search") {
                        Text(
                            "Tap Test List to verify cards load. On JavaScript/API sites, open Browser and wait for cards or APIs to appear.",
                            fontSize = 11.sp,
                            color = StudioSubtext,
                            lineHeight = 15.sp,
                        )
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Button(
                                onClick = { onTestStage("popular", "") },
                                enabled = !isBusy,
                                colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                                modifier = Modifier.weight(1f),
                                shape = RoundedCornerShape(8.dp),
                            ) {
                                if (isBusy) CircularProgressIndicator(modifier = Modifier.size(14.dp), strokeWidth = 2.dp, color = StudioBlack)
                                else Icon(Icons.Default.PlayArrow, contentDescription = null, modifier = Modifier.size(16.dp))
                                Spacer(Modifier.width(4.dp))
                                Text("Test List", fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                            }
                            OutlinedButton(
                                onClick = { onOpenInBrowser(summary.baseUrl) },
                                modifier = Modifier.weight(1f),
                                shape = RoundedCornerShape(8.dp),
                            ) {
                                Icon(Icons.Default.OpenInBrowser, contentDescription = null, modifier = Modifier.size(15.dp))
                                Spacer(Modifier.width(4.dp))
                                Text("Browser", fontSize = 12.sp)
                            }
                        }

                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.Bottom) {
                            Box(Modifier.weight(1f)) {
                                LabeledInput("Search Query", searchQuery, { searchQuery = it }, "one")
                            }
                            OutlinedButton(
                                onClick = { onTestStage("search", searchQuery) },
                                enabled = !isBusy,
                                modifier = Modifier.height(50.dp),
                                shape = RoundedCornerShape(8.dp),
                            ) {
                                Text("Test Search", fontSize = 12.sp)
                            }
                        }

                        AdvancedSection("Advanced Selectors & URLs", initiallyExpanded = advancedMode) {
                            LabeledInput("Feed URL", summary.popularUrl, { onUpdateField("feeds.popular.url", it) }, "{{baseUrl}}/popular?page={{page}}", mono = true)
                            PickInput("Card Selector", summary.popularItemSel, { onUpdateField("feeds.popular.card", it) }) { onStartPick("feeds.popular.card") }
                            PickInput("Title Selector", summary.popularTitleSel, { onUpdateField("feeds.popular.title", it) }) { onStartPick("feeds.popular.title") }
                            PickInput("Link Selector", summary.popularUrlSel, { onUpdateField("feeds.popular.urlSel", it) }) { onStartPick("feeds.popular.url") }
                            PickInput("Cover Selector", summary.popularCoverSel, { onUpdateField("feeds.popular.cover", it) }) { onStartPick("feeds.popular.cover") }
                            LabeledInput("Search URL", summary.searchUrl, { onUpdateField("feeds.search.url", it) }, "{{baseUrl}}/search?q={{urlEncodedQuery}}", mono = true)
                        }
                    }
                }

                3 -> {
                    StudioCard("Series Info & Synopsis") {
                        LabeledInput("Sample Series URL", sampleUrl, onSampleUrlChange, "Auto-fills after Test List or browsing", mono = true)
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            OutlinedButton(onClick = { onAutoFillStage("details") }, enabled = !isBusy, modifier = Modifier.weight(1f), shape = RoundedCornerShape(8.dp)) {
                                Icon(Icons.Default.AutoFixHigh, contentDescription = null, modifier = Modifier.size(14.dp))
                                Spacer(Modifier.width(4.dp))
                                Text("Auto-Fill", fontSize = 12.sp)
                            }
                            Button(
                                onClick = { onTestStage("details", sampleUrl) },
                                enabled = !isBusy,
                                colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                                modifier = Modifier.weight(1f),
                                shape = RoundedCornerShape(8.dp),
                            ) {
                                Text("Test Info", fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                            }
                        }
                        AdvancedSection("Advanced Selectors", initiallyExpanded = advancedMode) {
                            PickInput("Title", summary.detailsTitleSel, { onUpdateField("details.title", it) }) { onStartPick("details.title") }
                            PickInput("Cover", summary.detailsCoverSel, { onUpdateField("details.cover", it) }) { onStartPick("details.cover") }
                            PickInput("Synopsis", summary.detailsSynopsisSel, { onUpdateField("details.synopsis", it) }) { onStartPick("details.synopsis") }
                            PickInput("Genres", summary.detailsGenresSel, { onUpdateField("details.genres", it) }) { onStartPick("details.genres") }
                        }
                    }
                }

                4 -> {
                    StudioCard(if (summary.mediaType == "anime") "Episodes" else "Chapters") {
                        LabeledInput("Sample Series URL", sampleUrl, onSampleUrlChange, "Auto-fills after Test List or browsing", mono = true)
                        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                            Text("Reverse order (newest-first sites)", style = MaterialTheme.typography.bodySmall, color = StudioSubtext, modifier = Modifier.weight(1f))
                            Switch(checked = summary.reverseEntries, onCheckedChange = onToggleReverse)
                        }
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            OutlinedButton(onClick = { onAutoFillStage("entries") }, enabled = !isBusy, modifier = Modifier.weight(1f), shape = RoundedCornerShape(8.dp)) {
                                Icon(Icons.Default.AutoFixHigh, contentDescription = null, modifier = Modifier.size(14.dp))
                                Spacer(Modifier.width(4.dp))
                                Text("Auto-Fill", fontSize = 12.sp)
                            }
                            Button(
                                onClick = { onTestStage("entries", sampleUrl) },
                                enabled = !isBusy,
                                colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                                modifier = Modifier.weight(1f),
                                shape = RoundedCornerShape(8.dp),
                            ) {
                                Text("Test List", fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                            }
                        }
                        AdvancedSection("Advanced Selectors", initiallyExpanded = advancedMode) {
                            PickInput("Row Item Selector", summary.entriesItemSel, { onUpdateField("entries.item", it) }) { onStartPick("entries.item") }
                            PickInput("Name Selector", summary.entriesNameSel, { onUpdateField("entries.name", it) }) { onStartPick("entries.name") }
                            PickInput("Link URL Selector", summary.entriesUrlSel, { onUpdateField("entries.url", it) }) { onStartPick("entries.url") }
                        }
                    }
                }

                5 -> {
                    StudioCard(
                        when (summary.mediaType) {
                            "manga" -> "Manga Reader Pages"
                            "novel" -> "Novel Chapter Text"
                            else -> "Video & Servers"
                        },
                    ) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            OutlinedButton(onClick = { onAutoFillStage("content") }, enabled = !isBusy, modifier = Modifier.weight(1f), shape = RoundedCornerShape(8.dp)) {
                                Icon(Icons.Default.AutoFixHigh, contentDescription = null, modifier = Modifier.size(14.dp))
                                Spacer(Modifier.width(4.dp))
                                Text("Auto-Fill", fontSize = 12.sp)
                            }
                            OutlinedButton(onClick = { onTestStage("content", sampleUrl) }, enabled = !isBusy, modifier = Modifier.weight(1f), shape = RoundedCornerShape(8.dp)) {
                                Text("Test Content", fontSize = 12.sp)
                            }
                        }
                        AdvancedSection("Advanced Selector", initiallyExpanded = advancedMode) {
                            PickInput("Content / Server Selector", summary.contentSel, { onUpdateField("content.sel", it) }) {
                                val key = when (summary.mediaType) {
                                    "manga" -> "manga.page"
                                    "novel" -> "novel.content"
                                    else -> "anime.server"
                                }
                                onStartPick(key)
                            }
                        }
                    }

                    StudioCard("Verify & Ship") {
                        OutlinedButton(onClick = onRunHealthCheck, enabled = !isBusy, modifier = Modifier.fillMaxWidth(), shape = RoundedCornerShape(8.dp)) {
                            Icon(Icons.Default.HealthAndSafety, contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(6.dp))
                            Text("Run Full Health Check", fontSize = 12.sp)
                        }

                        healthReport?.let { hr ->
                            Column(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .background(StudioBlack, RoundedCornerShape(8.dp))
                                    .border(1.dp, StudioBorder, RoundedCornerShape(8.dp))
                                    .padding(10.dp),
                                verticalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                hr.steps.forEach { st ->
                                    Row(verticalAlignment = Alignment.Top, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                        Icon(
                                            if (st.ok) Icons.Default.CheckCircle else Icons.Default.ErrorOutline,
                                            contentDescription = null,
                                            tint = if (st.ok) StudioSuccess else StudioError,
                                            modifier = Modifier.size(14.dp).padding(top = 1.dp),
                                        )
                                        Column(Modifier.weight(1f)) {
                                            Text("${st.step} (${st.durationMs}ms)", fontFamily = FontFamily.Monospace, fontSize = 10.sp, color = Color.White, fontWeight = FontWeight.SemiBold)
                                            Text(st.error ?: st.summary, fontSize = 10.sp, color = StudioSubtext)
                                        }
                                    }
                                }
                            }
                        }

                        if (summary.mediaType == "novel") {
                            Button(
                                onClick = onExportNovelJs,
                                enabled = !isBusy,
                                colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                                modifier = Modifier.fillMaxWidth(),
                                shape = RoundedCornerShape(8.dp),
                            ) {
                                Text("Export LNReader .js (Instant)", fontWeight = FontWeight.SemiBold)
                            }
                            OutlinedButton(
                                onClick = onBuildAndShip,
                                enabled = !isBusy,
                                modifier = Modifier.fillMaxWidth(),
                                shape = RoundedCornerShape(8.dp),
                            ) {
                                Icon(Icons.Default.CloudUpload, contentDescription = null, modifier = Modifier.size(16.dp))
                                Spacer(Modifier.width(6.dp))
                                Text("Build Novel APK on GitHub")
                            }
                        } else {
                            Button(
                                onClick = onBuildAndShip,
                                enabled = !isBusy,
                                colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                                modifier = Modifier.fillMaxWidth(),
                                shape = RoundedCornerShape(8.dp),
                            ) {
                                Icon(Icons.Default.CloudUpload, contentDescription = null, modifier = Modifier.size(16.dp))
                                Spacer(Modifier.width(6.dp))
                                Text("Build & Ship APK on GitHub", fontWeight = FontWeight.SemiBold)
                            }
                        }
                    }
                }
            }

            // Stage Error Banner with 1-tap HTTP 405 Fix
            stageError?.let { err ->
                Surface(
                    color = Color(0xFF231215),
                    shape = RoundedCornerShape(10.dp),
                    modifier = Modifier.fillMaxWidth().border(1.dp, StudioError.copy(alpha = 0.4f), RoundedCornerShape(10.dp)),
                ) {
                    Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Icon(Icons.Default.ErrorOutline, contentDescription = null, tint = StudioError, modifier = Modifier.size(16.dp))
                            Text(err, color = Color(0xFFFECDD3), fontSize = 11.sp, lineHeight = 16.sp)
                        }
                        if (err.contains("405")) {
                            Button(
                                onClick = onResetSearchToGet,
                                colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                                shape = RoundedCornerShape(8.dp),
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Text("Fix Search (Switch to GET)", fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                            }
                        }
                    }
                }
            }

            // Visual Preview Cards / Friendly Empty State
            if (!stagePreviewTitle.isNullOrBlank()) {
                StudioCard(stagePreviewTitle) {
                    if (previewEmptyHint != null) {
                        Text(previewEmptyHint, fontSize = 11.sp, color = StudioWarning, lineHeight = 16.sp)
                        OutlinedButton(
                            onClick = { onOpenInBrowser(summary.baseUrl) },
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(8.dp),
                        ) {
                            Icon(Icons.Default.OpenInBrowser, contentDescription = null, modifier = Modifier.size(15.dp))
                            Spacer(Modifier.width(6.dp))
                            Text("Open in Browser & Capture API", fontSize = 12.sp)
                        }
                    }
                    previewCards.forEach { card ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .background(StudioBlack, RoundedCornerShape(8.dp))
                                .border(1.dp, StudioBorder, RoundedCornerShape(8.dp))
                                .padding(8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            if (!card.cover.isNullOrBlank()) {
                                AsyncImage(
                                    model = card.cover,
                                    contentDescription = null,
                                    contentScale = ContentScale.Crop,
                                    modifier = Modifier
                                        .size(width = 40.dp, height = 56.dp)
                                        .clip(RoundedCornerShape(6.dp))
                                        .background(StudioSurface),
                                )
                            }
                            Column(Modifier.weight(1f)) {
                                Text(card.title, color = Color.White, fontSize = 12.sp, fontWeight = FontWeight.Medium, maxLines = 2, overflow = TextOverflow.Ellipsis)
                                if (card.subtitle.isNotBlank()) {
                                    Text(card.subtitle, color = StudioMuted, fontSize = 10.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                }
                            }
                        }
                    }
                    if (!stagePreviewBody.isNullOrBlank()) {
                        Text(
                            stagePreviewBody,
                            fontFamily = if (previewCards.isEmpty()) FontFamily.Monospace else FontFamily.SansSerif,
                            fontSize = 11.sp,
                            lineHeight = 16.sp,
                            color = StudioSubtext,
                            maxLines = 14,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }
        }

        // Sticky Back / Next Footer
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(StudioSurface)
                .border(0.5.dp, StudioBorder)
                .padding(horizontal = 14.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            OutlinedButton(
                onClick = { if (step > 1) onStepChange(step - 1) },
                enabled = step > 1,
                shape = RoundedCornerShape(8.dp),
            ) {
                Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = null, modifier = Modifier.size(15.dp))
                Spacer(Modifier.width(4.dp))
                Text("Back", fontSize = 12.sp)
            }
            Text("Step $step / 5", fontFamily = FontFamily.Monospace, fontSize = 11.sp, color = StudioMuted)
            if (step < 5) {
                Button(
                    onClick = { onStepChange(step + 1) },
                    colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                    shape = RoundedCornerShape(8.dp),
                ) {
                    Text("Next", fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                    Spacer(Modifier.width(4.dp))
                    Icon(Icons.AutoMirrored.Filled.ArrowForward, contentDescription = null, modifier = Modifier.size(15.dp))
                }
            } else {
                Button(
                    onClick = if (summary.mediaType == "novel") onExportNovelJs else onBuildAndShip,
                    enabled = !isBusy,
                    colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                    shape = RoundedCornerShape(8.dp),
                ) {
                    Text(if (summary.mediaType == "novel") "Export JS" else "Ship APK", fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                }
            }
        }
    }
}

@Composable
private fun AdvancedSection(
    title: String,
    initiallyExpanded: Boolean,
    content: @Composable () -> Unit,
) {
    var expanded by remember(initiallyExpanded) { mutableStateOf(initiallyExpanded) }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .clip(RoundedCornerShape(8.dp))
                .background(StudioBlack)
                .border(1.dp, StudioBorder, RoundedCornerShape(8.dp))
                .clickable { expanded = !expanded }
                .padding(horizontal = 10.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(title, fontSize = 11.sp, color = StudioSubtext, fontWeight = FontWeight.Medium, modifier = Modifier.weight(1f))
            Icon(
                if (expanded) Icons.Default.ExpandLess else Icons.Default.ExpandMore,
                contentDescription = null,
                tint = StudioMuted,
                modifier = Modifier.size(16.dp),
            )
        }
        if (expanded) {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                content()
            }
        }
    }
}

@Composable
private fun DiagnosisCard(
    report: SiteDetectionReport,
    onApply: () -> Unit,
    onSwitchMirror: (String) -> Unit,
    onOpenBrowser: () -> Unit,
) {
    val badgeColor = when (report.diagnosis) {
        "site_down" -> StudioError
        "cloudflare_or_guard" -> StudioWarning
        "spa_needs_browser", "mirror_redirect" -> StudioWarning
        "selector_mismatch" -> StudioSubtext
        else -> StudioSuccess
    }
    val badgeLabel = when (report.diagnosis) {
        "site_down" -> "SITE DOWN (${report.httpStatus})"
        "cloudflare_or_guard" -> "GUARD / CF (${report.httpStatus})"
        "spa_needs_browser" -> "SPA — OPEN BROWSER"
        "mirror_redirect" -> "MIRROR REDIRECT"
        "selector_mismatch" -> "NO CARDS MATCHED"
        else -> report.architecture.uppercase()
    }

    StudioCard(report.siteTitle.ifBlank { "Detection Report" }) {
        Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
            Surface(
                color = badgeColor.copy(alpha = 0.14f),
                shape = RoundedCornerShape(4.dp),
                modifier = Modifier.border(0.5.dp, badgeColor.copy(alpha = 0.4f), RoundedCornerShape(4.dp)),
            ) {
                Text(badgeLabel, color = badgeColor, fontSize = 9.sp, fontWeight = FontWeight.Bold, modifier = Modifier.padding(horizontal = 6.dp, vertical = 2.dp))
            }
            Text(report.templateFamily.uppercase(), fontSize = 9.sp, color = StudioMuted, fontFamily = FontFamily.Monospace)
        }

        report.hints.forEach { hint ->
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                if (report.diagnosis == "site_down" || report.diagnosis == "cloudflare_or_guard") {
                    Icon(Icons.Default.WarningAmber, contentDescription = null, tint = badgeColor, modifier = Modifier.size(13.dp).padding(top = 1.dp))
                }
                Text("• $hint", fontSize = 11.sp, color = StudioSubtext, lineHeight = 15.sp)
            }
        }

        report.redirectedHost?.let { host ->
            OutlinedButton(onClick = { onSwitchMirror(host) }, modifier = Modifier.fillMaxWidth(), shape = RoundedCornerShape(8.dp)) {
                Icon(Icons.Default.SwapHoriz, contentDescription = null, modifier = Modifier.size(15.dp))
                Spacer(Modifier.width(6.dp))
                Text("Switch Mirror to $host", fontSize = 11.sp)
            }
        }

        if (report.challengeDetected || report.diagnosis == "spa_needs_browser") {
            OutlinedButton(onClick = onOpenBrowser, modifier = Modifier.fillMaxWidth(), shape = RoundedCornerShape(8.dp)) {
                Icon(Icons.Default.OpenInBrowser, contentDescription = null, modifier = Modifier.size(15.dp))
                Spacer(Modifier.width(6.dp))
                Text("Open in Browser & Capture API", fontSize = 11.sp)
            }
        }

        if (!report.challengeDetected && report.diagnosis != "site_down") {
            Button(
                onClick = onApply,
                colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(8.dp),
            ) {
                Text(
                    if (report.matchedCardsCount > 0) "Apply Layout (${report.matchedCardsCount} cards) & Next"
                    else if (report.scriptItemsPath != null) "Apply Embedded JSON & Next"
                    else "Continue to Step 2",
                    fontSize = 12.sp,
                    fontWeight = FontWeight.SemiBold,
                )
            }
        }
    }
}

@Composable
private fun StudioCard(title: String, content: @Composable () -> Unit) {
    Surface(
        color = StudioCard,
        shape = RoundedCornerShape(12.dp),
        modifier = Modifier.fillMaxWidth().border(1.dp, StudioBorder, RoundedCornerShape(12.dp)),
    ) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(title, style = MaterialTheme.typography.titleSmall, color = Color.White, maxLines = 1, overflow = TextOverflow.Ellipsis)
            content()
        }
    }
}

@Composable
private fun LabeledInput(
    label: String,
    value: String,
    onValueChange: (String) -> Unit,
    placeholder: String = "",
    mono: Boolean = false,
) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(label, fontSize = 11.sp, color = StudioMuted)
        OutlinedTextField(
            value = value,
            onValueChange = onValueChange,
            singleLine = true,
            placeholder = { Text(placeholder, fontSize = 12.sp, color = StudioMuted) },
            textStyle = MaterialTheme.typography.bodySmall.copy(
                fontFamily = if (mono) FontFamily.Monospace else FontFamily.SansSerif,
                color = Color.White,
            ),
            colors = OutlinedTextFieldDefaults.colors(
                focusedContainerColor = StudioBlack,
                unfocusedContainerColor = StudioBlack,
                focusedBorderColor = Color.White,
                unfocusedBorderColor = StudioBorder,
            ),
            modifier = Modifier.fillMaxWidth(),
        )
    }
}

@Composable
private fun PickInput(
    label: String,
    value: String,
    onValueChange: (String) -> Unit,
    onPick: () -> Unit,
) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.Bottom) {
        Box(Modifier.weight(1f)) {
            LabeledInput(label, value, onValueChange, "CSS selector", mono = true)
        }
        OutlinedButton(
            onClick = onPick,
            shape = RoundedCornerShape(8.dp),
            modifier = Modifier.height(50.dp),
            contentPadding = androidx.compose.foundation.layout.PaddingValues(horizontal = 12.dp),
        ) {
            Icon(Icons.Default.TouchApp, contentDescription = "Pick", modifier = Modifier.size(16.dp))
        }
    }
}
