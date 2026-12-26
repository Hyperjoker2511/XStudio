package com.xstudio.app

import android.app.Application
import android.content.Intent
import android.net.Uri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import androidx.work.Data
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.WorkManager
import com.xstudio.app.core.BuildRecord
import com.xstudio.app.core.CapturedRequest
import com.xstudio.app.core.CookieEntry
import com.xstudio.app.core.GitHubUser
import com.xstudio.app.core.HealthReport
import com.xstudio.app.core.PickedElement
import com.xstudio.app.core.PreviewCard
import com.xstudio.app.core.SavedSiteRecord
import com.xstudio.app.core.SiteDetectionReport
import com.xstudio.app.core.XStudioNative
import com.xstudio.app.data.AppLogger
import com.xstudio.app.data.BlueprintStore
import com.xstudio.app.data.SecurePrefs
import com.xstudio.app.github.GitHubClient
import com.xstudio.app.github.GitHubUnauthorizedException
import com.xstudio.app.ui.wizard.WizardSummary
import com.xstudio.app.worker.ApkInstaller
import com.xstudio.app.worker.CloudBuildWorker
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import java.io.File
import java.net.URI
import java.util.UUID

class MainViewModel(app: Application) : AndroidViewModel(app) {
    val store = BlueprintStore(app)
    val prefs = SecurePrefs(app)
    private val gh = GitHubClient()

    private val _sites = MutableStateFlow<List<SavedSiteRecord>>(emptyList())
    val sites: StateFlow<List<SavedSiteRecord>> = _sites.asStateFlow()

    private val _builds = MutableStateFlow<List<BuildRecord>>(emptyList())
    val builds: StateFlow<List<BuildRecord>> = _builds.asStateFlow()

    private val _activeBlueprint = MutableStateFlow<String?>(null)
    val activeBlueprint: StateFlow<String?> = _activeBlueprint.asStateFlow()

    private val _summary = MutableStateFlow(WizardSummary())
    val summary: StateFlow<WizardSummary> = _summary.asStateFlow()

    private val _activeTab = MutableStateFlow(0)
    val activeTab: StateFlow<Int> = _activeTab.asStateFlow()

    private val _wizardStep = MutableStateFlow(1)
    val wizardStep: StateFlow<Int> = _wizardStep.asStateFlow()

    private val _browserUrl = MutableStateFlow("https://example.com")
    val browserUrl: StateFlow<String> = _browserUrl.asStateFlow()

    private val _sampleUrl = MutableStateFlow("")
    val sampleUrl: StateFlow<String> = _sampleUrl.asStateFlow()

    private val _pickerField = MutableStateFlow<String?>(null)
    val pickerField: StateFlow<String?> = _pickerField.asStateFlow()

    private val _cookies = MutableStateFlow<List<CookieEntry>>(emptyList())
    val cookies: StateFlow<List<CookieEntry>> = _cookies.asStateFlow()

    private val _userAgent = MutableStateFlow("")

    private val _capturedRequests = MutableStateFlow<List<CapturedRequest>>(emptyList())
    val capturedRequests: StateFlow<List<CapturedRequest>> = _capturedRequests.asStateFlow()

    private val _capturedApis = MutableStateFlow<List<CapturedRequest>>(emptyList())
    val capturedApis: StateFlow<List<CapturedRequest>> = _capturedApis.asStateFlow()

    private val _detectionReport = MutableStateFlow<SiteDetectionReport?>(null)
    val detectionReport: StateFlow<SiteDetectionReport?> = _detectionReport.asStateFlow()

    private val _healthReport = MutableStateFlow<HealthReport?>(null)
    val healthReport: StateFlow<HealthReport?> = _healthReport.asStateFlow()

    private val _stagePreviewTitle = MutableStateFlow<String?>(null)
    val stagePreviewTitle: StateFlow<String?> = _stagePreviewTitle.asStateFlow()

    private val _stagePreviewBody = MutableStateFlow<String?>(null)
    val stagePreviewBody: StateFlow<String?> = _stagePreviewBody.asStateFlow()

    private val _previewCards = MutableStateFlow<List<PreviewCard>>(emptyList())
    val previewCards: StateFlow<List<PreviewCard>> = _previewCards.asStateFlow()

    private val _previewEmptyHint = MutableStateFlow<String?>(null)
    val previewEmptyHint: StateFlow<String?> = _previewEmptyHint.asStateFlow()

    private val _stageError = MutableStateFlow<String?>(null)
    val stageError: StateFlow<String?> = _stageError.asStateFlow()

    private val _isBusy = MutableStateFlow(false)
    val isBusy: StateFlow<Boolean> = _isBusy.asStateFlow()

    private val _gitHubUser = MutableStateFlow<GitHubUser?>(null)
    val gitHubUser: StateFlow<GitHubUser?> = _gitHubUser.asStateFlow()

    private val _deviceCodePrompt = MutableStateFlow<String?>(null)
    val deviceCodePrompt: StateFlow<String?> = _deviceCodePrompt.asStateFlow()

    private val _signInError = MutableStateFlow<String?>(null)
    val signInError: StateFlow<String?> = _signInError.asStateFlow()

    private val _capturedStreamCount = MutableStateFlow(0)
    val capturedStreamCount: StateFlow<Int> = _capturedStreamCount.asStateFlow()

    init {
        viewModelScope.launch {
            refreshSites()
            refreshBuilds()
            val savedToken = prefs.githubToken
            if (!savedToken.isNullOrBlank()) {
                runCatching { gh.getCurrentUser(savedToken) }
                    .onSuccess { _gitHubUser.value = it }
                    .onFailure {
                        if (it is GitHubUnauthorizedException) {
                            prefs.clearGitHubSession()
                            AppLogger.warn("GitHub", "Saved token expired; please sign in again.")
                        }
                    }
            }
            if (_sites.value.isNotEmpty()) {
                selectSite(_sites.value.first(), switchTab = false)
            }
        }
    }

    fun setTab(index: Int) { _activeTab.value = index }
    fun setWizardStep(step: Int) {
        _wizardStep.value = step
        _stageError.value = null
    }
    fun setSampleUrl(url: String) { _sampleUrl.value = url }
    fun setBrowserUrl(url: String) {
        _browserUrl.value = url
        runCatching {
            val u = URI(url)
            if (!u.path.isNullOrBlank() && u.path != "/") {
                _sampleUrl.value = url
            }
        }
    }

    fun refreshSites() = viewModelScope.launch {
        _sites.value = store.listSites()
    }

    fun refreshBuilds() = viewModelScope.launch {
        _builds.value = store.listBuilds()
    }

    fun selectSite(record: SavedSiteRecord, switchTab: Boolean = true) {
        _activeBlueprint.value = record.blueprintJson
        _summary.value = parseSummary(record.blueprintJson)
        _browserUrl.value = record.baseUrl.ifBlank { "https://example.com" }
        _detectionReport.value = null
        _healthReport.value = null
        _stageError.value = null
        _stagePreviewTitle.value = null
        _stagePreviewBody.value = null
        _previewCards.value = emptyList()
        _previewEmptyHint.value = null
        if (switchTab) _activeTab.value = 1
    }

    fun createNewSite(mediaType: String) = viewModelScope.launch {
        val raw = runCatching { XStudioNative.starterBlueprint(mediaType) }
            .getOrElse {
                AppLogger.error("Core", it.message ?: "Failed to create starter blueprint")
                fallbackStarterJson(mediaType)
            }
        _activeBlueprint.value = raw
        _summary.value = parseSummary(raw)
        store.saveSite(raw)
        refreshSites()
        _wizardStep.value = 1
        _activeTab.value = 1
    }

