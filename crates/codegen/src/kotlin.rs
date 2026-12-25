use crate::error::CodegenError;
use crate::lnreader::sanitize_pascal_ident;
use aniyomi_blueprint::{Blueprint, MediaType, SearchFilter, TargetFormat};

pub struct GeneratedKotlinSource {
    pub package_name: String,
    pub class_name: String,
    pub extension_kt: String,
    pub runtime_kt: String,
}

pub fn generate_kotlin_extension(
    bp: &Blueprint,
    target: TargetFormat,
) -> Result<GeneratedKotlinSource, CodegenError> {
    let report = bp.validate();
    if !report.valid {
        let errs: Vec<String> = report
            .issues
            .iter()
            .map(|i| format!("{}: {}", i.path, i.message))
            .collect();
        return Err(CodegenError::InvalidBlueprint(errs.join("; ")));
    }

    let class_name = sanitize_pascal_ident(&bp.meta.name);
    let package_name = bp.meta.id.clone();
    let runtime_kt = crate::runtime_kt::render_blueprint_runtime_kt(&package_name);
    let bp_json_raw = serde_json::to_string_pretty(bp)?;
    let bp_kotlin_string = escape_kotlin_raw_string(&bp_json_raw);
    let filter_kt = render_filter_list_kt(bp, bp.meta.media_type == MediaType::Anime);

    let extension_kt = match (bp.meta.media_type, target) {
        (MediaType::Anime, TargetFormat::AniyomiApk) => render_anime_source_kt(
            &package_name,
            &class_name,
            bp,
            &bp_kotlin_string,
            &filter_kt,
        ),
        (MediaType::Manga, TargetFormat::AniyomiApk | TargetFormat::MihonApk) => {
            render_manga_source_kt(&package_name, &class_name, bp, &bp_kotlin_string, &filter_kt, false)
        }
        (MediaType::Novel, TargetFormat::TsundokuNovelApk | TargetFormat::IReaderNovelApk) => {
            render_manga_source_kt(&package_name, &class_name, bp, &bp_kotlin_string, &filter_kt, true)
        }
        (media, format) => return Err(CodegenError::UnsupportedTarget { format, media }),
    };

    Ok(GeneratedKotlinSource {
        package_name,
        class_name,
        extension_kt,
        runtime_kt,
    })
}

