use crate::error::EngineError;
use crate::extract::{
    clean_novel_chapter, extract_field_from_html_doc, extract_field_from_json, parse_json_path,
    parse_selector,
};
use crate::hosts::HostPresetRegistry;
use crate::models::*;
use crate::pipeline::{context_to_items, execute_pipeline, extract_item_field, PipelineRuntime};
use crate::template::{ContextValue, EvalContext};
use crate::transport::{CookieEntry, HttpTransport, ReqwestTransport, WebViewProvider};
use aniyomi_blueprint::{
    Blueprint, CardFields, FeedConfig, FieldSpec, MediaType, PaginationConfig, SearchConfig,
    SeriesStatus,
};
use scraper::Html;
use serde_json::Value as JsonValue;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

pub struct BlueprintRunner {
    pub blueprint: Blueprint,
    transport: Arc<dyn HttpTransport>,
    webview: Option<Arc<dyn WebViewProvider>>,
    hosts: HostPresetRegistry,
}

impl BlueprintRunner {
    pub fn with_reqwest(blueprint: Blueprint, cookies: &[CookieEntry]) -> Result<Self, EngineError> {
        let transport = ReqwestTransport::new(
            blueprint.http.user_agent.clone(),
            blueprint.http.timeout_secs,
            blueprint.http.rate_limit_per_second,
            cookies,
        )?;
        let hosts = HostPresetRegistry::new(blueprint.host_recipes.clone());
        Ok(Self {
            blueprint,
            transport: Arc::new(transport),
            webview: None,
            hosts,
        })
    }

    pub fn with_transport(
        blueprint: Blueprint,
        transport: Arc<dyn HttpTransport>,
        webview: Option<Arc<dyn WebViewProvider>>,
    ) -> Self {
        let hosts = HostPresetRegistry::new(blueprint.host_recipes.clone());
        Self {
            blueprint,
            transport,
            webview,
            hosts,
        }
    }