    fun rollbackSite(record: SavedSiteRecord) = viewModelScope.launch {
        val restored = store.rollbackSite(record.id)
        if (restored != null) {
            _activeBlueprint.value = restored
            _summary.value = parseSummary(restored)
            AppLogger.info("Sites", "Rolled back ${record.name} to last-working snapshot")
            refreshSites()
        }
    }

    fun deleteSite(record: SavedSiteRecord) = viewModelScope.launch {
        store.deleteSite(record.id)
        refreshSites()
    }

    fun openInBrowser(url: String) {
        val normalized = normalizeUrl(url.ifBlank { _summary.value.baseUrl })
        _browserUrl.value = normalized
        _activeTab.value = 2
    }

    fun startPick(fieldKey: String) {
        _pickerField.value = fieldKey
        _activeTab.value = 2
    }

    fun stopPick() {
        _pickerField.value = null
    }

    fun onCapturedRequest(req: CapturedRequest) {
        val cur = _capturedRequests.value
        if (cur.any { it.url == req.url && it.method == req.method }) return
        val next = (listOf(req) + cur).take(120)
        _capturedRequests.value = next
        _capturedApis.value = next.filter { looksLikeCatalogJsonApi(it) }.take(8)
        _capturedStreamCount.value = next.count { it.kind == "media" || it.kind == "subtitle" }
    }

    fun clearRequests() {
        _capturedRequests.value = emptyList()
        _capturedApis.value = emptyList()
        _capturedStreamCount.value = 0
    }

    fun syncCookies(list: List<CookieEntry>, ua: String) {
        _cookies.value = list
        _userAgent.value = ua
        AppLogger.info("WebView", "Synced ${list.size} cookie(s) & User-Agent")
        val bp = _activeBlueprint.value ?: return
        val updated = mutateJson(bp) { root ->
            val http = root["http"]?.jsonObject?.toMutableMap() ?: mutableMapOf()
            http["userAgent"] = JsonPrimitive(ua)
            root["http"] = JsonObject(http)
        }
        saveBlueprint(updated)
    }

    fun autoDetectCurrentUrl() = viewModelScope.launch {
        val target = normalizeUrl(_summary.value.baseUrl.ifBlank { _browserUrl.value })
        _isBusy.value = true
        _stageError.value = null
        try {
            val rep = XStudioNative.autoDetectUrl(target, _userAgent.value, _cookies.value)
            _detectionReport.value = rep
            AppLogger.info("Detect", "${rep.diagnosis} (${rep.httpStatus}) — ${rep.architecture}")
        } catch (e: Exception) {
            _stageError.value = e.message
            AppLogger.error("Detect", e.message ?: "Auto-detect failed")
        } finally {
            _isBusy.value = false
        }
    }

    fun onDomSnapshot(url: String, html: String) = viewModelScope.launch {
        if (html.isBlank()) return@launch
        _isBusy.value = true
        _stageError.value = null
        try {
            _browserUrl.value = url
            if (isEpisodeOrChapterUrl(url)) {
                _sampleUrl.value = url
                _activeTab.value = 1
                _wizardStep.value = 5
                _stageError.value = "You scanned a watch/chapter page — saved it as your Sample URL for Step 5. To scan the catalog list, open the site's home/listing page and tap Scan DOM."
                AppLogger.info("DOM", "Saved episode/chapter sample URL: $url")
                return@launch
            }
            val rep = XStudioNative.autoDetectHtml(url, html, 200)
            _detectionReport.value = rep
            _activeTab.value = 1
            AppLogger.info("DOM", "Scanned ${html.length} chars — ${rep.matchedCardsCount} card(s)")
        } catch (e: Exception) {
            _stageError.value = e.message
            AppLogger.error("DOM", e.message ?: "DOM scan failed")
        } finally {
            _isBusy.value = false
        }
    }

    fun switchMirror(newHost: String) {
        val bp = _activeBlueprint.value ?: return
        val newBase = "https://${newHost.trim().removePrefix("https://").removePrefix("http://").trimEnd('/')}"
        val updated = mutateJson(bp) { root ->
            val meta = root["meta"]?.jsonObject?.toMutableMap() ?: mutableMapOf()
            meta["baseUrl"] = JsonPrimitive(newBase)
            root["meta"] = JsonObject(meta)
        }
        saveBlueprint(updated, createSnapshot = true)
        _browserUrl.value = newBase
        AppLogger.info("Mirror", "Switched Base URL to $newBase")
    }

    fun applyDetection(rep: SiteDetectionReport) {
        val bp = _activeBlueprint.value ?: return
        val coverAttrs = "data-src|data-lazy-src|data-original|data-cfsrc|data-echo|src|srcset"
        val updated = mutateJson(bp) { root ->
            val meta = root["meta"]?.jsonObject?.toMutableMap() ?: mutableMapOf()
            val scanned = rep.finalUrl.ifBlank { _summary.value.baseUrl }
            val origin = runCatching {
                val u = URI(scanned)
                "${u.scheme}://${u.host}"
            }.getOrDefault(scanned)
            if (origin.isNotBlank()) meta["baseUrl"] = JsonPrimitive(origin)
            if (rep.siteTitle.isNotBlank()) {
                meta["name"] = JsonPrimitive(rep.siteTitle.substringBefore("|").substringBefore("-").trim().take(32))
            }
            if (rep.lang.isNotBlank()) meta["lang"] = JsonPrimitive(rep.lang)
            root["meta"] = JsonObject(meta)

            val feedUrlCandidate = rep.nextPageUrlTemplate
                ?.takeUnless { isEpisodeOrChapterUrl(it) }
                ?: if (isEpisodeOrChapterUrl(scanned)) origin else scanned

            val feeds = root["feeds"]?.jsonObject?.toMutableMap() ?: mutableMapOf()
            val pop = feeds["popular"]?.jsonObject?.toMutableMap() ?: mutableMapOf()
            if (rep.popularSelector != null) {
                pop["pipeline"] = buildJsonArray {
                    add(
                        buildJsonObject {
                            put("type", "http_request")
                            put("method", "GET")
                            put("url", feedUrlCandidate)
                            put("saveAs", "html")
                        },
                    )
                    add(
                        buildJsonObject {
                            put("type", "extract_html")
                            put("sourceVar", "html")
                            put("itemSelector", rep.popularSelector)
                            put("saveAs", "items")
                        },
                    )
                }
                pop["itemsVar"] = JsonPrimitive("items")
                pop["fields"] = buildJsonObject {
                    put("title", buildJsonObject { put("selector", rep.titleSelector ?: "a"); put("transforms", trimTransform()) })
                    put("url", buildJsonObject { put("selector", rep.urlSelector ?: "a"); put("attr", "href"); put("transforms", prependBaseTransform()) })
                    rep.coverSelector?.let {
                        put("cover", buildJsonObject { put("selector", it); put("attr", coverAttrs); put("transforms", prependBaseTransform()) })
                    }
                }
                rep.nextPageSelector?.let { pop["hasNextSelector"] = JsonPrimitive(it) }
                feeds["popular"] = JsonObject(pop)
                feeds["latest"] = JsonObject(pop)
            } else if (rep.scriptSelector != null && rep.scriptItemsPath != null) {
                pop["pipeline"] = buildJsonArray {
                    add(buildJsonObject { put("type", "http_request"); put("method", "GET"); put("url", feedUrlCandidate); put("saveAs", "page") })
                    add(buildJsonObject { put("type", "extract_script_json"); put("sourceVar", "page"); put("scriptSelector", rep.scriptSelector); put("captureGroup", 1); put("saveAs", "ssr_json") })
                    add(buildJsonObject { put("type", "extract_json"); put("sourceVar", "ssr_json"); put("itemsPath", rep.scriptItemsPath); put("saveAs", "items") })
                }
                pop["itemsVar"] = JsonPrimitive("items")
                pop["fields"] = buildJsonObject {
                    put("title", buildJsonObject { put("jsonPath", rep.scriptTitlePath ?: "$.title"); put("transforms", trimTransform()) })
                    put("url", buildJsonObject { put("jsonPath", rep.scriptUrlPath ?: "$.url"); put("transforms", prependBaseTransform()) })
                    rep.scriptCoverPath?.let {
                        put("cover", buildJsonObject { put("jsonPath", it); put("transforms", prependBaseTransform()) })
                    }
                }
                feeds["popular"] = JsonObject(pop)
                feeds["latest"] = JsonObject(pop)
            }

            // Always reset search to GET + HTML extraction when HTML selectors are detected (avoids HTTP 405 from starter POST)
            val safeSearchUrl = (rep.searchUrlTemplate ?: "$origin/search?q={{urlEncodedQuery}}&page={{page}}")
                .replace("{{query}}", "{{urlEncodedQuery}}")
            val search = feeds["search"]?.jsonObject?.toMutableMap() ?: mutableMapOf()
            search["pipeline"] = buildJsonArray {
                add(
                    buildJsonObject {
                        put("type", "http_request")
                        put("method", "GET")
                        put("url", safeSearchUrl)
                        put("saveAs", "html")
                    },
                )
                add(
                    buildJsonObject {
                        put("type", "extract_html")
                        put("sourceVar", "html")
                        put("itemSelector", rep.popularSelector ?: "div.item")
                        put("saveAs", "items")
                    },
                )
            }
            search["itemsVar"] = JsonPrimitive("items")
            search.remove("hasNextJsonPath")
            pop["fields"]?.let { search["fields"] = it }
            feeds["search"] = JsonObject(search)

            root["feeds"] = JsonObject(feeds)
            rep.sampleItemUrl?.let { _sampleUrl.value = it }
        }
        saveBlueprint(updated, createSnapshot = true)
        _previewCards.value = emptyList()
        _previewEmptyHint.value = null
        _wizardStep.value = 2
    }