fn render_anime_source_kt(
    pkg: &str,
    class_name: &str,
    bp: &Blueprint,
    bp_json_lit: &str,
    filter_kt: &str,
) -> String {
    let supports_latest = bp.feeds.latest.is_some();
    let name_lit = serde_json::to_string(&bp.meta.name).unwrap();
    let base_lit = serde_json::to_string(&bp.meta.base_url.trim_end_matches('/')).unwrap();
    let lang_lit = serde_json::to_string(&bp.meta.lang).unwrap();

    format!(
        r#"package {pkg}

import eu.kanade.tachiyomi.animesource.AnimeCatalogueSource
import eu.kanade.tachiyomi.animesource.model.AnimeFilter
import eu.kanade.tachiyomi.animesource.model.AnimeFilterList
import eu.kanade.tachiyomi.animesource.model.AnimesPage
import eu.kanade.tachiyomi.animesource.model.SAnime
import eu.kanade.tachiyomi.animesource.model.SEpisode
import eu.kanade.tachiyomi.animesource.model.Track
import eu.kanade.tachiyomi.animesource.model.Video
import eu.kanade.tachiyomi.animesource.online.AnimeHttpSource
import okhttp3.Headers
import okhttp3.Request
import okhttp3.Response
import org.json.JSONObject
import rx.Observable
import java.net.URLEncoder

class {class_name} : AnimeHttpSource(), AnimeCatalogueSource {{

    override val name: String = {name_lit}
    override val baseUrl: String = {base_lit}
    override val lang: String = {lang_lit}
    override val supportsLatest: Boolean = {supports_latest}

    private val blueprint: JSONObject by lazy {{ JSONObject({bp_json_lit}) }}
    private val runtime: BlueprintRuntime by lazy {{ BlueprintRuntime(client, blueprint) }}

    override fun headersBuilder(): Headers.Builder {{
        val builder = super.headersBuilder()
        val defaults = blueprint.optJSONObject("http")?.optJSONObject("defaultHeaders")
        if (defaults != null) {{
            val keys = defaults.keys()
            while (keys.hasNext()) {{
                val k = keys.next()
                builder[k] = defaults.optString(k, "")
            }}
        }}
        return builder
    }}

    override fun fetchPopularAnime(page: Int): Observable<AnimesPage> = Observable.fromCallable {{
        val feed = blueprint.getJSONObject("feeds").optJSONObject("popular")
            ?: blueprint.getJSONObject("feeds").getJSONObject("latest")
        runFeed(feed, page)
    }}

    override fun fetchLatestUpdates(page: Int): Observable<AnimesPage> = Observable.fromCallable {{
        val feed = blueprint.getJSONObject("feeds").getJSONObject("latest")
        runFeed(feed, page)
    }}

    override fun fetchSearchAnime(page: Int, query: String, filters: AnimeFilterList): Observable<AnimesPage> =
        Observable.fromCallable {{
            val search = blueprint.getJSONObject("feeds").getJSONObject("search")
            val ctx = runtime.newContext(
                mapOf(
                    "query" to query,
                    "urlEncodedQuery" to URLEncoder.encode(query, "UTF-8"),
                ),
            )
            applyAnimeFilters(filters, ctx)
            runtime.injectPagination(ctx, search.optJSONObject("pagination"), page)
            runtime.executePipeline(search.optJSONArray("pipeline"), ctx)
            parseAnimesPage(search, ctx)
        }}

    override fun fetchAnimeDetails(anime: SAnime): Observable<SAnime> = Observable.fromCallable {{
        val details = blueprint.getJSONObject("details")
        val fullUrl = runtime.resolveUrl(anime.url)
        val ctx = runtime.newContext(mapOf("url" to fullUrl))
        runtime.executePipeline(details.optJSONArray("pipeline"), ctx)
        val src = ctx[details.optString("sourceVar", "page")]
        val fields = details.getJSONObject("fields")

        SAnime.create().apply {{
            url = anime.url
            title = runtime.extractSourceField(src, fields.optJSONObject("title"), ctx).ifEmpty {{ anime.title }}
            thumbnail_url = runtime.extractSourceField(src, fields.optJSONObject("cover"), ctx).ifEmpty {{ anime.thumbnail_url }}
            description = runtime.extractSourceField(src, fields.optJSONObject("synopsis"), ctx)
            author = runtime.extractSourceField(src, fields.optJSONObject("author"), ctx)
            artist = runtime.extractSourceField(src, fields.optJSONObject("artist"), ctx)
            val genreList = runtime.extractSourceList(src, fields.optJSONObject("genres"), ctx)
            genre = genreList.joinToString(", ")
            status = mapStatus(
                runtime.extractSourceField(src, fields.optJSONObject("status"), ctx),
                fields.optJSONObject("status")?.optJSONObject("statusMap"),
            )
            initialized = true
        }}
    }}

    override fun fetchEpisodeList(anime: SAnime): Observable<List<SEpisode>> = Observable.fromCallable {{
        val entries = blueprint.getJSONObject("entries")
        val fullUrl = runtime.resolveUrl(anime.url)
        val ctx = runtime.newContext(mapOf("url" to fullUrl))
        runtime.executePipeline(entries.optJSONArray("pipeline"), ctx)
        val items = runtime.toItems(ctx[entries.optString("itemsVar", "items")])
        val fields = entries.getJSONObject("fields")

        val list = items.mapIndexedNotNull {{ idx, item ->
            val oneIdx = idx + 1
            val epUrl = runtime.extractItemField(item, fields.optJSONObject("url"), ctx, oneIdx)
            if (epUrl.isEmpty()) return@mapIndexedNotNull null
            SEpisode.create().apply {{
                url = epUrl
                name = runtime.extractItemField(item, fields.optJSONObject("name"), ctx, oneIdx)
                    .ifEmpty {{ "Episode $oneIdx" }}
                val numStr = runtime.extractItemField(item, fields.optJSONObject("number"), ctx, oneIdx)
                episode_number = numStr.toFloatOrNull() ?: oneIdx.toFloat()
                scanlator = runtime.extractItemField(item, fields.optJSONObject("scanlator"), ctx, oneIdx).ifEmpty {{ null }}
            }}
        }}
        if (entries.optBoolean("reverseOrder", false)) list.reversed() else list
    }}

    override fun fetchVideoList(episode: SEpisode): Observable<List<Video>> = Observable.fromCallable {{
        val animeCfg = blueprint.getJSONObject("content").getJSONObject("anime")
        val fullEpUrl = runtime.resolveUrl(episode.url)
        val serverSteps = animeCfg.optJSONArray("serverPipeline")

        val servers: List<Pair<String, String>> = if (serverSteps != null && serverSteps.length() > 0) {{
            val sCtx = runtime.newContext(mapOf("url" to fullEpUrl))
            runtime.executePipeline(serverSteps, sCtx)
            val sItems = runtime.toItems(sCtx[animeCfg.optString("serversVar", "servers")])
            val sf = animeCfg.getJSONObject("serverFields")
            sItems.mapNotNull {{ item ->
                val sUrl = runtime.extractItemField(item, sf.optJSONObject("url"), sCtx)
                if (sUrl.isEmpty()) null else runtime.extractItemField(item, sf.optJSONObject("name"), sCtx).ifEmpty {{ "Default" }} to sUrl
            }}.ifEmpty {{ listOf("Default" to fullEpUrl) }}
        }} else {{
            listOf("Default" to fullEpUrl)
        }}

        val allVideos = ArrayList<Video>()
        val vf = animeCfg.getJSONObject("videoFields")
        val reqHeadersObj = animeCfg.optJSONObject("requiredHeaders")
        val baseHeaders = Headers.Builder().apply {{
            if (reqHeadersObj != null) {{
                val keys = reqHeadersObj.keys()
                while (keys.hasNext()) {{
                    val k = keys.next()
                    set(k, reqHeadersObj.optString(k, ""))
                }}
            }}
        }}.build()

        for ((srvName, srvUrl) in servers) {{
            try {{
                val vCtx = runtime.newContext(
                    mapOf(
                        "url" to fullEpUrl,
                        "serverName" to srvName,
                        "serverUrl" to runtime.resolveUrl(srvUrl),
                    ),
                )
                runtime.executePipeline(animeCfg.optJSONArray("videoPipeline"), vCtx)

                val subs = ArrayList<Track>()
                val subVar = animeCfg.optString("subtitlesVar", "")
                val subFields = animeCfg.optJSONObject("subtitleFields")
                if (subVar.isNotEmpty() && subFields != null && vCtx.containsKey(subVar)) {{
                    for (sItem in runtime.toItems(vCtx[subVar])) {{
                        val subUrl = runtime.extractItemField(sItem, subFields.optJSONObject("url"), vCtx)
                        if (subUrl.isNotEmpty()) {{
                            val langLabel = runtime.extractItemField(sItem, subFields.optJSONObject("label"), vCtx)
                                .ifEmpty {{ runtime.extractItemField(sItem, subFields.optJSONObject("lang"), vCtx) }}
                                .ifEmpty {{ "English" }}
                            subs.add(Track(subUrl, langLabel))
                        }}
                    }}
                }}

                for (vItem in runtime.toItems(vCtx[animeCfg.optString("videosVar", "videos")])) {{
                    val videoUrl = runtime.extractItemField(vItem, vf.optJSONObject("url"), vCtx)
                    if (videoUrl.isEmpty()) continue
                    val quality = runtime.extractItemField(vItem, vf.optJSONObject("quality"), vCtx)
                        .ifEmpty {{ srvName }}
                    allVideos.add(Video(videoUrl, "$srvName - $quality", videoUrl, baseHeaders, subs))
                }}
            }} catch (_: Exception) {{}}
        }}
        allVideos
    }}

    override fun getFilterList(): AnimeFilterList = {filter_kt}

    private fun runFeed(feed: JSONObject, page: Int): AnimesPage {{
        val ctx = runtime.newContext()
        runtime.injectPagination(ctx, feed.optJSONObject("pagination"), page)
        runtime.executePipeline(feed.optJSONArray("pipeline"), ctx)
        return parseAnimesPage(feed, ctx)
    }}

    private fun parseAnimesPage(feed: JSONObject, ctx: Map<String, Any?>): AnimesPage {{
        val items = runtime.toItems(ctx[feed.optString("itemsVar", "items")])
        val fields = feed.getJSONObject("fields")
        val list = items.mapIndexedNotNull {{ idx, item ->
            val oneIdx = idx + 1
            val u = runtime.extractItemField(item, fields.optJSONObject("url"), ctx, oneIdx)
            val t = runtime.extractItemField(item, fields.optJSONObject("title"), ctx, oneIdx)
            if (u.isEmpty() && t.isEmpty()) return@mapIndexedNotNull null
            SAnime.create().apply {{
                url = u
                title = t
                thumbnail_url = runtime.extractItemField(item, fields.optJSONObject("cover"), ctx, oneIdx).ifEmpty {{ null }}
            }}
        }}
        val hasNext = runtime.checkHasNext(
            ctx,
            feed.optString("hasNextSelector", "").ifEmpty {{ null }},
            feed.optString("hasNextJsonPath", "").ifEmpty {{ null }},
        )
        return AnimesPage(list, hasNext)
    }}

    private fun applyAnimeFilters(filters: AnimeFilterList, ctx: MutableMap<String, Any?>) {{
        for (f in filters) {{
            val key = f.name
            ctx["filter.$key"] = when (f) {{
                is AnimeFilter.Text -> f.state
                is AnimeFilter.CheckBox -> f.state.toString()
                is AnimeFilter.Select<*> -> f.values[f.state].toString()
                else -> ""
            }}
        }}
    }}

    private fun mapStatus(raw: String, customMap: JSONObject?): Int {{
        val trimmed = raw.trim()
        val mapped = customMap?.optString(trimmed, "").orEmpty().ifEmpty {{ trimmed.lowercase() }}
        return when {{
            mapped.contains("ongoing") || mapped.contains("airing") -> SAnime.ONGOING
            mapped.contains("completed") || mapped.contains("finished") -> SAnime.COMPLETED
            mapped.contains("hiatus") -> SAnime.ON_HIATUS
            mapped.contains("cancel") -> SAnime.CANCELLED
            else -> SAnime.UNKNOWN
        }}
    }}

    override fun popularAnimeRequest(page: Int): Request = throw UnsupportedOperationException("Not used")
    override fun popularAnimeParse(response: Response): AnimesPage = throw UnsupportedOperationException("Not used")
    override fun latestUpdatesRequest(page: Int): Request = throw UnsupportedOperationException("Not used")
    override fun latestUpdatesParse(response: Response): AnimesPage = throw UnsupportedOperationException("Not used")
    override fun searchAnimeRequest(page: Int, query: String, filters: AnimeFilterList): Request = throw UnsupportedOperationException("Not used")
    override fun searchAnimeParse(response: Response): AnimesPage = throw UnsupportedOperationException("Not used")
    override fun animeDetailsParse(response: Response): SAnime = throw UnsupportedOperationException("Not used")
    override fun episodeListParse(response: Response): List<SEpisode> = throw UnsupportedOperationException("Not used")
    override fun videoListParse(response: Response): List<Video> = throw UnsupportedOperationException("Not used")
}}
"#,
    )
}