    fn runtime(&self) -> PipelineRuntime<'_> {
        PipelineRuntime {
            base_url: &self.blueprint.meta.base_url,
            default_headers: &self.blueprint.http.default_headers,
            transport: self.transport.as_ref(),
            webview: self.webview.as_deref(),
            hosts: &self.hosts,
        }
    }

    pub async fn fetch_popular(&self, page: u32) -> Result<FeedPage, EngineError> {
        let feed = self
            .blueprint
            .feeds
            .popular
            .as_ref()
            .ok_or_else(|| EngineError::Unsupported("Popular feed is not configured".into()))?;
        self.run_feed(feed, page).await
    }

    pub async fn fetch_latest(&self, page: u32) -> Result<FeedPage, EngineError> {
        let feed = self
            .blueprint
            .feeds
            .latest
            .as_ref()
            .ok_or_else(|| EngineError::Unsupported("Latest feed is not configured".into()))?;
        self.run_feed(feed, page).await
    }

    pub async fn search(
        &self,
        query: &str,
        page: u32,
        filter_values: &BTreeMap<String, String>,
    ) -> Result<FeedPage, EngineError> {
        let search = self
            .blueprint
            .feeds
            .search
            .as_ref()
            .ok_or_else(|| EngineError::Unsupported("Search is not configured".into()))?;
        self.run_search(search, query, page, filter_values).await
    }

    async fn run_feed(&self, feed: &FeedConfig, page: u32) -> Result<FeedPage, EngineError> {
        let mut ctx = EvalContext::new(&self.blueprint.meta.base_url);
        inject_pagination(&mut ctx, &feed.pagination, page);
        execute_pipeline(&feed.pipeline, &mut ctx, &self.runtime()).await?;
        parse_feed_output(
            &ctx,
            &feed.items_var,
            &feed.fields,
            feed.has_next_selector.as_deref(),
            feed.has_next_json_path.as_deref(),
            &self.blueprint.meta.base_url,
        )
    }

    async fn run_search(
        &self,
        search: &SearchConfig,
        query: &str,
        page: u32,
        filter_values: &BTreeMap<String, String>,
    ) -> Result<FeedPage, EngineError> {
        let mut ctx = EvalContext::new(&self.blueprint.meta.base_url);
        ctx.set_text("query", query);
        ctx.set_text("urlEncodedQuery", urlencoding::encode(query).into_owned());
        for (k, v) in filter_values {
            ctx.set_text(format!("filter.{k}"), v);
            ctx.set_text(k, v);
        }
        inject_pagination(&mut ctx, &search.pagination, page);
        execute_pipeline(&search.pipeline, &mut ctx, &self.runtime()).await?;
        parse_feed_output(
            &ctx,
            &search.items_var,
            &search.fields,
            search.has_next_selector.as_deref(),
            search.has_next_json_path.as_deref(),
            &self.blueprint.meta.base_url,
        )
    }

    pub async fn fetch_details(&self, entry_url: &str) -> Result<MediaDetails, EngineError> {
        let mut ctx = EvalContext::new(&self.blueprint.meta.base_url);
        ctx.set_text("url", entry_url);
        execute_pipeline(&self.blueprint.details.pipeline, &mut ctx, &self.runtime()).await?;

        let source_val = ctx.get(&self.blueprint.details.source_var)?;
        let fields = &self.blueprint.details.fields;
        let base = &self.blueprint.meta.base_url;

        let title = extract_from_context_value(source_val, &fields.title, base, &ctx)?.into_string();
        let cover = match &fields.cover {
            Some(spec) => non_empty(extract_from_context_value(source_val, spec, base, &ctx)?.into_string()),
            None => None,
        };
        let synopsis = match &fields.synopsis {
            Some(spec) => non_empty(extract_from_context_value(source_val, spec, base, &ctx)?.into_string()),
            None => None,
        };
        let genres = match &fields.genres {
            Some(spec) => extract_from_context_value(source_val, spec, base, &ctx)?.into_vec(),
            None => Vec::new(),
        };
        let author = match &fields.author {
            Some(spec) => non_empty(extract_from_context_value(source_val, spec, base, &ctx)?.into_string()),
            None => None,
        };
        let artist = match &fields.artist {
            Some(spec) => non_empty(extract_from_context_value(source_val, spec, base, &ctx)?.into_string()),
            None => None,
        };
        let status = match &fields.status {
            Some(spec) => {
                let raw = extract_from_context_value(source_val, spec, base, &ctx)?.into_string();
                map_status(&raw, &spec.status_map)
            }
            None => SeriesStatus::Unknown,
        };

        Ok(MediaDetails {
            title,
            url: entry_url.to_string(),
            cover,
            synopsis,
            genres,
            status,
            author,
            artist,
        })
    }

    pub async fn fetch_entries(&self, series_url: &str) -> Result<Vec<MediaEntry>, EngineError> {
        let mut ctx = EvalContext::new(&self.blueprint.meta.base_url);
        ctx.set_text("url", series_url);
        execute_pipeline(&self.blueprint.entries.pipeline, &mut ctx, &self.runtime()).await?;

        let raw_val = ctx.get(&self.blueprint.entries.items_var)?;
        let items = context_to_items(raw_val)?;
        let base = &self.blueprint.meta.base_url;
        let fields = &self.blueprint.entries.fields;

        let mut out = Vec::with_capacity(items.len());
        for (idx, item) in items.iter().enumerate() {
            let one_idx = Some(idx + 1);
            let name = crate::pipeline::extract_item_field_at(item, &fields.name, base, &ctx, one_idx)?;
            let url = crate::pipeline::extract_item_field_at(item, &fields.url, base, &ctx, one_idx)?;
            let number = match &fields.number {
                Some(spec) => crate::pipeline::extract_item_field_at(item, spec, base, &ctx, one_idx)?.parse::<f64>().ok(),
                None => None,
            };
            let date = match &fields.date {
                Some(spec) => non_empty(crate::pipeline::extract_item_field_at(item, spec, base, &ctx, one_idx)?),
                None => None,
            };
            let scanlator = match &fields.scanlator {
                Some(spec) => non_empty(crate::pipeline::extract_item_field_at(item, spec, base, &ctx, one_idx)?),
                None => None,
            };
            let episode_type = match &fields.episode_type {
                Some(spec) => non_empty(crate::pipeline::extract_item_field_at(item, spec, base, &ctx, one_idx)?),
                None => None,
            };
            out.push(MediaEntry {
                name,
                url,
                number,
                date,
                scanlator,
                episode_type,
            });
        }

        if self.blueprint.entries.reverse_order {
            out.reverse();
        }
        Ok(out)
    }

    pub async fn fetch_anime_servers(
        &self,
        episode_url: &str,
    ) -> Result<Vec<ServerEntry>, EngineError> {
        let anime = self
            .blueprint
            .content
            .anime
            .as_ref()
            .ok_or_else(|| EngineError::Unsupported("content.anime is not configured".into()))?;

        if anime.server_pipeline.is_empty() {
            return Ok(vec![ServerEntry {
                name: "Default".into(),
                url: episode_url.to_string(),
            }]);
        }

        let mut ctx = EvalContext::new(&self.blueprint.meta.base_url);
        ctx.set_text("url", episode_url);
        execute_pipeline(&anime.server_pipeline, &mut ctx, &self.runtime()).await?;

        let raw_val = ctx.get(&anime.servers_var)?;
        let items = context_to_items(raw_val)?;
        let sf = anime
            .server_fields
            .as_ref()
            .ok_or_else(|| EngineError::Validation("serverFields missing".into()))?;
        let base = &self.blueprint.meta.base_url;

        let mut out = Vec::with_capacity(items.len());
        for item in items {
            let name = extract_item_field(&item, &sf.name, base, &ctx)?;
            let url = extract_item_field(&item, &sf.url, base, &ctx)?;
            out.push(ServerEntry { name, url });
        }
        Ok(out)
    }

    pub async fn fetch_anime_videos(
        &self,
        episode_url: &str,
        server: Option<&ServerEntry>,
    ) -> Result<Vec<VideoSource>, EngineError> {
        let anime = self
            .blueprint
            .content
            .anime
            .as_ref()
            .ok_or_else(|| EngineError::Unsupported("content.anime is not configured".into()))?;

        let mut ctx = EvalContext::new(&self.blueprint.meta.base_url);
        ctx.set_text("url", episode_url);
        if let Some(srv) = server {
            ctx.set_text("serverName", &srv.name);
            ctx.set_text("serverUrl", &srv.url);
        } else {
            ctx.set_text("serverName", "Default");
            ctx.set_text("serverUrl", episode_url);
        }

        execute_pipeline(&anime.video_pipeline, &mut ctx, &self.runtime()).await?;

        let base = &self.blueprint.meta.base_url;
        let subtitles = if let (Some(sub_var), Some(sub_fields)) =
            (&anime.subtitles_var, &anime.subtitle_fields)
        {
            if let Ok(sub_val) = ctx.get(sub_var) {
                let sub_items = context_to_items(sub_val)?;
                let mut tracks = Vec::with_capacity(sub_items.len());
                for sitem in sub_items {
                    let url = extract_item_field(&sitem, &sub_fields.url, base, &ctx)?;
                    if url.is_empty() {
                        continue;
                    }
                    let lang = match &sub_fields.lang {
                        Some(spec) => {
                            let l = extract_item_field(&sitem, spec, base, &ctx)?;
                            if l.is_empty() { "en".into() } else { l }
                        }
                        None => "en".into(),
                    };
                    let label = match &sub_fields.label {
                        Some(spec) => non_empty(extract_item_field(&sitem, spec, base, &ctx)?),
                        None => None,
                    };
                    tracks.push(SubtitleTrack { url, lang, label });
                }
                tracks
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        let raw_videos = ctx.get(&anime.videos_var)?;
        let video_items = context_to_items(raw_videos)?;
        let mut out = Vec::with_capacity(video_items.len());
        for item in video_items {
            let url = extract_item_field(&item, &anime.video_fields.url, base, &ctx)?;
            if url.is_empty() {
                continue;
            }
            let quality = match &anime.video_fields.quality {
                Some(spec) => {
                    let q = extract_item_field(&item, spec, base, &ctx)?;
                    if q.is_empty() { "Default".into() } else { q }
                }
                None => server.map(|s| s.name.clone()).unwrap_or_else(|| "Default".into()),
            };
            let mut headers = anime.required_headers.clone();
            if let Some(hspec) = &anime.video_fields.headers {
                let raw_h = extract_item_field(&item, hspec, base, &ctx)?;
                if let Ok(parsed) = serde_json::from_str::<BTreeMap<String, String>>(&raw_h) {
                    headers.extend(parsed);
                }
            }
            out.push(VideoSource {
                url,
                quality,
                headers,
                subtitles: subtitles.clone(),
            });
        }
        Ok(out)
    }

    pub async fn fetch_manga_pages(&self, chapter_url: &str) -> Result<Vec<MangaPage>, EngineError> {
        let manga = self
            .blueprint
            .content
            .manga
            .as_ref()
            .ok_or_else(|| EngineError::Unsupported("content.manga is not configured".into()))?;

        let mut ctx = EvalContext::new(&self.blueprint.meta.base_url);
        ctx.set_text("url", chapter_url);
        execute_pipeline(&manga.page_pipeline, &mut ctx, &self.runtime()).await?;

        let raw = ctx.get(&manga.pages_var)?;
        let items = context_to_items(raw)?;
        let base = &self.blueprint.meta.base_url;

        let mut pages = Vec::with_capacity(items.len());
        for (idx, item) in items.into_iter().enumerate() {
            let image_url = extract_item_field(&item, &manga.image_url, base, &ctx)?;
            if !image_url.is_empty() {
                pages.push(MangaPage { index: idx, image_url });
            }
        }
        Ok(pages)
    }

    pub async fn fetch_novel_chapter(
        &self,
        chapter_url: &str,
    ) -> Result<NovelChapterContent, EngineError> {
        let novel = self
            .blueprint
            .content
            .novel
            .as_ref()
            .ok_or_else(|| EngineError::Unsupported("content.novel is not configured".into()))?;

        let mut ctx = EvalContext::new(&self.blueprint.meta.base_url);
        ctx.set_text("url", chapter_url);
        execute_pipeline(&novel.chapter_pipeline, &mut ctx, &self.runtime()).await?;

        let source_val = ctx.get(&novel.source_var)?;
        let html_input = if let Some(jp_str) = &novel.json_content_path {
            let json = source_val.as_json()?;
            let jp = parse_json_path(jp_str)?;
            let found = jp
                .query(&json)
                .all()
                .into_iter()
                .next()
                .and_then(|v| v.as_str().map(str::to_string))
                .ok_or_else(|| {
                    EngineError::Extraction(format!("jsonContentPath '{jp_str}' yielded no string"))
                })?;
            // Wrap fragment if no matching root selector is needed
            if novel.content_selector.trim().is_empty() {
                format!("<div id=\"__novel_root__\">{found}</div>")
            } else {
                found
            }
        } else {
            source_val.as_text()
        };

        let selector = if novel.content_selector.trim().is_empty() {
            "#__novel_root__"
        } else {
            novel.content_selector.as_str()
        };

        clean_novel_chapter(
            &html_input,
            selector,
            &novel.remove_selectors,
            novel.keep_images,
            novel.output_format,
            &self.blueprint.meta.base_url,
        )
    }

    /// Runs a full end-to-end verification across Feeds -> Details -> Entries -> Content.
    pub async fn health_check(&self, search_query: &str) -> HealthReport {
        let mut steps = Vec::new();
        let mut first_entry_url: Option<String> = None;

        // 1. Validate blueprint
        let t0 = Instant::now();
        let val = self.blueprint.validate();
        let val_warnings: Vec<String> = val
            .issues
            .iter()
            .filter(|i| i.severity == aniyomi_blueprint::Severity::Warning)
            .map(|i| format!("{}: {}", i.path, i.message))
            .collect();
        let val_errors: Vec<String> = val
            .issues
            .iter()
            .filter(|i| i.severity == aniyomi_blueprint::Severity::Error)
            .map(|i| format!("{}: {}", i.path, i.message))
            .collect();
        steps.push(CheckStepResult {
            step: "validate".into(),
            ok: val.valid,
            duration_ms: t0.elapsed().as_millis() as u64,
            summary: if val.valid {
                "Blueprint schema valid".into()
            } else {
                "Blueprint validation failed".into()
            },
            warnings: val_warnings,
            error: if val_errors.is_empty() {
                None
            } else {
                Some(val_errors.join("; "))
            },
        });

        // 2. Popular
        if self.blueprint.feeds.popular.is_some() {
            let t = Instant::now();
            match self.fetch_popular(1).await {
                Ok(page) => {
                    let mut warnings = Vec::new();
                    if page.items.is_empty() {
                        warnings.push("Popular feed returned 0 items".into());
                    } else if first_entry_url.is_none() {
                        first_entry_url = Some(page.items[0].url.clone());
                    }
                    steps.push(CheckStepResult {
                        step: "popular(1)".into(),
                        ok: !page.items.is_empty(),
                        duration_ms: t.elapsed().as_millis() as u64,
                        summary: format!("{} items, hasNext={}", page.items.len(), page.has_next_page),
                        warnings,
                        error: None,
                    });
                }
                Err(e) => steps.push(CheckStepResult {
                    step: "popular(1)".into(),
                    ok: false,
                    duration_ms: t.elapsed().as_millis() as u64,
                    summary: "Failed".into(),
                    warnings: Vec::new(),
                    error: Some(e.to_string()),
                }),
            }
        }

        // 3. Latest
        if self.blueprint.feeds.latest.is_some() {
            let t = Instant::now();
            match self.fetch_latest(1).await {
                Ok(page) => {
                    let mut warnings = Vec::new();
                    if page.items.is_empty() {
                        warnings.push("Latest feed returned 0 items".into());
                    } else if first_entry_url.is_none() {
                        first_entry_url = Some(page.items[0].url.clone());
                    }
                    steps.push(CheckStepResult {
                        step: "latest(1)".into(),
                        ok: !page.items.is_empty(),
                        duration_ms: t.elapsed().as_millis() as u64,
                        summary: format!("{} items, hasNext={}", page.items.len(), page.has_next_page),
                        warnings,
                        error: None,
                    });
                }
                Err(e) => steps.push(CheckStepResult {
                    step: "latest(1)".into(),
                    ok: false,
                    duration_ms: t.elapsed().as_millis() as u64,
                    summary: "Failed".into(),
                    warnings: Vec::new(),
                    error: Some(e.to_string()),
                }),
            }
        }

        // 4. Search
        if self.blueprint.feeds.search.is_some() {
            let t = Instant::now();
            match self.search(search_query, 1, &BTreeMap::new()).await {
                Ok(page) => {
                    let mut warnings = Vec::new();
                    if page.items.is_empty() {
                        warnings.push(format!("Search('{search_query}') returned 0 items"));
                    } else if first_entry_url.is_none() {
                        first_entry_url = Some(page.items[0].url.clone());
                    }
                    steps.push(CheckStepResult {
                        step: format!("search('{search_query}')"),
                        ok: !page.items.is_empty(),
                        duration_ms: t.elapsed().as_millis() as u64,
                        summary: format!("{} items, hasNext={}", page.items.len(), page.has_next_page),
                        warnings,
                        error: None,
                    });
                }
                Err(e) => steps.push(CheckStepResult {
                    step: format!("search('{search_query}')"),
                    ok: false,
                    duration_ms: t.elapsed().as_millis() as u64,
                    summary: "Failed".into(),
                    warnings: Vec::new(),
                    error: Some(e.to_string()),
                }),
            }
        }

        // 5. Details & Entries
        let mut first_content_url: Option<String> = None;
        if let Some(series_url) = &first_entry_url {
            let td = Instant::now();
            match self.fetch_details(series_url).await {
                Ok(det) => {
                    let mut warnings = Vec::new();
                    if det.synopsis.as_deref().unwrap_or("").is_empty() {
                        warnings.push("Synopsis is empty".into());
                    }
                    if det.cover.as_deref().unwrap_or("").is_empty() {
                        warnings.push("Cover URL is empty".into());
                    }
                    steps.push(CheckStepResult {
                        step: "details".into(),
                        ok: !det.title.is_empty(),
                        duration_ms: td.elapsed().as_millis() as u64,
                        summary: format!(
                            "title='{}', genres={}, status={:?}",
                            det.title,
                            det.genres.len(),
                            det.status
                        ),
                        warnings,
                        error: None,
                    });
                }
                Err(e) => steps.push(CheckStepResult {
                    step: "details".into(),
                    ok: false,
                    duration_ms: td.elapsed().as_millis() as u64,
                    summary: "Failed".into(),
                    warnings: Vec::new(),
                    error: Some(e.to_string()),
                }),
            }

            let te = Instant::now();
            match self.fetch_entries(series_url).await {
                Ok(entries) => {
                    let mut warnings = Vec::new();
                    if entries.is_empty() {
                        warnings.push("No episodes/chapters found".into());
                    } else {
                        first_content_url = Some(entries[0].url.clone());
                    }
                    steps.push(CheckStepResult {
                        step: "entries".into(),
                        ok: !entries.is_empty(),
                        duration_ms: te.elapsed().as_millis() as u64,
                        summary: format!("{} entries", entries.len()),
                        warnings,
                        error: None,
                    });
                }
                Err(e) => steps.push(CheckStepResult {
                    step: "entries".into(),
                    ok: false,
                    duration_ms: te.elapsed().as_millis() as u64,
                    summary: "Failed".into(),
                    warnings: Vec::new(),
                    error: Some(e.to_string()),
                }),
            }
        }

        // 6. Content (Anime videos+subs / Manga pages / Novel text)
        if let Some(target_url) = &first_content_url {
            let tc = Instant::now();
            match self.blueprint.meta.media_type {
                MediaType::Anime => match self.fetch_anime_servers(target_url).await {
                    Ok(servers) => {
                        let srv = servers.iter().find(|s| !s.url.trim().is_empty());
                        match self.fetch_anime_videos(target_url, srv).await {
                            Ok(videos) => {
                                let subs_count: usize =
                                    videos.iter().map(|v| v.subtitles.len()).sum();
                                steps.push(CheckStepResult {
                                    step: "anime_content".into(),
                                    ok: !videos.is_empty(),
                                    duration_ms: tc.elapsed().as_millis() as u64,
                                    summary: format!(
                                        "{} servers, {} videos, {} subtitle tracks",
                                        servers.len(),
                                        videos.len(),
                                        subs_count
                                    ),
                                    warnings: Vec::new(),
                                    error: None,
                                });
                            }
                            Err(e) => steps.push(CheckStepResult {
                                step: "anime_content".into(),
                                ok: false,
                                duration_ms: tc.elapsed().as_millis() as u64,
                                summary: format!("{} servers found, video resolve failed", servers.len()),
                                warnings: Vec::new(),
                                error: Some(e.to_string()),
                            }),
                        }
                    }
                    Err(e) => steps.push(CheckStepResult {
                        step: "anime_content".into(),
                        ok: false,
                        duration_ms: tc.elapsed().as_millis() as u64,
                        summary: "Server fetch failed".into(),
                        warnings: Vec::new(),
                        error: Some(e.to_string()),
                    }),
                },
                MediaType::Manga => match self.fetch_manga_pages(target_url).await {
                    Ok(pages) => steps.push(CheckStepResult {
                        step: "manga_pages".into(),
                        ok: !pages.is_empty(),
                        duration_ms: tc.elapsed().as_millis() as u64,
                        summary: format!("{} pages", pages.len()),
                        warnings: Vec::new(),
                        error: None,
                    }),
                    Err(e) => steps.push(CheckStepResult {
                        step: "manga_pages".into(),
                        ok: false,
                        duration_ms: tc.elapsed().as_millis() as u64,
                        summary: "Failed".into(),
                        warnings: Vec::new(),
                        error: Some(e.to_string()),
                    }),
                },
                MediaType::Novel => match self.fetch_novel_chapter(target_url).await {
                    Ok(chap) => steps.push(CheckStepResult {
                        step: "novel_chapter".into(),
                        ok: !chap.text.trim().is_empty(),
                        duration_ms: tc.elapsed().as_millis() as u64,
                        summary: format!("{} chars text, {} chars html", chap.text.len(), chap.html.len()),
                        warnings: Vec::new(),
                        error: None,
                    }),
                    Err(e) => steps.push(CheckStepResult {
                        step: "novel_chapter".into(),
                        ok: false,
                        duration_ms: tc.elapsed().as_millis() as u64,
                        summary: "Failed".into(),
                        warnings: Vec::new(),
                        error: Some(e.to_string()),
                    }),
                },
            }
        }

        let passed = steps.iter().all(|s| s.ok);
        HealthReport {
            blueprint_name: self.blueprint.meta.name.clone(),
            passed,
            steps,
        }
    }
}

fn inject_pagination(ctx: &mut EvalContext, pag: &PaginationConfig, page: u32) {
    match pag {
        PaginationConfig::Page { start, step } => {
            let val = start + ((page.saturating_sub(1) as i64) * step);
            ctx.set_text("page", val.to_string());
        }
        PaginationConfig::Offset { start, limit } => {
            let offset = start + ((page.saturating_sub(1) as i64) * limit);
            ctx.set_text("page", page.to_string());
            ctx.set_text("offset", offset.to_string());
            ctx.set_text("limit", limit.to_string());
        }
        PaginationConfig::Cursor { cursor_var } => {
            ctx.set_text("page", page.to_string());
            if !ctx.vars.contains_key(cursor_var) {
                ctx.set_text(cursor_var, "");
            }
        }
        PaginationConfig::None => {
            ctx.set_text("page", page.to_string());
        }
    }
}

fn parse_feed_output(
    ctx: &EvalContext,
    items_var: &str,
    fields: &CardFields,
    has_next_selector: Option<&str>,
    has_next_json_path: Option<&str>,
    base_url: &str,
) -> Result<FeedPage, EngineError> {
    let raw = ctx.get(items_var)?;
    let items = context_to_items(raw)?;
    let mut cards = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        let one_idx = Some(idx + 1);
        let title = crate::pipeline::extract_item_field_at(item, &fields.title, base_url, ctx, one_idx)?;
        let url = crate::pipeline::extract_item_field_at(item, &fields.url, base_url, ctx, one_idx)?;
        let cover = match &fields.cover {
            Some(spec) => non_empty(crate::pipeline::extract_item_field_at(item, spec, base_url, ctx, one_idx)?),
            None => None,
        };
        if !title.is_empty() || !url.is_empty() {
            cards.push(MediaCard { title, url, cover });
        }
    }

    let has_next_page = check_has_next(ctx, has_next_selector, has_next_json_path);
    Ok(FeedPage {
        items: cards,
        has_next_page,
    })
}