    fun autoFillStage(stage: String) = viewModelScope.launch {
        val target = normalizeUrl(_sampleUrl.value.ifBlank { _browserUrl.value.ifBlank { _summary.value.baseUrl } })
        _isBusy.value = true
        _stageError.value = null
        try {
            val rep = XStudioNative.autoDetectUrl(target, _userAgent.value, _cookies.value)
            val bp = _activeBlueprint.value ?: return@launch
            val coverAttrs = "data-src|data-lazy-src|data-original|data-cfsrc|data-echo|src|srcset"
            val updated = mutateJson(bp) { root ->
                when (stage) {
                    "details" -> {
                        val det = root["details"]?.jsonObject?.toMutableMap() ?: return@mutateJson
                        val f = det["fields"]?.jsonObject?.toMutableMap() ?: mutableMapOf()
                        rep.detailsTitleSelector?.let { f["title"] = buildJsonObject { put("selector", it); put("transforms", trimTransform()) } }
                        rep.detailsCoverSelector?.let { f["cover"] = buildJsonObject { put("selector", it); put("attr", coverAttrs); put("transforms", prependBaseTransform()) } }
                        rep.detailsSynopsisSelector?.let { f["synopsis"] = buildJsonObject { put("selector", it); put("all", true); put("joinWith", "\n\n"); put("transforms", trimTransform()) } }
                        rep.detailsGenresSelector?.let { f["genres"] = buildJsonObject { put("selector", it); put("all", true); put("transforms", trimTransform()) } }
                        det["fields"] = JsonObject(f)
                        root["details"] = JsonObject(det)
                    }
                    "entries" -> {
                        val ent = root["entries"]?.jsonObject?.toMutableMap() ?: return@mutateJson
                        rep.entriesItemSelector?.let { sel ->
                            val pipe = ent["pipeline"]?.jsonArray?.toMutableList() ?: mutableListOf()
                            for (i in pipe.indices) {
                                val s = pipe[i].jsonObject.toMutableMap()
                                if (s["type"]?.jsonPrimitive?.content == "extract_html") {
                                    s["itemSelector"] = JsonPrimitive(sel)
                                    pipe[i] = JsonObject(s)
                                }
                            }
                            ent["pipeline"] = JsonArray(pipe)
                        }
                        val f = ent["fields"]?.jsonObject?.toMutableMap() ?: mutableMapOf()
                        rep.entriesNameSelector?.let { f["name"] = buildJsonObject { put("selector", it); put("transforms", trimTransform()) } }
                        rep.entriesUrlSelector?.let { f["url"] = buildJsonObject { put("selector", it); put("attr", "href"); put("transforms", prependBaseTransform()) } }
                        ent["fields"] = JsonObject(f)
                        root["entries"] = JsonObject(ent)
                    }
                    "content" -> {
                        val content = root["content"]?.jsonObject?.toMutableMap() ?: return@mutateJson
                        when (_summary.value.mediaType) {
                            "manga" -> rep.mangaPageSelector?.let { sel ->
                                val m = content["manga"]?.jsonObject?.toMutableMap() ?: return@let
                                m["imageUrl"] = buildJsonObject { put("selector", sel); put("attr", coverAttrs); put("transforms", prependBaseTransform()) }
                                content["manga"] = JsonObject(m)
                            }
                            "novel" -> rep.novelContentSelector?.let { sel ->
                                val n = content["novel"]?.jsonObject?.toMutableMap() ?: return@let
                                n["contentSelector"] = JsonPrimitive(sel)
                                content["novel"] = JsonObject(n)
                            }
                            else -> rep.animeServerSelector?.let { sel ->
                                val a = content["anime"]?.jsonObject?.toMutableMap() ?: return@let
                                val sp = a["serverPipeline"]?.jsonArray?.toMutableList() ?: mutableListOf()
                                for (i in sp.indices) {
                                    val s = sp[i].jsonObject.toMutableMap()
                                    if (s["type"]?.jsonPrimitive?.content == "extract_html") {
                                        s["itemSelector"] = JsonPrimitive(sel)
                                        sp[i] = JsonObject(s)
                                    }
                                }
                                a["serverPipeline"] = JsonArray(sp)
                                content["anime"] = JsonObject(a)
                            }
                        }
                        root["content"] = JsonObject(content)
                    }
                }
            }
            saveBlueprint(updated)
            AppLogger.info("AutoFill", "Updated $stage selectors from $target")
        } catch (e: Exception) {
            _stageError.value = e.message
        } finally {
            _isBusy.value = false
        }
    }

    fun applyPickedElement(picked: PickedElement) {
        _pickerField.value = null
        val field = picked.targetField
        val sel = if (field.endsWith(".card") || field.endsWith(".item") || field.endsWith(".server")) {
            picked.listSelector ?: picked.selector
        } else {
            picked.selector
        }
        updateField(field, sel)
        _activeTab.value = 1
        AppLogger.info("Pick", "$field -> $sel (${picked.matchCount} match)")
    }

