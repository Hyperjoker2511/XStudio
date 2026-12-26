package com.xstudio.app.ui.sites

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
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
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Book
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.History
import androidx.compose.material.icons.filled.MenuBook
import androidx.compose.material.icons.filled.Movie
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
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
import com.xstudio.app.core.SavedSiteRecord
import com.xstudio.app.ui.theme.StudioBlack
import com.xstudio.app.ui.theme.StudioBorder
import com.xstudio.app.ui.theme.StudioCard
import com.xstudio.app.ui.theme.StudioMuted
import com.xstudio.app.ui.theme.StudioSubtext
import com.xstudio.app.ui.theme.StudioSurface

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SitesScreen(
    sites: List<SavedSiteRecord>,
    activeSiteId: String?,
    onSelectSite: (SavedSiteRecord) -> Unit,
    onCreateSite: (mediaType: String) -> Unit,
    onRollbackSite: (SavedSiteRecord) -> Unit,
    onDeleteSite: (SavedSiteRecord) -> Unit,
) {
    var query by remember { mutableStateOf("") }
    var showNewSheet by remember { mutableStateOf(false) }

    val filtered = remember(sites, query) {
        if (query.isBlank()) sites
        else sites.filter {
            it.name.contains(query, true) || it.baseUrl.contains(query, true) || it.mediaType.contains(query, true)
        }
    }

    Scaffold(
        containerColor = StudioBlack,
        floatingActionButton = {
            FloatingActionButton(
                onClick = { showNewSheet = true },
                containerColor = Color.White,
                contentColor = StudioBlack,
            ) {
                Icon(Icons.Default.Add, contentDescription = "New Site")
            }
        },
    ) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding)
                .padding(horizontal = 16.dp),
        ) {
            Spacer(Modifier.height(14.dp))
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(
                    modifier = Modifier
                        .size(28.dp)
                        .background(Color.Black, RoundedCornerShape(6.dp))
                        .border(1.dp, StudioBorder, RoundedCornerShape(6.dp)),
                    contentAlignment = Alignment.Center,
                ) {
                    Text("X", color = Color.White, fontWeight = FontWeight.Black, fontSize = 15.sp)
                }
                Spacer(Modifier.width(10.dp))
                Text("XStudio", style = MaterialTheme.typography.titleLarge, color = Color.White)
                Spacer(Modifier.weight(1f))
                Text("${sites.size} saved", style = MaterialTheme.typography.bodySmall, color = StudioMuted)
            }

            Spacer(Modifier.height(12.dp))
            OutlinedTextField(
                value = query,
                onValueChange = { query = it },
                placeholder = { Text("Search saved sites...", color = StudioMuted, fontSize = 13.sp) },
                leadingIcon = { Icon(Icons.Default.Search, contentDescription = null, tint = StudioMuted, modifier = Modifier.size(18.dp)) },
                singleLine = true,
                colors = OutlinedTextFieldDefaults.colors(
                    focusedContainerColor = StudioSurface,
                    unfocusedContainerColor = StudioSurface,
                    focusedBorderColor = Color.White,
                    unfocusedBorderColor = StudioBorder,
                ),
                modifier = Modifier.fillMaxWidth(),
            )

            Spacer(Modifier.height(14.dp))
            if (filtered.isEmpty()) {
                Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text("No sites yet", style = MaterialTheme.typography.titleMedium, color = Color.White)
                        Text(
                            "Tap + to create an Anime, Manga, or Novel extension.",
                            style = MaterialTheme.typography.bodySmall,
                            color = StudioMuted,
                        )
                    }
                }
            } else {
                LazyColumn(
                    contentPadding = PaddingValues(bottom = 88.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    items(filtered, key = { it.id }) { site ->
                        val active = site.id == activeSiteId
                        Surface(
                            color = StudioCard,
                            shape = RoundedCornerShape(10.dp),
                            modifier = Modifier
                                .fillMaxWidth()
                                .border(1.dp, if (active) Color.White else StudioBorder, RoundedCornerShape(10.dp))
                                .clickable { onSelectSite(site) },
                        ) {
                            Row(
                                modifier = Modifier.padding(12.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                val icon = when (site.mediaType.lowercase()) {
                                    "manga" -> Icons.Default.MenuBook
                                    "novel" -> Icons.Default.Book
                                    else -> Icons.Default.Movie
                                }
                                Box(
                                    modifier = Modifier
                                        .size(36.dp)
                                        .background(StudioBlack, RoundedCornerShape(8.dp))
                                        .border(1.dp, StudioBorder, RoundedCornerShape(8.dp)),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Icon(icon, contentDescription = null, tint = Color.White, modifier = Modifier.size(18.dp))
                                }
                                Spacer(Modifier.width(12.dp))
                                Column(Modifier.weight(1f)) {
                                    Text(site.name, style = MaterialTheme.typography.titleSmall, color = Color.White, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                    Text(
                                        site.baseUrl.ifBlank { site.id },
                                        fontFamily = FontFamily.Monospace,
                                        fontSize = 11.sp,
                                        color = StudioSubtext,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                    Text(site.mediaType.uppercase(), fontSize = 9.sp, color = StudioMuted)
                                }
                                if (site.hasSnapshot) {
                                    IconButton(onClick = { onRollbackSite(site) }) {
                                        Icon(Icons.Default.History, contentDescription = "Rollback snapshot", tint = StudioSubtext, modifier = Modifier.size(18.dp))
                                    }
                                }
                                IconButton(onClick = { onDeleteSite(site) }) {
                                    Icon(Icons.Default.Delete, contentDescription = "Delete", tint = StudioMuted, modifier = Modifier.size(18.dp))
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if (showNewSheet) {
        ModalBottomSheet(onDismissRequest = { showNewSheet = false }, containerColor = StudioSurface) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 12.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text("New Extension Site", style = MaterialTheme.typography.titleMedium, color = Color.White)
                Text("Choose media type to start with a proven starter template.", style = MaterialTheme.typography.bodySmall, color = StudioMuted)
                listOf(
                    Triple("anime", "Anime", "Aniyomi / Kuukiyomi APK (Episodes + Video + Subs)"),
                    Triple("manga", "Manga / Manhwa", "Mihon / Aniyomi APK (Chapters + Reader Pages)"),
                    Triple("novel", "Light / Web Novel", "LNReader .js Plugin (Instant on-device build)"),
                ).forEach { (type, title, desc) ->
                    Button(
                        onClick = {
                            showNewSheet = false
                            onCreateSite(type)
                        },
                        colors = ButtonDefaults.buttonColors(containerColor = StudioCard, contentColor = Color.White),
                        shape = RoundedCornerShape(10.dp),
                        modifier = Modifier.fillMaxWidth().border(1.dp, StudioBorder, RoundedCornerShape(10.dp)),
                    ) {
                        Column(Modifier.fillMaxWidth().padding(vertical = 4.dp), horizontalAlignment = Alignment.Start) {
                            Text(title, fontWeight = FontWeight.SemiBold, fontSize = 14.sp)
                            Text(desc, color = StudioSubtext, fontSize = 11.sp, fontWeight = FontWeight.Normal)
                        }
                    }
                }
                Spacer(Modifier.height(16.dp))
            }
        }
    }
}
