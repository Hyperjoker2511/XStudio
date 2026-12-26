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
import androidx.compose.material.icons.filled.AutoFixHigh
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.CloudUpload
import androidx.compose.material.icons.filled.ErrorOutline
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.xstudio.app.core.HealthReport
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
    stagePreviewTitle: String?,
    stagePreviewBody: String?,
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
    onAutoFillStage: (stage: String) -> Unit,
    onStartPick: (fieldKey: String) -> Unit,
    onTestStage: (stage: String, target: String) -> Unit,
    onRunHealthCheck: () -> Unit,
    onBuildAndShip: () -> Unit,
    onExportNovelJs: () -> Unit,
) {
    val stepLabels = listOf("1. Site", "2. List", "3. Info", "4. Ep/Ch", "5. Build")
    var searchQuery by remember { mutableStateOf("one") }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(StudioBlack),
    ) {
        // Stepper Tabs
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(StudioSurface)
                .border(0.5.dp, StudioBorder)
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 12.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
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
                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
                    )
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

                    StudioCard("Extension Info") {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Box(Modifier.weight(1.4f)) {
                                LabeledInput("Name", summary.name, { onUpdateField("meta.name", it) }, "My Site")
                            }
                            Box(Modifier.weight(0.6f)) {
                                LabeledInput("Lang", summary.lang, { onUpdateField("meta.lang", it) }, "en", mono = true)
                            }
                        }
                        LabeledInput("Package ID", summary.packageId, { onUpdateField("meta.id", it) }, "eu.kanade...", mono = true)
                    }
                }

                2 -> {
                    StudioCard("Popular / Latest Feed") {
                        LabeledInput("Feed URL", summary.popularUrl, { onUpdateField("feeds.popular.url", it) }, "{{baseUrl}}/popular?page={{page}}", mono = true)
                        PickInput("Card Selector", summary.popularItemSel, { onUpdateField("feeds.popular.card", it) }) { onStartPick("feeds.popular.card") }
                        PickInput("Title Selector", summary.popularTitleSel, { onUpdateField("feeds.popular.title", it) }) { onStartPick("feeds.popular.title") }
                        PickInput("Link Selector", summary.popularUrlSel, { onUpdateField("feeds.popular.urlSel", it) }) { onStartPick("feeds.popular.url") }
                        PickInput("Cover Selector", summary.popularCoverSel, { onUpdateField("feeds.popular.cover", it) }) { onStartPick("feeds.popular.cover") }
                        Button(
                            onClick = { onTestStage("popular", "") },
                            enabled = !isBusy,
                            colors = ButtonDefaults.buttonColors(containerColor = Color.White, contentColor = StudioBlack),
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(8.dp),
                        ) {
                            Icon(Icons.Default.PlayArrow, contentDescription = null, modifier = Modifier.size(16.dp))
                            Spacer(Modifier.width(4.dp))
                            Text("Test Popular", fontWeight = FontWeight.SemiBold)
                        }
                    }

                    StudioCard("Search") {
                        LabeledInput("Search URL", summary.searchUrl, { onUpdateField("feeds.search.url", it) }, "{{baseUrl}}/search?q={{urlEncodedQuery}}", mono = true)
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                            Box(Modifier.weight(1f)) {
                                LabeledInput("Test Query", searchQuery, { searchQuery = it }, "one")
                            }
                            OutlinedButton(
                                onClick = { onTestStage("search", searchQuery) },
                                enabled = !isBusy,
                                modifier = Modifier.padding(top = 14.dp),
                                shape = RoundedCornerShape(8.dp),
                            ) {
                                Text("Test", fontSize = 12.sp)
                            }
                        }
                    }
                }

                3 -> {
                    StudioCard("Details & Synopsis") {
                        LabeledInput("Sample Series URL", sampleUrl, onSampleUrlChange, "Auto-fills when browsing a title", mono = true)
                        PickInput("Title", summary.detailsTitleSel, { onUpdateField("details.title", it) }) { onStartPick("details.title") }
                        PickInput("Cover", summary.detailsCoverSel, { onUpdateField("details.cover", it) }) { onStartPick("details.cover") }
                        PickInput("Synopsis", summary.detailsSynopsisSel, { onUpdateField("details.synopsis", it) }) { onStartPick("details.synopsis") }
                        PickInput("Genres", summary.detailsGenresSel, { onUpdateField("details.genres", it) }) { onStartPick("details.genres") }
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
                                Text("Test Details", fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
                            }
                        }
                    }
                }

                4 -> {
                    StudioCard(if (summary.mediaType == "anime") "Episodes" else "Chapters") {
                        LabeledInput("Sample Series URL", sampleUrl, onSampleUrlChange, "Auto-fills when browsing a title", mono = true)
                        PickInput("Row Item Selector", summary.entriesItemSel, { onUpdateField("entries.item", it) }) { onStartPick("entries.item") }
                        PickInput("Name Selector", summary.entriesNameSel, { onUpdateField("entries.name", it) }) { onStartPick("entries.name") }
                        PickInput("Link URL Selector", summary.entriesUrlSel, { onUpdateField("entries.url", it) }) { onStartPick("entries.url") }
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
                        PickInput("Content / Server Selector", summary.contentSel, { onUpdateField("content.sel", it) }) {
                            val key = when (summary.mediaType) {
                                "manga" -> "manga.page"
                                "novel" -> "novel.content"
                                else -> "anime.server"
                            }
                            onStartPick(key)
                        }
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

            // Stage Error / Diagnostics Feedback
            stageError?.let { err ->
                Surface(
                    color = Color(0xFF231215),
                    shape = RoundedCornerShape(10.dp),
                    modifier = Modifier.fillMaxWidth().border(1.dp, StudioError.copy(alpha = 0.4f), RoundedCornerShape(10.dp)),
                ) {
                    Row(Modifier.padding(12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Icon(Icons.Default.ErrorOutline, contentDescription = null, tint = StudioError, modifier = Modifier.size(16.dp))
                        Text(err, color = Color(0xFFFECDD3), fontSize = 11.sp, lineHeight = 16.sp)
                    }
                }
            }

            // Stage Live Preview Output
            if (!stagePreviewTitle.isNullOrBlank() && !stagePreviewBody.isNullOrBlank()) {
                StudioCard(stagePreviewTitle) {
                    Text(
                        stagePreviewBody,
                        fontFamily = FontFamily.Monospace,
                        fontSize = 10.sp,
                        lineHeight = 15.sp,
                        color = StudioSubtext,
                        maxLines = 18,
                        overflow = TextOverflow.Ellipsis,
                    )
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
                Text("Open in Browser & Sync", fontSize = 11.sp)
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