    fun importCapturedRequest(req: CapturedRequest) {
        val bp = _activeBlueprint.value ?: return
        val updated = mutateJson(bp) { root ->
            if (req.kind == "media" && _summary.value.mediaType == "anime") {
                val content = root["content"]?.jsonObject?.toMutableMap() ?: return@mutateJson
                val anime = content["anime"]?.jsonObject?.toMutableMap() ?: return@mutateJson
                anime["videoPipeline"] = buildJsonArray {
                    add(buildJsonObject { put("type", "http_request"); put("method", "GET"); put("url", req.url); put("saveAs", "stream_url") })
                    add(buildJsonObject { put("type", "host_resolve"); put("urlVar", "stream_url"); put("saveAs", "videos") })
                }
                content["anime"] = JsonObject(anime)
                root["content"] = JsonObject(content)
            } else {
                val mapped = inferJsonCatalogMapping(req.responsePreview)
                val feeds = root["feeds"]?.jsonObject?.toMutableMap() ?: return@mutateJson
                val pop = feeds["popular"]?.jsonObject?.toMutableMap() ?: mutableMapOf()
                pop["pipeline"] = buildJsonArray {
                    add(
                        buildJsonObject {
                            put("type", "http_request")
                            put("method", req.method.ifBlank { "GET" })
                            put("url", req.url)
                            put("saveAs", "api_resp")
                        },
                    )
                    if (mapped != null) {
                        add(
                            buildJsonObject {
                                put("type", "extract_json")
                                put("sourceVar", "api_resp")
                                put("itemsPath", mapped.itemsPath)
                                put("saveAs", "items")
                            },
                        )
                    }
                }
                pop["itemsVar"] = JsonPrimitive(if (mapped != null) "items" else "api_resp")
                if (mapped != null) {
                    pop["fields"] = buildJsonObject {
                        put("title", buildJsonObject { put("jsonPath", mapped.titlePath); put("transforms", trimTransform()) })
                        put("url", buildJsonObject { put("jsonPath", mapped.urlPath); put("transforms", prependBaseTransform()) })
                        mapped.coverPath?.let {
                            put("cover", buildJsonObject { put("jsonPath", it); put("transforms", prependBaseTransform()) })
                        }
                    }
                    pop.remove("hasNextSelector")
                }
                feeds["popular"] = JsonObject(pop)
                feeds["latest"] = JsonObject(pop)
                if (req.url.contains("?")) {
                    val searchGuess = req.url
                        .replace(Regex("([?&](q|query|keyword|search)=)[^&]*"), "$1{{urlEncodedQuery}}")
                    if (searchGuess != req.url) {
                        val search = feeds["search"]?.jsonObject?.toMutableMap() ?: mutableMapOf()
                        search["pipeline"] = buildJsonArray {
                            add(
                                buildJsonObject {
                                    put("type", "http_request")
                                    put("method", "GET")
                                    put("url", searchGuess)
                                    put("saveAs", "api_resp")
                                },
                            )
                            if (mapped != null) {
                                add(
                                    buildJsonObject {
                                        put("type", "extract_json")
                                        put("sourceVar", "api_resp")
                                        put("itemsPath", mapped.itemsPath)
                                        put("saveAs", "items")
                                    },
                                )
                            }
                        }
                        search["itemsVar"] = JsonPrimitive("items")
                        pop["fields"]?.let { search["fields"] = it }
                        feeds["search"] = JsonObject(search)
                    }
                }
                root["feeds"] = JsonObject(feeds)
            }
        }
        saveBlueprint(updated, createSnapshot = true)
        _stageError.value = null
        _previewEmptyHint.value = null
        AppLogger.info("Network", "Auto-mapped ${req.method} ${req.url} into blueprint")
        _wizardStep.value = 2
        _activeTab.value = 1
    }

    fun resetSearchToGet() {
        val bp = _activeBlueprint.value ?: return
        val origin = _summary.value.baseUrl.trimEnd('/')
        val currentSearchUrl = _summary.value.searchUrl
            .ifBlank { "$origin/search?q={{urlEncodedQuery}}&page={{page}}" }
            .replace("{{query}}", "{{urlEncodedQuery}}")
        val cardSel = _summary.value.popularItemSel.ifBlank { "div.item" }
        val updated = mutateJson(bp) { root ->
            val feeds = root["feeds"]?.jsonObject?.toMutableMap() ?: return@mutateJson
            val pop = feeds["popular"]?.jsonObject
            val search = feeds["search"]?.jsonObject?.toMutableMap() ?: mutableMapOf()
            search["pipeline"] = buildJsonArray {
                add(
                    buildJsonObject {
                        put("type", "http_request")
                        put("method", "GET")
                        put("url", currentSearchUrl)
                        put("saveAs", "html")
                    },
                )
                add(
                    buildJsonObject {
                        put("type", "extract_html")
                        put("sourceVar", "html")
                        put("itemSelector", cardSel)
                        put("saveAs", "items")
                    },
                )
            }
            search["itemsVar"] = JsonPrimitive("items")
            search.remove("hasNextJsonPath")
            pop?.get("fields")?.let { search["fields"] = it }
            feeds["search"] = JsonObject(search)
            root["feeds"] = JsonObject(feeds)
        }
        saveBlueprint(updated)
        _stageError.value = null
        AppLogger.info("Search", "Reset search request to GET $currentSearchUrl")
    }

    fun updateField(field: String, value: String) {
        val bp = _activeBlueprint.value ?: return
        val updated = mutateJson(bp) { root ->
            when (field) {
                "meta.baseUrl", "meta.name", "meta.lang", "meta.id" -> {
                    val m = root["meta"]?.jsonObject?.toMutableMap() ?: mutableMapOf()
                    m[field.removePrefix("meta.")] = JsonPrimitive(value)
                    root["meta"] = JsonObject(m)
                }
                "feeds.popular.url" -> updateHttpUrl(root, listOf("feeds", "popular", "pipeline"), value)
                "feeds.search.url" -> updateHttpUrl(root, listOf("feeds", "search", "pipeline"), value, forceGetIfQuery = true)
                "feeds.popular.card" -> updateExtractSel(root, listOf("feeds", "popular", "pipeline"), value)
                "feeds.popular.title" -> updateNestedFieldSel(root, listOf("feeds", "popular", "fields"), "title", value)
                "feeds.popular.urlSel" -> updateNestedFieldSel(root, listOf("feeds", "popular", "fields"), "url", value, "href")
                "feeds.popular.cover" -> updateNestedFieldSel(root, listOf("feeds", "popular", "fields"), "cover", value, "data-src|data-lazy-src|src|srcset")
                "details.title" -> updateNestedFieldSel(root, listOf("details", "fields"), "title", value)
                "details.cover" -> updateNestedFieldSel(root, listOf("details", "fields"), "cover", value, "data-src|data-lazy-src|src|srcset")
                "details.synopsis" -> updateNestedFieldSel(root, listOf("details", "fields"), "synopsis", value)
                "details.genres" -> updateNestedFieldSel(root, listOf("details", "fields"), "genres", value)
                "entries.item" -> updateExtractSel(root, listOf("entries", "pipeline"), value)
                "entries.name" -> updateNestedFieldSel(root, listOf("entries", "fields"), "name", value)
                "entries.url" -> updateNestedFieldSel(root, listOf("entries", "fields"), "url", value, "href")
                "novel.content", "content.sel" -> {
                    val content = root["content"]?.jsonObject?.toMutableMap() ?: return@mutateJson
                    when (_summary.value.mediaType) {
                        "novel" -> {
                            val n = content["novel"]?.jsonObject?.toMutableMap() ?: return@mutateJson
                            n["contentSelector"] = JsonPrimitive(value)
                            content["novel"] = JsonObject(n)
                        }
                        "manga" -> {
                            val m = content["manga"]?.jsonObject?.toMutableMap() ?: return@mutateJson
                            val img = m["imageUrl"]?.jsonObject?.toMutableMap() ?: mutableMapOf()
                            img["selector"] = JsonPrimitive(value)
                            m["imageUrl"] = JsonObject(img)
                            content["manga"] = JsonObject(m)
                        }
                        else -> updateExtractSel(root, listOf("content", "anime", "serverPipeline"), value)
                    }
                    root["content"] = JsonObject(content)
                }
            }
        }
        saveBlueprint(updated)
    }