fn render_manga_source_kt(
    pkg: &str,
    class_name: &str,
    bp: &Blueprint,
    bp_json_lit: &str,
    filter_kt: &str,
    is_novel_apk: bool,
) -> String {
    let supports_latest = bp.feeds.latest.is_some();
    let name_lit = serde_json::to_string(&bp.meta.name).unwrap();
    let base_lit = serde_json::to_string(&bp.meta.base_url.trim_end_matches('/')).unwrap();
    let lang_lit = serde_json::to_string(&bp.meta.lang).unwrap();

    let page_list_body = if is_novel_apk {
        r#"        val novelCfg = blueprint.getJSONObject("content").getJSONObject("novel")
        val fullUrl = runtime.resolveUrl(chapter.url)
        val ctx = runtime.newContext(mapOf("url" to fullUrl))
        runtime.executePipeline(novelCfg.optJSONArray("chapterPipeline"), ctx)
        val text = runtime.cleanNovelChapter(ctx[novelCfg.optString("sourceVar", "page")], novelCfg)
        listOf(Page(0, fullUrl, text))"#
    } else {
        r#"        val mangaCfg = blueprint.getJSONObject("content").getJSONObject("manga")
        val fullUrl = runtime.resolveUrl(chapter.url)
        val ctx = runtime.newContext(mapOf("url" to fullUrl))
        runtime.executePipeline(mangaCfg.optJSONArray("pagePipeline"), ctx)
        val items = runtime.toItems(ctx[mangaCfg.optString("pagesVar", "pages")])
        val imgSpec = mangaCfg.getJSONObject("imageUrl")
        items.mapIndexedNotNull { idx, item ->
            val imgUrl = runtime.extractItemField(item, imgSpec, ctx)
            if (imgUrl.isEmpty()) null else Page(idx, fullUrl, imgUrl)
        }"#
    };

    let novel_method = if is_novel_apk {
        r#"
    /** Novel text hook for Tsundoku-compatible novel readers */
    @Suppress("unused")
    fun fetchPageText(page: Page): String {
        val fullUrl = runtime.resolveUrl(page.url)
        val novelCfg = blueprint.getJSONObject("content").getJSONObject("novel")
        val ctx = runtime.newContext(mapOf("url" to fullUrl))
        runtime.executePipeline(novelCfg.optJSONArray("chapterPipeline"), ctx)
        return runtime.cleanNovelChapter(ctx[novelCfg.optString("sourceVar", "page")], novelCfg)
    }"#
    } else {
        ""
    };

    format!(
        r#"package {pkg}

import eu.kanade.tachiyomi.source.CatalogueSource
import eu.kanade.tachiyomi.source.model.Filter
import eu.kanade.tachiyomi.source.model.FilterList
import eu.kanade.tachiyomi.source.model.MangasPage
import eu.kanade.tachiyomi.source.model.Page
import eu.kanade.tachiyomi.source.model.SChapter
import eu.kanade.tachiyomi.source.model.SManga
import eu.kanade.tachiyomi.source.online.HttpSource
import okhttp3.Headers
import okhttp3.Request
import okhttp3.Response
import org.json.JSONObject
import rx.Observable
import java.net.URLEncoder

class {class_name} : HttpSource(), CatalogueSource {{

    override val name: String = {name_lit}
    override val baseUrl: String = {base_lit}
    override val lang: String = {lang_lit}
    override val supportsLatest: Boolean = {supports_latest}

    private val blueprint: JSONObject by lazy {{ JSONObject({bp_json_lit}) }}
    private val runtime: BlueprintRuntime by lazy {{ BlueprintRuntime(client, blueprint) }}

    override fun headersBuilder(): Headers.Builder {{
        val builder = super.headersBuilder()
        val defaults = blueprint.optJSONObject("http")?.optJSONObject("defaultHeaders")
        if (defaults != null) {{
            val keys = defaults.keys()
            while (keys.hasNext()) {{
                val k = keys.next()
                builder[k] = defaults.optString(k, "")
            }}
        }}
        return builder
    }}

    override fun fetchPopularManga(page: Int): Observable<MangasPage> = Observable.fromCallable {{
        val feed = blueprint.getJSONObject("feeds").optJSONObject("popular")
            ?: blueprint.getJSONObject("feeds").getJSONObject("latest")
        runFeed(feed, page)
    }}

    override fun fetchLatestUpdates(page: Int): Observable<MangasPage> = Observable.fromCallable {{
        val feed = blueprint.getJSONObject("feeds").getJSONObject("latest")
        runFeed(feed, page)
    }}

    override fun fetchSearchManga(page: Int, query: String, filters: FilterList): Observable<MangasPage> =
        Observable.fromCallable {{
            val search = blueprint.getJSONObject("feeds").getJSONObject("search")
            val ctx = runtime.newContext(
                mapOf(
                    "query" to query,
                    "urlEncodedQuery" to URLEncoder.encode(query, "UTF-8"),
                ),
            )
            applyFilters(filters, ctx)
            runtime.injectPagination(ctx, search.optJSONObject("pagination"), page)
            runtime.executePipeline(search.optJSONArray("pipeline"), ctx)
            parseMangasPage(search, ctx)
        }}

    override fun fetchMangaDetails(manga: SManga): Observable<SManga> = Observable.fromCallable {{
        val details = blueprint.getJSONObject("details")
        val fullUrl = runtime.resolveUrl(manga.url)
        val ctx = runtime.newContext(mapOf("url" to fullUrl))
        runtime.executePipeline(details.optJSONArray("pipeline"), ctx)
        val src = ctx[details.optString("sourceVar", "page")]
        val fields = details.getJSONObject("fields")

        SManga.create().apply {{
            url = manga.url
            title = runtime.extractSourceField(src, fields.optJSONObject("title"), ctx).ifEmpty {{ manga.title }}
            thumbnail_url = runtime.extractSourceField(src, fields.optJSONObject("cover"), ctx).ifEmpty {{ manga.thumbnail_url }}
            description = runtime.extractSourceField(src, fields.optJSONObject("synopsis"), ctx)
            author = runtime.extractSourceField(src, fields.optJSONObject("author"), ctx)
            artist = runtime.extractSourceField(src, fields.optJSONObject("artist"), ctx)
            genre = runtime.extractSourceList(src, fields.optJSONObject("genres"), ctx).joinToString(", ")
            status = mapStatus(
                runtime.extractSourceField(src, fields.optJSONObject("status"), ctx),
                fields.optJSONObject("status")?.optJSONObject("statusMap"),
            )
            initialized = true
        }}
    }}

    override fun fetchChapterList(manga: SManga): Observable<List<SChapter>> = Observable.fromCallable {{
        val entries = blueprint.getJSONObject("entries")
        val fullUrl = runtime.resolveUrl(manga.url)
        val ctx = runtime.newContext(mapOf("url" to fullUrl))
        runtime.executePipeline(entries.optJSONArray("pipeline"), ctx)
        val items = runtime.toItems(ctx[entries.optString("itemsVar", "items")])
        val fields = entries.getJSONObject("fields")

        val list = items.mapIndexedNotNull {{ idx, item ->
            val oneIdx = idx + 1
            val chUrl = runtime.extractItemField(item, fields.optJSONObject("url"), ctx, oneIdx)
            if (chUrl.isEmpty()) return@mapIndexedNotNull null
            SChapter.create().apply {{
                url = chUrl
                name = runtime.extractItemField(item, fields.optJSONObject("name"), ctx, oneIdx)
                    .ifEmpty {{ "Chapter $oneIdx" }}
                val numStr = runtime.extractItemField(item, fields.optJSONObject("number"), ctx, oneIdx)
                chapter_number = numStr.toFloatOrNull() ?: oneIdx.toFloat()
                scanlator = runtime.extractItemField(item, fields.optJSONObject("scanlator"), ctx, oneIdx).ifEmpty {{ null }}
            }}
        }}
        if (entries.optBoolean("reverseOrder", false)) list.reversed() else list
    }}

    override fun fetchPageList(chapter: SChapter): Observable<List<Page>> = Observable.fromCallable {{
{page_list_body}
    }}
{novel_method}

    override fun getFilterList(): FilterList = {filter_kt}

    private fun runFeed(feed: JSONObject, page: Int): MangasPage {{
        val ctx = runtime.newContext()
        runtime.injectPagination(ctx, feed.optJSONObject("pagination"), page)
        runtime.executePipeline(feed.optJSONArray("pipeline"), ctx)
        return parseMangasPage(feed, ctx)
    }}

    private fun parseMangasPage(feed: JSONObject, ctx: Map<String, Any?>): MangasPage {{
        val items = runtime.toItems(ctx[feed.optString("itemsVar", "items")])
        val fields = feed.getJSONObject("fields")
        val list = items.mapIndexedNotNull {{ idx, item ->
            val oneIdx = idx + 1
            val u = runtime.extractItemField(item, fields.optJSONObject("url"), ctx, oneIdx)
            val t = runtime.extractItemField(item, fields.optJSONObject("title"), ctx, oneIdx)
            if (u.isEmpty() && t.isEmpty()) return@mapIndexedNotNull null
            SManga.create().apply {{
                url = u
                title = t
                thumbnail_url = runtime.extractItemField(item, fields.optJSONObject("cover"), ctx, oneIdx).ifEmpty {{ null }}
            }}
        }}
        val hasNext = runtime.checkHasNext(
            ctx,
            feed.optString("hasNextSelector", "").ifEmpty {{ null }},
            feed.optString("hasNextJsonPath", "").ifEmpty {{ null }},
        )
        return MangasPage(list, hasNext)
    }}

    private fun applyFilters(filters: FilterList, ctx: MutableMap<String, Any?>) {{
        for (f in filters) {{
            val key = f.name
            ctx["filter.$key"] = when (f) {{
                is Filter.Text -> f.state
                is Filter.CheckBox -> f.state.toString()
                is Filter.Select<*> -> f.values[f.state].toString()
                else -> ""
            }}
        }}
    }}

    private fun mapStatus(raw: String, customMap: JSONObject?): Int {{
        val trimmed = raw.trim()
        val mapped = customMap?.optString(trimmed, "").orEmpty().ifEmpty {{ trimmed.lowercase() }}
        return when {{
            mapped.contains("ongoing") || mapped.contains("publishing") -> SManga.ONGOING
            mapped.contains("completed") || mapped.contains("finished") -> SManga.COMPLETED
            mapped.contains("hiatus") -> SManga.ON_HIATUS
            mapped.contains("cancel") -> SManga.CANCELLED
            else -> SManga.UNKNOWN
        }}
    }}

    override fun popularMangaRequest(page: Int): Request = throw UnsupportedOperationException("Not used")
    override fun popularMangaParse(response: Response): MangasPage = throw UnsupportedOperationException("Not used")
    override fun latestUpdatesRequest(page: Int): Request = throw UnsupportedOperationException("Not used")
    override fun latestUpdatesParse(response: Response): MangasPage = throw UnsupportedOperationException("Not used")
    override fun searchMangaRequest(page: Int, query: String, filters: FilterList): Request = throw UnsupportedOperationException("Not used")
    override fun searchMangaParse(response: Response): MangasPage = throw UnsupportedOperationException("Not used")
    override fun mangaDetailsParse(response: Response): SManga = throw UnsupportedOperationException("Not used")
    override fun chapterListParse(response: Response): List<SChapter> = throw UnsupportedOperationException("Not used")
    override fun pageListParse(response: Response): List<Page> = throw UnsupportedOperationException("Not used")
    override fun imageUrlParse(response: Response): String = throw UnsupportedOperationException("Not used")
}}
"#,
    )
}

