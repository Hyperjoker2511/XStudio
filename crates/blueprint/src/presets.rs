use crate::schema::*;
use std::collections::BTreeMap;

pub fn example_anime_blueprint() -> Blueprint {
    let mut status_map = BTreeMap::new();
    status_map.insert("Ongoing".into(), SeriesStatus::Ongoing);
    status_map.insert("Completed".into(), SeriesStatus::Completed);

    let mut headers = BTreeMap::new();
    headers.insert("Referer".into(), "https://anime.example.com/".into());

    Blueprint {
        schema_version: CURRENT_SCHEMA_VERSION,
        meta: MetaConfig {
            id: "eu.kanade.tachiyomi.animeextension.en.exampleanime".into(),
            name: "Example Anime".into(),
            media_type: MediaType::Anime,
            target_formats: vec![TargetFormat::AniyomiApk],
            base_url: "https://anime.example.com".into(),
            lang: "en".into(),
            version_code: 1,
            nsfw: false,
            icon_path: None,
            description: Some("Example HTML + AJAX Anime Blueprint".into()),
        },
        http: HttpConfig::default(),
        feeds: FeedsConfig {
            popular: Some(FeedConfig {
                pipeline: vec![
                    PipelineStep::HttpRequest {
                        id: None,
                        method: HttpMethod::Get,
                        url: "{{baseUrl}}/popular?page={{page}}".into(),
                        query: BTreeMap::new(),
                        headers: BTreeMap::new(),
                        body: RequestBody::None,
                        save_as: "html".into(),
                    },
                    PipelineStep::ExtractHtml {
                        id: None,
                        source_var: "html".into(),
                        item_selector: Some("div.anime-card".into()),
                        fields: BTreeMap::new(),
                        single_field: None,
                        save_as: "items".into(),
                    },
                ],
                items_var: "items".into(),
                has_next_selector: Some("a.next-page".into()),
                has_next_json_path: None,
                pagination: PaginationConfig::Page { start: 1, step: 1 },
                fields: CardFields {
                    title: FieldSpec {
                        selector: Some("h3.title".into()),
                        transforms: vec![TransformOp::Trim],
                        ..Default::default()
                    },
                    url: FieldSpec {
                        selector: Some("a".into()),
                        attr: Some("href".into()),
                        transforms: vec![TransformOp::PrependBase],
                        ..Default::default()
                    },
                    cover: Some(FieldSpec {
                        selector: Some("img".into()),
                        attr: Some("data-src|src".into()),
                        transforms: vec![TransformOp::PrependBase],
                        ..Default::default()
                    }),
                },
            }),
            latest: Some(FeedConfig {
                pipeline: vec![
                    PipelineStep::HttpRequest {
                        id: None,
                        method: HttpMethod::Get,
                        url: "{{baseUrl}}/latest?page={{page}}".into(),
                        query: BTreeMap::new(),
                        headers: BTreeMap::new(),
                        body: RequestBody::None,
                        save_as: "html".into(),
                    },
                    PipelineStep::ExtractHtml {
                        id: None,
                        source_var: "html".into(),
                        item_selector: Some("div.anime-card".into()),
                        fields: BTreeMap::new(),
                        single_field: None,
                        save_as: "items".into(),
                    },
                ],
                items_var: "items".into(),
                has_next_selector: Some("a.next-page".into()),
                has_next_json_path: None,
                pagination: PaginationConfig::Page { start: 1, step: 1 },
                fields: CardFields {
                    title: FieldSpec {
                        selector: Some("h3.title".into()),
                        transforms: vec![TransformOp::Trim],
                        ..Default::default()
                    },
                    url: FieldSpec {
                        selector: Some("a".into()),
                        attr: Some("href".into()),
                        transforms: vec![TransformOp::PrependBase],
                        ..Default::default()
                    },
                    cover: Some(FieldSpec {
                        selector: Some("img".into()),
                        attr: Some("data-src|src".into()),
                        transforms: vec![TransformOp::PrependBase],
                        ..Default::default()
                    }),
                },
            }),
            search: Some(SearchConfig {
                pipeline: vec![
                    PipelineStep::HttpRequest {
                        id: None,
                        method: HttpMethod::Post,
                        url: "{{baseUrl}}/api/search".into(),
                        query: BTreeMap::new(),
                        headers: BTreeMap::new(),
                        body: RequestBody::Json {
                            value: serde_json::json!({ "q": "{{query}}", "page": "{{page}}" }),
                        },
                        save_as: "json".into(),
                    },
                    PipelineStep::ExtractJson {
                        id: None,
                        source_var: "json".into(),
                        items_path: Some("$.results[*]".into()),
                        fields: BTreeMap::new(),
                        single_path: None,
                        save_as: "items".into(),
                    },
                ],
                items_var: "items".into(),
                has_next_selector: None,
                has_next_json_path: Some("$.hasMore".into()),
                pagination: PaginationConfig::Page { start: 1, step: 1 },
                fields: CardFields {
                    title: FieldSpec {
                        json_path: Some("$.title".into()),
                        ..Default::default()
                    },
                    url: FieldSpec {
                        json_path: Some("$.slug".into()),
                        transforms: vec![TransformOp::Prepend {
                            prefix: "{{baseUrl}}/anime/".into(),
                        }],
                        ..Default::default()
                    },
                    cover: Some(FieldSpec {
                        json_path: Some("$.poster".into()),
                        transforms: vec![TransformOp::PrependBase],
                        ..Default::default()
                    }),
                },
                filters: vec![SearchFilter::Select {
                    id: "type".into(),
                    name: "Type".into(),
                    options: vec![
                        FilterOption { label: "All".into(), value: "".into() },
                        FilterOption { label: "TV".into(), value: "tv".into() },
                        FilterOption { label: "Movie".into(), value: "movie".into() },
                    ],
                    default_index: 0,
                }],
            }),
        },
        details: DetailsConfig {
            pipeline: vec![PipelineStep::HttpRequest {
                id: None,
                method: HttpMethod::Get,
                url: "{{url}}".into(),
                query: BTreeMap::new(),
                headers: BTreeMap::new(),
                body: RequestBody::None,
                save_as: "page".into(),
            }],
            source_var: "page".into(),
            fields: DetailsFields {
                title: FieldSpec {
                    selector: Some("h1.anime-title".into()),
                    transforms: vec![TransformOp::Trim],
                    ..Default::default()
                },
                cover: Some(FieldSpec {
                    selector: Some("img.poster".into()),
                    attr: Some("src".into()),
                    transforms: vec![TransformOp::PrependBase],
                    ..Default::default()
                }),
                synopsis: Some(FieldSpec {
                    selector: Some("div.synopsis p".into()),
                    all: true,
                    join_with: Some("\n\n".into()),
                    transforms: vec![TransformOp::Trim],
                    ..Default::default()
                }),
                genres: Some(FieldSpec {
                    selector: Some("div.genres a".into()),
                    all: true,
                    transforms: vec![TransformOp::Trim],
                    ..Default::default()
                }),
                status: Some(FieldSpec {
                    selector: Some("span.status".into()),
                    transforms: vec![TransformOp::Trim],
                    status_map,
                    ..Default::default()
                }),
                author: Some(FieldSpec {
                    selector: Some("span.studio".into()),
                    transforms: vec![TransformOp::Trim],
                    ..Default::default()
                }),
                artist: None,
            },
        },
        entries: EntriesConfig {
            kind: EntryKind::Episodes,
            pipeline: vec![
                PipelineStep::HttpRequest {
                    id: None,
                    method: HttpMethod::Get,
                    url: "{{url}}".into(),
                    query: BTreeMap::new(),
                    headers: BTreeMap::new(),
                    body: RequestBody::None,
                    save_as: "page".into(),
                },
                PipelineStep::ExtractHtml {
                    id: None,
                    source_var: "page".into(),
                    item_selector: Some("ul.episode-list li".into()),
                    fields: BTreeMap::new(),
                    single_field: None,
                    save_as: "items".into(),
                },
            ],
            items_var: "items".into(),
            reverse_order: true,
            fields: EntryFields {
                name: FieldSpec {
                    selector: Some("a".into()),
                    transforms: vec![TransformOp::Trim],
                    ..Default::default()
                },
                url: FieldSpec {
                    selector: Some("a".into()),
                    attr: Some("href".into()),
                    transforms: vec![TransformOp::PrependBase],
                    ..Default::default()
                },
                number: Some(FieldSpec {
                    selector: Some("a".into()),
                    attr: Some("data-ep".into()),
                    transforms: vec![TransformOp::ExtractNumber],
                    ..Default::default()
                }),
                date: Some(FieldSpec {
                    selector: Some("span.date".into()),
                    ..Default::default()
                }),
                scanlator: None,
                episode_type: None,
            },
        },
        content: ContentConfig {
            anime: Some(AnimeContentConfig {
                server_pipeline: vec![
                    PipelineStep::HttpRequest {
                        id: None,
                        method: HttpMethod::Get,
                        url: "{{url}}".into(),
                        query: BTreeMap::new(),
                        headers: BTreeMap::new(),
                        body: RequestBody::None,
                        save_as: "ep_page".into(),
                    },
                    PipelineStep::ExtractHtml {
                        id: None,
                        source_var: "ep_page".into(),
                        item_selector: Some("button.server-btn".into()),
                        fields: BTreeMap::new(),
                        single_field: None,
                        save_as: "servers".into(),
                    },
                ],
                servers_var: "servers".into(),
                server_fields: Some(ServerFields {
                    name: FieldSpec {
                        selector: Some("button.server-btn".into()),
                        transforms: vec![TransformOp::Trim],
                        ..Default::default()
                    },
                    url: FieldSpec {
                        selector: Some("button.server-btn".into()),
                        attr: Some("data-embed".into()),
                        transforms: vec![TransformOp::PrependBase],
                        ..Default::default()
                    },
                }),
                video_pipeline: vec![
                    PipelineStep::HttpRequest {
                        id: None,
                        method: HttpMethod::Get,
                        url: "{{serverUrl}}".into(),
                        query: BTreeMap::new(),
                        headers: headers.clone(),
                        body: RequestBody::None,
                        save_as: "embed_json".into(),
                    },
                    PipelineStep::ExtractJson {
                        id: None,
                        source_var: "embed_json".into(),
                        items_path: Some("$.sources[*]".into()),
                        fields: BTreeMap::new(),
                        single_path: None,
                        save_as: "videos".into(),
                    },
                    PipelineStep::ExtractJson {
                        id: None,
                        source_var: "embed_json".into(),
                        items_path: Some("$.tracks[*]".into()),
                        fields: BTreeMap::new(),
                        single_path: None,
                        save_as: "subtitles".into(),
                    },
                ],
                videos_var: "videos".into(),
                video_fields: VideoFields {
                    url: FieldSpec {
                        json_path: Some("$.url|$.file".into()),
                        ..Default::default()
                    },
                    quality: Some(FieldSpec {
                        json_path: Some("$.quality|$.label".into()),
                        ..Default::default()
                    }),
                    headers: None,
                },
                subtitles_var: Some("subtitles".into()),
                subtitle_fields: Some(SubtitleFields {
                    url: FieldSpec {
                        json_path: Some("$.file".into()),
                        ..Default::default()
                    },
                    lang: Some(FieldSpec {
                        json_path: Some("$.lang".into()),
                        ..Default::default()
                    }),
                    label: Some(FieldSpec {
                        json_path: Some("$.label".into()),
                        ..Default::default()
                    }),
                }),
                required_headers: headers,
                use_host_presets: true,
            }),
            manga: None,
            novel: None,
        },
        host_recipes: Vec::new(),
    }
}