    fun toggleReverseEntries(reverse: Boolean) {
        val bp = _activeBlueprint.value ?: return
        val updated = mutateJson(bp) { root ->
            val ent = root["entries"]?.jsonObject?.toMutableMap() ?: return@mutateJson
            ent["reverseOrder"] = JsonPrimitive(reverse)
            root["entries"] = JsonObject(ent)
        }
        saveBlueprint(updated)
    }

    fun testStage(stage: String, target: String) = viewModelScope.launch {
        val bp = _activeBlueprint.value ?: return@launch
        _isBusy.value = true
        _stageError.value = null
        _previewCards.value = emptyList()
        _previewEmptyHint.value = null
        _stagePreviewBody.value = null
        try {
            val out = XStudioNative.previewStage(bp, stage, target, 1, _cookies.value)
            val parsed = parseStagePreview(stage, out)
            _stagePreviewTitle.value = parsed.title
            _previewCards.value = parsed.cards
            _stagePreviewBody.value = parsed.textBody
            _previewEmptyHint.value = parsed.emptyHint
            if (parsed.cards.isNotEmpty() && stage in listOf("popular", "latest", "search") && _sampleUrl.value.isBlank()) {
                _sampleUrl.value = parsed.cards.first().url
            }
        } catch (e: Exception) {
            _stageError.value = e.message
            AppLogger.error("Preview", "$stage failed: ${e.message}")
        } finally {
            _isBusy.value = false
        }
    }

    fun runHealthCheck() = viewModelScope.launch {
        val bp = _activeBlueprint.value ?: return@launch
        _isBusy.value = true
        _stageError.value = null
        try {
            val rep = XStudioNative.runHealthCheck(bp, "one", _cookies.value)
            _healthReport.value = rep
            AppLogger.info("HealthCheck", if (rep.overallOk) "All stages passed!" else "One or more stages failed.")
        } catch (e: Exception) {
            _stageError.value = e.message
        } finally {
            _isBusy.value = false
        }
    }

    fun exportNovelJs() = viewModelScope.launch {
        val bp = _activeBlueprint.value ?: return@launch
        _isBusy.value = true
        try {
            val gen = XStudioNative.generateLnReaderJs(bp)
            val file = store.saveExportedJs(gen.filename.ifBlank { "novel-plugin.js" }, gen.content)
            store.upsertBuild(
                BuildRecord(
                    id = UUID.randomUUID().toString(),
                    siteName = _summary.value.name,
                    packageId = _summary.value.packageId,
                    targetFormat = "ln_reader_js",
                    status = "local_ready",
                    createdAtMs = System.currentTimeMillis(),
                    localPath = file.absolutePath,
                    message = "LNReader plugin saved (${file.name})",
                ),
            )
            refreshBuilds()
            _activeTab.value = 3
            ApkInstaller.shareFile(getApplication(), file, "application/javascript", "Share LNReader Plugin")
        } catch (e: Exception) {
            _stageError.value = e.message
            AppLogger.error("NovelJS", e.message ?: "Export failed")
        } finally {
            _isBusy.value = false
        }
    }

    // ---- 1-Tap Auto-Build From Browser ----

    fun autoBuildFromBrowser(url: String, html: String, cookies: List<CookieEntry>, ua: String) = viewModelScope.launch {
        _isBusy.value = true
        _stageError.value = null
        try {
            if (cookies.isNotEmpty() || ua.isNotBlank()) {
                syncCookies(cookies, ua)
            }
            val origin = runCatching {
                val u = URI(url)
                "${u.scheme}://${u.host}"
            }.getOrDefault(url)
            if (origin.isNotBlank()) {
                updateField("meta.baseUrl", origin)
            }

            val bestApi = _capturedApis.value.firstOrNull()
            val bestMedia = _capturedRequests.value.firstOrNull { it.kind == "media" }
            if (bestMedia != null && _summary.value.mediaType == "anime") {
                importCapturedRequest(bestMedia)
                AppLogger.info("AutoBuild", "Captured video stream: ${bestMedia.url.take(80)}")
            }

            if (bestApi != null) {
                importCapturedRequest(bestApi)
                _previewEmptyHint.value = null
                _stagePreviewTitle.value = "Auto-Built from Browser API"
                _stagePreviewBody.value = "Auto-mapped JSON API:\n${bestApi.url}" +
                    (if (bestMedia != null) "\n\nAlso captured video stream:\n${bestMedia.url}" else "") +
                    "\n\nTap 'Test List' below to verify live cards."
                _wizardStep.value = 2
                _activeTab.value = 1
                return@launch
            }

            if (html.isNotBlank() && !isEpisodeOrChapterUrl(url)) {
                val rep = XStudioNative.autoDetectHtml(url, html, 200)
                _detectionReport.value = rep
                if (rep.matchedCardsCount > 0 || rep.scriptItemsPath != null) {
                    applyDetection(rep)
                    _activeTab.value = 1
                    AppLogger.info("AutoBuild", "Auto-applied ${rep.matchedCardsCount} card(s) from live DOM")
                    return@launch
                }
            } else if (isEpisodeOrChapterUrl(url)) {
                _sampleUrl.value = url
            }

            _activeTab.value = 1
            _wizardStep.value = 2
            _stagePreviewTitle.value = "Synced from Browser"
            _previewEmptyHint.value = if (bestMedia != null) {
                "Video stream captured! Open the home/listing page in Browser and tap Auto-Build again so we can capture the anime list too."
            } else {
                "Cookies & browser session synced! Scroll or search on the site in Browser so its JSON API or cards load, then tap Auto-Build again."
            }
        } catch (e: Exception) {
            _stageError.value = e.message
            AppLogger.error("AutoBuild", e.message ?: "Auto-build failed")
        } finally {
            _isBusy.value = false
        }
    }

    // ---- GitHub Auth & Zero-Touch Auto Workflow ----

    fun saveOauthClientId(clientId: String) = viewModelScope.launch {
        prefs.setOauthClientId(clientId)
        _signInError.value = null
        AppLogger.info("GitHub", "Saved OAuth Client ID")
    }

    fun startDeviceLogin(overrideClientId: String = "") = viewModelScope.launch {
        _signInError.value = null
        val clientId = overrideClientId.trim()
            .ifBlank { prefs.oauthClientId.first().trim() }
            .ifBlank { BuildConfig.GITHUB_OAUTH_CLIENT_ID.trim() }
        if (clientId.isBlank()) {
            _signInError.value = "No GitHub OAuth Client ID configured. Use the 10-second Pre-filled Token button below, or paste your OAuth App Client ID under Optional Device Flow."
            return@launch
        }
        _isBusy.value = true
        try {
            val dev = gh.requestDeviceCode(clientId)
            _deviceCodePrompt.value = dev.userCode
            runCatching {
                val cm = getApplication<Application>().getSystemService(android.content.Context.CLIPBOARD_SERVICE) as android.content.ClipboardManager
                cm.setPrimaryClip(android.content.ClipData.newPlainText("GitHub Code", dev.userCode))
            }
            val browserIntent = Intent(Intent.ACTION_VIEW, Uri.parse(dev.verificationUri))
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            getApplication<Application>().startActivity(browserIntent)
            for (i in 1..60) {
                delay((dev.intervalSeconds.coerceAtLeast(5)) * 1000L)
                val token = runCatching { gh.pollDeviceToken(clientId, dev.deviceCode) }.getOrNull()
                if (!token.isNullOrBlank()) {
                    _deviceCodePrompt.value = null
                    saveGitHubToken(token)
                    return@launch
                }
            }
            _deviceCodePrompt.value = null
            _signInError.value = "Device login timed out. Tap Sign in with GitHub to try again."
        } catch (e: Exception) {
            _signInError.value = e.message ?: "Device login failed"
            AppLogger.error("GitHub", e.message ?: "Device login failed")
        } finally {
            _isBusy.value = false
        }
    }