fn check_has_next(
    ctx: &EvalContext,
    has_next_selector: Option<&str>,
    has_next_json_path: Option<&str>,
) -> bool {
    if let Some(sel_str) = has_next_selector {
        if let Ok(sel) = parse_selector(sel_str) {
            for val in ctx.vars.values() {
                if let ContextValue::Text(html) = val {
                    let doc = Html::parse_document(html);
                    if doc.select(&sel).next().is_some() {
                        return true;
                    }
                }
            }
        }
    }
    if let Some(jp_str) = has_next_json_path {
        if let Ok(jp) = parse_json_path(jp_str) {
            for val in ctx.vars.values() {
                if let ContextValue::Json(json) = val {
                    if let Some(node) = jp.query(json).all().into_iter().next() {
                        return match node {
                            JsonValue::Bool(b) => *b,
                            JsonValue::Null => false,
                            JsonValue::String(s) => !s.is_empty(),
                            JsonValue::Number(n) => n.as_i64().unwrap_or(0) > 0,
                            JsonValue::Array(a) => !a.is_empty(),
                            JsonValue::Object(o) => !o.is_empty(),
                        };
                    }
                }
            }
        }
    }
    false
}

fn extract_from_context_value(
    val: &ContextValue,
    spec: &FieldSpec,
    base_url: &str,
    ctx: &EvalContext,
) -> Result<crate::extract::ExtractedValue, EngineError> {
    match val {
        ContextValue::Text(html) => extract_field_from_html_doc(html, spec, base_url, ctx),
        ContextValue::Json(json) => extract_field_from_json(json, spec, base_url, ctx),
        ContextValue::HtmlItems(items) => {
            let joined = items.join("\n");
            extract_field_from_html_doc(&joined, spec, base_url, ctx)
        }
        ContextValue::JsonItems(items) => {
            let arr = JsonValue::Array(items.clone());
            extract_field_from_json(&arr, spec, base_url, ctx)
        }
    }
}

fn map_status(raw: &str, custom_map: &BTreeMap<String, SeriesStatus>) -> SeriesStatus {
    let trimmed = raw.trim();
    if let Some(mapped) = custom_map.get(trimmed) {
        return *mapped;
    }
    let lower = trimmed.to_lowercase();
    for (k, v) in custom_map {
        if k.to_lowercase() == lower {
            return *v;
        }
    }
    if lower.contains("ongoing") || lower.contains("airing") || lower.contains("publishing") {
        SeriesStatus::Ongoing
    } else if lower.contains("completed") || lower.contains("finished") {
        SeriesStatus::Completed
    } else if lower.contains("hiatus") {
        SeriesStatus::OnHiatus
    } else if lower.contains("cancel") || lower.contains("dropped") {
        SeriesStatus::Cancelled
    } else {
        SeriesStatus::Unknown
    }
}

fn non_empty(s: String) -> Option<String> {
    if s.trim().is_empty() {
        None
    } else {
        Some(s)
    }
}