fn render_filter_list_kt(bp: &Blueprint, is_anime: bool) -> String {
    let list_cls = if is_anime { "AnimeFilterList" } else { "FilterList" };
    let base_cls = if is_anime { "AnimeFilter" } else { "Filter" };
    let Some(search) = &bp.feeds.search else {
        return format!("{list_cls}()");
    };
    if search.filters.is_empty() {
        return format!("{list_cls}()");
    }
    let mut items = Vec::new();
    for f in &search.filters {
        match f {
            SearchFilter::Header { name } => {
                items.push(format!("{base_cls}.Header({})", serde_json::to_string(name).unwrap()));
            }
            SearchFilter::Separator => {
                items.push(format!("{base_cls}.Separator()"));
            }
            SearchFilter::Text { name, .. } => {
                items.push(format!(
                    "object : {base_cls}.Text({}) {{}}",
                    serde_json::to_string(name).unwrap()
                ));
            }
            SearchFilter::CheckBox { name, default_value, .. } => {
                items.push(format!(
                    "object : {base_cls}.CheckBox({}, {}) {{}}",
                    serde_json::to_string(name).unwrap(),
                    default_value
                ));
            }
            SearchFilter::Select { name, options, default_index, .. } => {
                let vals: Vec<String> = options
                    .iter()
                    .map(|o| serde_json::to_string(&o.value).unwrap())
                    .collect();
                items.push(format!(
                    "object : {base_cls}.Select<String>({}, arrayOf({}), {}) {{}}",
                    serde_json::to_string(name).unwrap(),
                    vals.join(", "),
                    default_index
                ));
            }
            _ => {}
        }
    }
    format!("{list_cls}(\n        {}\n    )", items.join(",\n        "))
}

fn escape_kotlin_raw_string(raw: &str) -> String {
    // Kotlin triple-quoted strings cannot contain """ or unescaped $.
    let safe_dollars = raw.replace('$', "${'$'}");
    let safe_quotes = safe_dollars.replace("\"\"\"", "\"\"${'\"'}");
    format!("\"\"\"{safe_quotes}\"\"\"")
}