    fun saveGitHubToken(token: String) = viewModelScope.launch {
        _isBusy.value = true
        _signInError.value = null
        try {
            val user = gh.getCurrentUser(token.trim())
            prefs.githubToken = token.trim()
            _gitHubUser.value = user
            AppLogger.info("GitHub", "Signed in as @${user.login}")
        } catch (e: Exception) {
            _signInError.value = e.message ?: "Invalid GitHub token"
            AppLogger.error("GitHub", e.message ?: "Invalid token")
        } finally {
            _isBusy.value = false
        }
    }

    fun signOutGitHub() = viewModelScope.launch {
        prefs.clearGitHubSession()
        prefs.setRepo("")
        _gitHubUser.value = null
        _signInError.value = null
        AppLogger.info("GitHub", "Signed out")
    }

    fun autoSetupRepo(repoName: String, isPrivate: Boolean) = viewModelScope.launch {
        val token = prefs.githubToken ?: return@launch
        _isBusy.value = true
        try {
            val user = _gitHubUser.value ?: gh.getCurrentUser(token)
            val existing = gh.listRepos(token).find { it.name.equals(repoName, ignoreCase = true) }
            val repo = existing ?: gh.createExtensionsRepo(token, repoName, isPrivate)
            gh.bootstrapExtensionRepo(token, repo.fullName, repo.defaultBranch)
            prefs.setRepo(repo.fullName, repo.defaultBranch)
            AppLogger.info("GitHub", "Ready: ${repo.fullName} (workflow installed)")
        } catch (e: Exception) {
            handleGitHubError(e)
        } finally {
            _isBusy.value = false
        }
    }

    fun uploadSigningPassword(secretPass: String) = viewModelScope.launch {
        val token = prefs.githubToken ?: return@launch
        val repo = prefs.repoFullName.first()
        if (repo.isBlank()) return@launch
        _isBusy.value = true
        try {
            gh.putRepoSecret(token, repo, "KEYSTORE_PASSWORD", secretPass)
            gh.putRepoSecret(token, repo, "KEY_PASSWORD", secretPass)
            gh.putRepoSecret(token, repo, "KEY_ALIAS", "xstudio")
            prefs.keystorePassword = secretPass
            prefs.setKeystoreReady(true)
            AppLogger.info("GitHub", "Uploaded encrypted signing secrets to $repo")
        } catch (e: Exception) {
            handleGitHubError(e)
        } finally {
            _isBusy.value = false
        }
    }

    fun buildAndShipApk() = viewModelScope.launch {
        val bp = _activeBlueprint.value ?: return@launch
        val token = prefs.githubToken
        val repo = prefs.repoFullName.first()
        val branch = prefs.repoBranch.first()
        if (token.isNullOrBlank() || repo.isBlank()) {
            _stageError.value = "Connect GitHub & auto-setup your extensions repo in the Builds tab first."
            _activeTab.value = 3
            return@launch
        }

        _isBusy.value = true
        _stageError.value = null
        try {
            store.saveSite(bp, createSnapshot = true)
            val target = when (_summary.value.mediaType) {
                "manga" -> "mihon_apk"
                "novel" -> "tsundoku_novel_apk"
                else -> "aniyomi_apk"
            }
            val proj = XStudioNative.generateAndroidProject(bp, target, 35)
            val slug = _summary.value.name.lowercase().replace(Regex("[^a-z0-9]+"), "-").trim('-').ifBlank { "extension" }
            gh.pushProjectAtomic(
                token = token,
                repoFullName = repo,
                branch = branch,
                folderPrefix = "extensions/$slug",
                files = proj.files,
                commitMessage = "feat($slug): push generated extension source from XStudio Android",
            )
            val buildId = UUID.randomUUID().toString()
            store.upsertBuild(
                BuildRecord(
                    id = buildId,
                    siteName = _summary.value.name,
                    packageId = _summary.value.packageId,
                    targetFormat = target,
                    status = "queued",
                    createdAtMs = System.currentTimeMillis(),
                    message = "Pushed to $repo — starting GitHub Actions...",
                ),
            )
            refreshBuilds()
            val work = OneTimeWorkRequestBuilder<CloudBuildWorker>()
                .setInputData(
                    Data.Builder()
                        .putString("build_id", buildId)
                        .putString("repo", repo)
                        .putString("site_name", _summary.value.name)
                        .putString("package_id", _summary.value.packageId)
                        .putString("slug", slug)
                        .build(),
                )
                .build()
            WorkManager.getInstance(getApplication()).enqueue(work)
            AppLogger.info("CloudBuild", "Pushed $slug (${proj.files.size} files) to $repo")
            _activeTab.value = 3
        } catch (e: Exception) {
            handleGitHubError(e)
            _stageError.value = e.message
        } finally {
            _isBusy.value = false
        }
    }

    fun installApk(file: File) {
        ApkInstaller.installApk(getApplication(), file)
    }

    fun shareFile(file: File, mime: String) {
        ApkInstaller.shareFile(getApplication(), file, mime, "Share ${file.name}")
    }

    fun setDynamicColor(enabled: Boolean) = viewModelScope.launch {
        prefs.setDynamicColor(enabled)
    }

    private fun handleGitHubError(e: Exception) {
        if (e is GitHubUnauthorizedException) {
            prefs.clearGitHubSession()
            _gitHubUser.value = null
        }
        AppLogger.error("GitHub", e.message ?: "GitHub error")
    }

    private fun saveBlueprint(json: String, createSnapshot: Boolean = false) {
        _activeBlueprint.value = json
        _summary.value = parseSummary(json)
        viewModelScope.launch {
            store.saveSite(json, createSnapshot = createSnapshot)
            refreshSites()
        }
    }

    private fun mutateJson(raw: String, block: (MutableMap<String, JsonElement>) -> Unit): String {
        val map = XStudioNative.json.parseToJsonElement(raw).jsonObject.toMutableMap()
        block(map)
        return JsonObject(map).toString()
    }

    private fun updateHttpUrl(
        root: MutableMap<String, JsonElement>,
        path: List<String>,
        url: String,
        forceGetIfQuery: Boolean = false,
    ) {
        if (path.size != 3) return
        val feeds = root[path[0]]?.jsonObject?.toMutableMap() ?: return
        val stage = feeds[path[1]]?.jsonObject?.toMutableMap() ?: return
        val pipe = stage[path[2]]?.jsonArray?.toMutableList() ?: return
        for (i in pipe.indices) {
            val s = pipe[i].jsonObject.toMutableMap()
            if (s["type"]?.jsonPrimitive?.content == "http_request") {
                val safeUrl = if (forceGetIfQuery) url.replace("{{query}}", "{{urlEncodedQuery}}") else url
                s["url"] = JsonPrimitive(safeUrl)
                if (forceGetIfQuery && (safeUrl.contains("?") || safeUrl.contains("{{urlEncodedQuery}}"))) {
                    s["method"] = JsonPrimitive("GET")
                    s["body"] = buildJsonObject { put("type", "none") }
                }
                pipe[i] = JsonObject(s)
                break
            }
        }
        stage[path[2]] = JsonArray(pipe)
        feeds[path[1]] = JsonObject(stage)
        root[path[0]] = JsonObject(feeds)
    }