pub fn example_manga_blueprint() -> Blueprint {
    let mut bp = example_anime_blueprint();
    bp.meta.id = "eu.kanade.tachiyomi.extension.en.examplemanga".into();
    bp.meta.name = "Example Manga".into();
    bp.meta.media_type = MediaType::Manga;
    bp.meta.target_formats = vec![TargetFormat::AniyomiApk, TargetFormat::MihonApk];
    bp.meta.base_url = "https://manga.example.com".into();
    bp.meta.description = Some("Example Manga Blueprint".into());
    bp.entries.kind = EntryKind::Chapters;
    bp.entries.fields.scanlator = Some(FieldSpec {
        selector: Some("span.group".into()),
        transforms: vec![TransformOp::Trim],
        ..Default::default()
    });
    bp.content = ContentConfig {
        anime: None,
        manga: Some(MangaContentConfig {
            page_pipeline: vec![
                PipelineStep::HttpRequest {
                    id: None,
                    method: HttpMethod::Get,
                    url: "{{url}}".into(),
                    query: BTreeMap::new(),
                    headers: BTreeMap::new(),
                    body: RequestBody::None,
                    save_as: "ch_page".into(),
                },
                PipelineStep::ExtractHtml {
                    id: None,
                    source_var: "ch_page".into(),
                    item_selector: Some("div.reader img.page".into()),
                    fields: BTreeMap::new(),
                    single_field: None,
                    save_as: "pages".into(),
                },
            ],
            pages_var: "pages".into(),
            image_url: FieldSpec {
                selector: Some("img".into()),
                attr: Some("data-src|src".into()),
                transforms: vec![TransformOp::PrependBase],
                ..Default::default()
            },
        }),
        novel: None,
    };
    bp
}

pub fn example_novel_blueprint() -> Blueprint {
    let mut bp = example_manga_blueprint();
    bp.meta.id = "org.aniyomistudio.novel.en.examplenovel".into();
    bp.meta.name = "Example Novel".into();
    bp.meta.media_type = MediaType::Novel;
    bp.meta.target_formats = vec![TargetFormat::LnReaderJs, TargetFormat::TsundokuNovelApk];
    bp.meta.base_url = "https://novel.example.com".into();
    bp.meta.description = Some("Example Novel Blueprint (LNReader JS + Novel APK)".into());
    bp.content = ContentConfig {
        anime: None,
        manga: None,
        novel: Some(NovelContentConfig {
            chapter_pipeline: vec![PipelineStep::HttpRequest {
                id: None,
                method: HttpMethod::Get,
                url: "{{url}}".into(),
                query: BTreeMap::new(),
                headers: BTreeMap::new(),
                body: RequestBody::None,
                save_as: "page".into(),
            }],
            source_var: "page".into(),
            content_selector: "#chapter-content".into(),
            json_content_path: None,
            remove_selectors: vec![".ads".into(), "script".into(), ".watermark".into()],
            keep_images: true,
            output_format: NovelOutputFormat::CleanHtml,
        }),
    };
    bp
}
