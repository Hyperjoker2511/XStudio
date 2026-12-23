use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const CURRENT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Blueprint {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub meta: MetaConfig,
    #[serde(default)]
    pub http: HttpConfig,
    pub feeds: FeedsConfig,
    pub details: DetailsConfig,
    pub entries: EntriesConfig,
    #[serde(default)]
    pub content: ContentConfig,
    #[serde(default)]
    pub host_recipes: Vec<HostRecipe>,
}

fn default_schema_version() -> u32 {
    CURRENT_SCHEMA_VERSION
}

impl Blueprint {
    pub fn from_json_str(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(raw)
    }

    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MetaConfig {
    /// Android package / extension identifier, e.g. "eu.kanade.tachiyomi.animeextension.en.example"
    pub id: String,
    pub name: String,
    pub media_type: MediaType,
    #[serde(default)]
    pub target_formats: Vec<TargetFormat>,
    pub base_url: String,
    #[serde(default = "default_lang")]
    pub lang: String,
    #[serde(default = "default_version_code")]
    pub version_code: u32,
    #[serde(default)]
    pub nsfw: bool,
    #[serde(default)]
    pub icon_path: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

fn default_lang() -> String {
    "en".to_string()
}

fn default_version_code() -> u32 {
    1
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MediaType {
    Anime,
    Manga,
    Novel,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TargetFormat {
    AniyomiApk,
    MihonApk,
    LnReaderJs,
    TsundokuNovelApk,
    IReaderNovelApk,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HttpConfig {
    #[serde(default)]
    pub default_headers: BTreeMap<String, String>,
    #[serde(default)]
    pub user_agent: Option<String>,
    #[serde(default = "default_rate_limit")]
    pub rate_limit_per_second: f64,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    #[serde(default = "default_true")]
    pub use_webview_session: bool,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            default_headers: BTreeMap::new(),
            user_agent: None,
            rate_limit_per_second: default_rate_limit(),
            timeout_secs: default_timeout_secs(),
            use_webview_session: true,
        }
    }
}

fn default_rate_limit() -> f64 {
    2.0
}

fn default_timeout_secs() -> u64 {
    30
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FeedsConfig {
    #[serde(default)]
    pub popular: Option<FeedConfig>,
    #[serde(default)]
    pub latest: Option<FeedConfig>,
    #[serde(default)]
    pub search: Option<SearchConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FeedConfig {
    pub pipeline: Vec<PipelineStep>,
    /// Variable containing the extracted array of cards (default: "items")
    #[serde(default = "default_items_var")]
    pub items_var: String,
    #[serde(default)]
    pub has_next_selector: Option<String>,
    #[serde(default)]
    pub has_next_json_path: Option<String>,
    #[serde(default)]
    pub pagination: PaginationConfig,
    pub fields: CardFields,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SearchConfig {
    pub pipeline: Vec<PipelineStep>,
    #[serde(default = "default_items_var")]
    pub items_var: String,
    #[serde(default)]
    pub has_next_selector: Option<String>,
    #[serde(default)]
    pub has_next_json_path: Option<String>,
    #[serde(default)]
    pub pagination: PaginationConfig,
    pub fields: CardFields,
    #[serde(default)]
    pub filters: Vec<SearchFilter>,
}

fn default_items_var() -> String {
    "items".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum PaginationConfig {
    Page {
        #[serde(default = "default_one")]
        start: i64,
        #[serde(default = "default_one")]
        step: i64,
    },
    Offset {
        #[serde(default)]
        start: i64,
        #[serde(default = "default_twenty")]
        limit: i64,
    },
    Cursor {
        cursor_var: String,
    },
    None,
}

impl Default for PaginationConfig {
    fn default() -> Self {
        Self::Page { start: 1, step: 1 }
    }
}

fn default_one() -> i64 {
    1
}

fn default_twenty() -> i64 {
    20
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum SearchFilter {
    Header { name: String },
    Separator,
    Text {
        id: String,
        name: String,
        #[serde(default)]
        default_value: String,
    },
    CheckBox {
        id: String,
        name: String,
        #[serde(default)]
        default_value: bool,
    },
    TriState {
        id: String,
        name: String,
        #[serde(default)]
        include_value: String,
        #[serde(default)]
        exclude_value: String,
    },
    Select {
        id: String,
        name: String,
        options: Vec<FilterOption>,
        #[serde(default)]
        default_index: usize,
    },
    Sort {
        id: String,
        name: String,
        options: Vec<FilterOption>,
        #[serde(default)]
        default_index: usize,
        #[serde(default = "default_true")]
        default_ascending: bool,
    },
    Group {
        id: String,
        name: String,
        filters: Vec<SearchFilter>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FilterOption {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CardFields {
    pub title: FieldSpec,
    pub url: FieldSpec,
    #[serde(default)]
    pub cover: Option<FieldSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DetailsConfig {
    pub pipeline: Vec<PipelineStep>,
    /// Variable containing HTML string or JSON object for field extraction (default: "page")
    #[serde(default = "default_page_var")]
    pub source_var: String,
    pub fields: DetailsFields,
}

fn default_page_var() -> String {
    "page".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DetailsFields {
    pub title: FieldSpec,
    #[serde(default)]
    pub cover: Option<FieldSpec>,
    #[serde(default)]
    pub synopsis: Option<FieldSpec>,
    #[serde(default)]
    pub genres: Option<FieldSpec>,
    #[serde(default)]
    pub status: Option<FieldSpec>,
    #[serde(default)]
    pub author: Option<FieldSpec>,
    #[serde(default)]
    pub artist: Option<FieldSpec>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SeriesStatus {
    Unknown,
    Ongoing,
    Completed,
    Licensed,
    PublishingFinished,
    Cancelled,
    OnHiatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EntriesConfig {
    pub kind: EntryKind,
    pub pipeline: Vec<PipelineStep>,
    #[serde(default = "default_items_var")]
    pub items_var: String,
    #[serde(default)]
    pub reverse_order: bool,
    pub fields: EntryFields,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    Episodes,
    Chapters,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EntryFields {
    pub name: FieldSpec,
    pub url: FieldSpec,
    #[serde(default)]
    pub number: Option<FieldSpec>,
    #[serde(default)]
    pub date: Option<FieldSpec>,
    #[serde(default)]
    pub scanlator: Option<FieldSpec>,
    #[serde(default)]
    pub episode_type: Option<FieldSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ContentConfig {
    #[serde(default)]
    pub anime: Option<AnimeContentConfig>,
    #[serde(default)]
    pub manga: Option<MangaContentConfig>,
    #[serde(default)]
    pub novel: Option<NovelContentConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AnimeContentConfig {
    /// Pipeline starting from {{url}} (episode URL) to extract server list or direct video items
    #[serde(default)]
    pub server_pipeline: Vec<PipelineStep>,
    #[serde(default = "default_servers_var")]
    pub servers_var: String,
    #[serde(default)]
    pub server_fields: Option<ServerFields>,
    /// Pipeline executed per server (with {{serverUrl}} and {{serverName}}) to resolve video streams & subtitles
    pub video_pipeline: Vec<PipelineStep>,
    #[serde(default = "default_videos_var")]
    pub videos_var: String,
    pub video_fields: VideoFields,
    #[serde(default)]
    pub subtitles_var: Option<String>,
    #[serde(default)]
    pub subtitle_fields: Option<SubtitleFields>,
    #[serde(default)]
    pub required_headers: BTreeMap<String, String>,
    #[serde(default = "default_true")]
    pub use_host_presets: bool,
}

fn default_servers_var() -> String {
    "servers".to_string()
}

fn default_videos_var() -> String {
    "videos".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ServerFields {
    pub name: FieldSpec,
    pub url: FieldSpec,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct VideoFields {
    pub url: FieldSpec,
    #[serde(default)]
    pub quality: Option<FieldSpec>,
    #[serde(default)]
    pub headers: Option<FieldSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleFields {
    pub url: FieldSpec,
    #[serde(default)]
    pub lang: Option<FieldSpec>,
    #[serde(default)]
    pub label: Option<FieldSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MangaContentConfig {
    pub page_pipeline: Vec<PipelineStep>,
    #[serde(default = "default_pages_var")]
    pub pages_var: String,
    pub image_url: FieldSpec,
}

fn default_pages_var() -> String {
    "pages".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NovelContentConfig {
    pub chapter_pipeline: Vec<PipelineStep>,
    #[serde(default = "default_page_var")]
    pub source_var: String,
    pub content_selector: String,
    #[serde(default)]
    pub json_content_path: Option<String>,
    #[serde(default)]
    pub remove_selectors: Vec<String>,
    #[serde(default = "default_true")]
    pub keep_images: bool,
    #[serde(default)]
    pub output_format: NovelOutputFormat,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum NovelOutputFormat {
    #[default]
    CleanHtml,
    PlainText,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct FieldSpec {
    /// CSS selector (when extracting from HTML) or dot/JSONPath (when extracting from JSON)
    #[serde(default)]
    pub selector: Option<String>,
    /// Explicit JSONPath (e.g. "$.data.title")
    #[serde(default)]
    pub json_path: Option<String>,
    /// HTML attribute(s) separated by '|' e.g. "data-src|src", or "text", "html", "outer_html"
    #[serde(default)]
    pub attr: Option<String>,
    /// Static value or template if no selector/json_path is provided
    #[serde(default)]
    pub constant: Option<String>,
    /// Collect all matched elements into an array (or joined string if join_with is set)
    #[serde(default)]
    pub all: bool,
    #[serde(default)]
    pub join_with: Option<String>,
    #[serde(default)]
    pub transforms: Vec<TransformOp>,
    #[serde(default)]
    pub status_map: BTreeMap<String, SeriesStatus>,
    #[serde(default)]
    pub date_format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum PipelineStep {
    HttpRequest {
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        method: HttpMethod,
        url: String,
        #[serde(default)]
        query: BTreeMap<String, String>,
        #[serde(default)]
        headers: BTreeMap<String, String>,
        #[serde(default)]
        body: RequestBody,
        save_as: String,
    },
    WebViewLoad {
        #[serde(default)]
        id: Option<String>,
        url: String,
        #[serde(default)]
        wait_for_selector: Option<String>,
        #[serde(default)]
        wait_ms: Option<u64>,
        #[serde(default = "default_true")]
        extract_cookies: bool,
        save_as: String,
    },
    ExtractHtml {
        #[serde(default)]
        id: Option<String>,
        source_var: String,
        #[serde(default)]
        item_selector: Option<String>,
        #[serde(default)]
        fields: BTreeMap<String, FieldSpec>,
        #[serde(default)]
        single_field: Option<FieldSpec>,
        save_as: String,
    },
    ExtractJson {
        #[serde(default)]
        id: Option<String>,
        source_var: String,
        #[serde(default)]
        items_path: Option<String>,
        #[serde(default)]
        fields: BTreeMap<String, FieldSpec>,
        #[serde(default)]
        single_path: Option<String>,
        save_as: String,
    },
    ExtractScriptJson {
        #[serde(default)]
        id: Option<String>,
        source_var: String,
        #[serde(default)]
        script_selector: Option<String>,
        #[serde(default)]
        regex: Option<String>,
        #[serde(default = "default_capture_group")]
        capture_group: usize,
        save_as: String,
    },
    Transform {
        #[serde(default)]
        id: Option<String>,
        source_var: String,
        ops: Vec<TransformOp>,
        save_as: String,
    },
    HostResolve {
        #[serde(default)]
        id: Option<String>,
        url_var: String,
        #[serde(default)]
        preset_id: Option<String>,
        save_as: String,
    },
}

fn default_capture_group() -> usize {
    1
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum HttpMethod {
    #[default]
    Get,
    Post,
    Put,
    Delete,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(tag = "type", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum RequestBody {
    #[default]
    None,
    Form {
        fields: BTreeMap<String, String>,
    },
    Json {
        value: serde_json::Value,
    },
    GraphQl {
        query: String,
        #[serde(default)]
        variables: serde_json::Value,
    },
    Multipart {
        parts: Vec<MultipartPart>,
    },
    Raw {
        content_type: String,
        body: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MultipartPart {
    pub name: String,
    pub value: String,
    #[serde(default)]
    pub filename: Option<String>,
    #[serde(default)]
    pub content_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "op", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum TransformOp {
    Trim,
    Lowercase,
    Uppercase,
    RegexCapture {
        pattern: String,
        #[serde(default = "default_capture_group")]
        group: usize,
    },
    RegexReplace {
        pattern: String,
        replacement: String,
    },
    Replace {
        from: String,
        to: String,
    },
    PrependBase,
    Prepend {
        prefix: String,
    },
    Append {
        suffix: String,
    },
    SplitGet {
        delimiter: String,
        index: isize,
    },
    Base64Decode,
    UrlDecode,
    UrlEncode,
    StripHtml,
    ExtractNumber,
    JsonParse,
    DefaultIfEmpty {
        value: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HostRecipe {
    pub id: String,
    pub name: String,
    pub match_hosts: Vec<String>,
    pub pipeline: Vec<PipelineStep>,
    pub videos_var: String,
    pub video_fields: VideoFields,
    #[serde(default)]
    pub subtitles_var: Option<String>,
    #[serde(default)]
    pub subtitle_fields: Option<SubtitleFields>,
}