    private fun updateExtractSel(root: MutableMap<String, JsonElement>, path: List<String>, sel: String) {
        when (path.size) {
            3 -> {
                val a = root[path[0]]?.jsonObject?.toMutableMap() ?: return
                val b = a[path[1]]?.jsonObject?.toMutableMap() ?: return
                val pipe = b[path[2]]?.jsonArray?.toMutableList() ?: return
                for (i in pipe.indices) {
                    val s = pipe[i].jsonObject.toMutableMap()
                    if (s["type"]?.jsonPrimitive?.content == "extract_html") {
                        s["itemSelector"] = JsonPrimitive(sel)
                        pipe[i] = JsonObject(s)
                        break
                    }
                }
                b[path[2]] = JsonArray(pipe)
                a[path[1]] = JsonObject(b)
                root[path[0]] = JsonObject(a)
            }
            2 -> {
                val a = root[path[0]]?.jsonObject?.toMutableMap() ?: return
                val pipe = a[path[1]]?.jsonArray?.toMutableList() ?: return
                for (i in pipe.indices) {
                    val s = pipe[i].jsonObject.toMutableMap()
                    if (s["type"]?.jsonPrimitive?.content == "extract_html") {
                        s["itemSelector"] = JsonPrimitive(sel)
                        pipe[i] = JsonObject(s)
                        break
                    }
                }
                a[path[1]] = JsonArray(pipe)
                root[path[0]] = JsonObject(a)
            }
        }
    }

    private fun updateNestedFieldSel(
        root: MutableMap<String, JsonElement>,
        path: List<String>,
        key: String,
        selector: String,
        defaultAttr: String? = null,
    ) {
        if (path.size == 3) {
            val a = root[path[0]]?.jsonObject?.toMutableMap() ?: return
            val b = a[path[1]]?.jsonObject?.toMutableMap() ?: return
            val f = b[path[2]]?.jsonObject?.toMutableMap() ?: mutableMapOf()
            val cur = f[key]?.jsonObject?.toMutableMap() ?: mutableMapOf()
            cur["selector"] = JsonPrimitive(selector)
            if (defaultAttr != null && !cur.containsKey("attr")) cur["attr"] = JsonPrimitive(defaultAttr)
            f[key] = JsonObject(cur)
            b[path[2]] = JsonObject(f)
            a[path[1]] = JsonObject(b)
            root[path[0]] = JsonObject(a)
        } else if (path.size == 2) {
            val a = root[path[0]]?.jsonObject?.toMutableMap() ?: return
            val f = a[path[1]]?.jsonObject?.toMutableMap() ?: mutableMapOf()
            val cur = f[key]?.jsonObject?.toMutableMap() ?: mutableMapOf()
            cur["selector"] = JsonPrimitive(selector)
            if (defaultAttr != null && !cur.containsKey("attr")) cur["attr"] = JsonPrimitive(defaultAttr)
            f[key] = JsonObject(cur)
            a[path[1]] = JsonObject(f)
            root[path[0]] = JsonObject(a)
        }
    }

    private fun parseSummary(raw: String): WizardSummary {
        return runCatching {
            val root = XStudioNative.json.parseToJsonElement(raw).jsonObject
            val meta = root["meta"]?.jsonObject
            val feeds = root["feeds"]?.jsonObject
            val pop = feeds?.get("popular")?.jsonObject
            val popPipe = pop?.get("pipeline")?.jsonArray
            val popFields = pop?.get("fields")?.jsonObject
            val searchPipe = feeds?.get("search")?.jsonObject?.get("pipeline")?.jsonArray
            val detFields = root["details"]?.jsonObject?.get("fields")?.jsonObject
            val entries = root["entries"]?.jsonObject
            val entPipe = entries?.get("pipeline")?.jsonArray
            val entFields = entries?.get("fields")?.jsonObject
            val mediaType = meta?.get("mediaType")?.jsonPrimitive?.content ?: "anime"
            val contentSel = when (mediaType) {
                "novel" -> root["content"]?.jsonObject?.get("novel")?.jsonObject?.get("contentSelector")?.jsonPrimitive?.content.orEmpty()
                "manga" -> root["content"]?.jsonObject?.get("manga")?.jsonObject?.get("imageUrl")?.jsonObject?.get("selector")?.jsonPrimitive?.content.orEmpty()
                else -> root["content"]?.jsonObject?.get("anime")?.jsonObject?.get("serverPipeline")?.jsonArray
                    ?.firstOrNull { it.jsonObject["type"]?.jsonPrimitive?.content == "extract_html" }
                    ?.jsonObject?.get("itemSelector")?.jsonPrimitive?.content.orEmpty()
            }
            WizardSummary(
                name = meta?.get("name")?.jsonPrimitive?.content.orEmpty(),
                baseUrl = meta?.get("baseUrl")?.jsonPrimitive?.content.orEmpty(),
                lang = meta?.get("lang")?.jsonPrimitive?.content ?: "en",
                mediaType = mediaType,
                packageId = meta?.get("id")?.jsonPrimitive?.content.orEmpty(),
                popularUrl = popPipe?.firstOrNull { it.jsonObject["type"]?.jsonPrimitive?.content == "http_request" }?.jsonObject?.get("url")?.jsonPrimitive?.content.orEmpty(),
                popularItemSel = popPipe?.firstOrNull { it.jsonObject["type"]?.jsonPrimitive?.content == "extract_html" }?.jsonObject?.get("itemSelector")?.jsonPrimitive?.content.orEmpty(),
                popularTitleSel = popFields?.get("title")?.jsonObject?.get("selector")?.jsonPrimitive?.content.orEmpty(),
                popularUrlSel = popFields?.get("url")?.jsonObject?.get("selector")?.jsonPrimitive?.content.orEmpty(),
                popularCoverSel = popFields?.get("cover")?.jsonObject?.get("selector")?.jsonPrimitive?.content.orEmpty(),
                searchUrl = searchPipe?.firstOrNull { it.jsonObject["type"]?.jsonPrimitive?.content == "http_request" }?.jsonObject?.get("url")?.jsonPrimitive?.content.orEmpty(),
                detailsTitleSel = detFields?.get("title")?.jsonObject?.get("selector")?.jsonPrimitive?.content.orEmpty(),
                detailsCoverSel = detFields?.get("cover")?.jsonObject?.get("selector")?.jsonPrimitive?.content.orEmpty(),
                detailsSynopsisSel = detFields?.get("synopsis")?.jsonObject?.get("selector")?.jsonPrimitive?.content.orEmpty(),
                detailsGenresSel = detFields?.get("genres")?.jsonObject?.get("selector")?.jsonPrimitive?.content.orEmpty(),
                entriesItemSel = entPipe?.firstOrNull { it.jsonObject["type"]?.jsonPrimitive?.content == "extract_html" }?.jsonObject?.get("itemSelector")?.jsonPrimitive?.content.orEmpty(),
                entriesNameSel = entFields?.get("name")?.jsonObject?.get("selector")?.jsonPrimitive?.content.orEmpty(),
                entriesUrlSel = entFields?.get("url")?.jsonObject?.get("selector")?.jsonPrimitive?.content.orEmpty(),
                reverseEntries = entries?.get("reverseOrder")?.jsonPrimitive?.booleanOrNull ?: true,
                contentSel = contentSel,
            )
        }.getOrDefault(WizardSummary())
    }

    private data class JsonCatalogMapping(
        val itemsPath: String,
        val titlePath: String,
        val urlPath: String,
        val coverPath: String?,
    )

    private data class ParsedStagePreview(
        val title: String,
        val cards: List<PreviewCard> = emptyList(),
        val textBody: String? = null,
        val emptyHint: String? = null,
    )

    private fun isEpisodeOrChapterUrl(url: String): Boolean {
        val path = runCatching { URI(url).path.orEmpty() }.getOrDefault(url).lowercase()
        return Regex("/(watch|episode|ep|chapter|read)/").containsMatchIn(path)
    }

    private fun looksLikeCatalogJsonApi(req: CapturedRequest): Boolean {
        if (req.kind != "fetch") return false
        val body = req.responsePreview?.trim().orEmpty()
        if (!body.startsWith("{") && !body.startsWith("[")) return false
        return inferJsonCatalogMapping(body) != null
    }

    private fun inferJsonCatalogMapping(raw: String?): JsonCatalogMapping? {
        if (raw.isNullOrBlank()) return null
        val root = runCatching { XStudioNative.json.parseToJsonElement(raw) }.getOrNull() ?: return null
        val candidates = mutableListOf<Pair<String, JsonArray>>()
        if (root is JsonArray) {
            candidates.add("\$[*]" to root)
        } else if (root is JsonObject) {
            listOf("data", "results", "items", "animes", "anime", "manga", "novels", "list", "records", "media").forEach { key ->
                val v = root[key]
                if (v is JsonArray) candidates.add("\$.$key[*]" to v)
                else if (v is JsonObject) {
                    listOf("results", "items", "animes", "list", "records", "media", "data").forEach { sub ->
                        val sv = v[sub]
                        if (sv is JsonArray) candidates.add("\$.$key.$sub[*]" to sv)
                    }
                }
            }
        }
        val (path, arr) = candidates.firstOrNull { (_, a) ->
            a.isNotEmpty() && a.first() is JsonObject && (a.first() as JsonObject).keys.size >= 2
        } ?: return null
        val sample = arr.first() as JsonObject
        val titleKey = listOf("title", "name", "englishTitle", "english", "romaji", "title_english", "name_en")
            .firstOrNull { sample.containsKey(it) } ?: return null
        val urlKey = listOf("url", "link", "slug", "href", "id", "mal_id")
            .firstOrNull { sample.containsKey(it) } ?: titleKey
        val coverKey = listOf("cover", "image", "poster", "thumbnail", "coverImage", "bannerImage", "img", "pic")
            .firstOrNull { sample.containsKey(it) }
        return JsonCatalogMapping(
            itemsPath = path,
            titlePath = "\$.$titleKey",
            urlPath = "\$.$urlKey",
            coverPath = coverKey?.let { "\$.$it" },
        )
    }

    private fun parseStagePreview(stage: String, out: JsonElement): ParsedStagePreview {
        val label = when (stage) {
            "popular" -> "Popular Feed"
            "latest" -> "Latest Feed"
            "search" -> "Search Results"
            "details" -> "Series Info"
            "entries" -> "Episodes / Chapters"
            else -> "Content Preview"
        }
        return when (stage) {
            "popular", "latest", "search" -> {
                val arr = (out as? JsonObject)?.get("items") as? JsonArray ?: JsonArray(emptyList())
                val cards = arr.take(12).mapNotNull { el ->
                    val o = el as? JsonObject ?: return@mapNotNull null
                    val t = o["title"]?.jsonPrimitive?.content.orEmpty()
                    val u = o["url"]?.jsonPrimitive?.content.orEmpty()
                    val c = o["cover"]?.jsonPrimitive?.content
                    if (t.isBlank() && u.isBlank()) null else PreviewCard(title = t.ifBlank { u }, subtitle = u, url = u, cover = c)
                }
                if (cards.isEmpty()) {
                    ParsedStagePreview(
                        title = "$label — 0 items",
                        emptyHint = "No items matched via plain HTTP. This site likely loads cards with JavaScript (React/Vite/SPA) or an API. Open Browser to auto-capture its API or pick cards.",
                    )
                } else {
                    ParsedStagePreview(title = "$label (${arr.size} found)", cards = cards)
                }
            }
            "details" -> {
                val o = out as? JsonObject
                val title = o?.get("title")?.jsonPrimitive?.content.orEmpty()
                val cover = o?.get("cover")?.jsonPrimitive?.content
                val syn = o?.get("synopsis")?.jsonPrimitive?.content.orEmpty()
                val genres = (o?.get("genres") as? JsonArray)?.joinToString(", ") { it.jsonPrimitive.content }.orEmpty()
                if (title.isBlank() && syn.isBlank()) {
                    ParsedStagePreview(title = label, emptyHint = "No title/synopsis found yet. Open a series info page in Browser and tap Auto-Fill.")
                } else {
                    ParsedStagePreview(
                        title = label,
                        cards = listOf(PreviewCard(title = title.ifBlank { "Untitled" }, subtitle = genres, cover = cover)),
                        textBody = syn.take(600).ifBlank { null },
                    )
                }
            }
            "entries" -> {
                val arr = out as? JsonArray ?: JsonArray(emptyList())
                val cards = arr.take(15).mapNotNull { el ->
                    val o = el as? JsonObject ?: return@mapNotNull null
                    val n = o["name"]?.jsonPrimitive?.content.orEmpty()
                    val u = o["url"]?.jsonPrimitive?.content.orEmpty()
                    PreviewCard(title = n.ifBlank { u }, subtitle = u, url = u)
                }
                if (cards.isEmpty()) {
                    ParsedStagePreview(title = "$label — 0 found", emptyHint = "No episodes/chapters found. Open a series page in Browser where the list is visible and tap Auto-Fill.")
                } else {
                    ParsedStagePreview(title = "$label (${arr.size} found)", cards = cards)
                }
            }
            else -> {
                ParsedStagePreview(title = label, textBody = out.toString().take(1200))
            }
        }
    }

    private fun trimTransform() = buildJsonArray { add(buildJsonObject { put("op", "trim") }) }
    private fun prependBaseTransform() = buildJsonArray { add(buildJsonObject { put("op", "prepend_base") }) }

    private fun normalizeUrl(raw: String): String {
        val t = raw.trim()
        return if (t.startsWith("http://", true) || t.startsWith("https://", true)) t else "https://$t"
    }

    private fun fallbackStarterJson(mediaType: String): String =
        """{"schemaVersion":1,"meta":{"id":"com.xstudio.custom.$mediaType","name":"New $mediaType","mediaType":"$mediaType","targetFormats":["aniyomi_apk"],"baseUrl":"https://example.com","lang":"en","versionCode":1,"nsfw":false},"http":{"defaultHeaders":{},"rateLimitPerSecond":2.0,"timeoutSecs":25,"useWebviewSession":true},"feeds":{"popular":{"pipeline":[{"type":"http_request","method":"GET","url":"{{baseUrl}}","saveAs":"page"},{"type":"extract_html","sourceVar":"page","itemSelector":".item","saveAs":"items"}],"itemsVar":"items","fields":{"title":{"selector":"a"},"url":{"selector":"a","attr":"href"}}}},"details":{"pipeline":[{"type":"http_request","method":"GET","url":"{{url}}","saveAs":"page"}],"sourceVar":"page","fields":{"title":{"selector":"h1"}}},"entries":{"kind":"episodes","pipeline":[{"type":"http_request","method":"GET","url":"{{url}}","saveAs":"page"},{"type":"extract_html","sourceVar":"page","itemSelector":"li","saveAs":"items"}],"itemsVar":"items","reverseOrder":true,"fields":{"name":{"selector":"a"},"url":{"selector":"a","attr":"href"}}},"content":{}}"""
}
