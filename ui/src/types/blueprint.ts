export type MediaType = 'anime' | 'manga' | 'novel';

export type TargetFormat =
  | 'aniyomi_apk'
  | 'mihon_apk'
  | 'ln_reader_js'
  | 'tsundoku_novel_apk'
  | 'i_reader_novel_apk';

export type HttpMethod = 'GET' | 'POST' | 'PUT' | 'DELETE';

export type RequestBody =
  | { type: 'none' }
  | { type: 'form'; fields: Record<string, string> }
  | { type: 'json'; value: unknown }
  | { type: 'graph_ql'; query: string; variables: unknown }
  | { type: 'multipart'; parts: Array<{ name: string; value: string; filename?: string; contentType?: string }> }
  | { type: 'raw'; contentType: string; body: string };

export type TransformOp =
  | { op: 'trim' }
  | { op: 'lowercase' }
  | { op: 'uppercase' }
  | { op: 'regex_capture'; pattern: string; group?: number }
  | { op: 'regex_replace'; pattern: string; replacement: string }
  | { op: 'replace'; from: string; to: string }
  | { op: 'prepend_base' }
  | { op: 'prepend'; prefix: string }
  | { op: 'append'; suffix: string }
  | { op: 'split_get'; delimiter: string; index: number }
  | { op: 'base64_decode' }
  | { op: 'url_decode' }
  | { op: 'url_encode' }
  | { op: 'strip_html' }
  | { op: 'extract_number' }
  | { op: 'json_parse' }
  | { op: 'default_if_empty'; value: string };

export interface FieldSpec {
  selector?: string;
  jsonPath?: string;
  attr?: string;
  constant?: string;
  all?: boolean;
  joinWith?: string;
  transforms?: TransformOp[];
  statusMap?: Record<string, string>;
}

export type PipelineStep =
  | {
      type: 'http_request';
      id?: string;
      method: HttpMethod;
      url: string;
      query?: Record<string, string>;
      headers?: Record<string, string>;
      body?: RequestBody;
      saveAs: string;
    }
  | {
      type: 'webview_load';
      id?: string;
      url: string;
      waitForSelector?: string;
      waitMs?: number;
      extractCookies?: boolean;
      saveAs: string;
    }
  | {
      type: 'extract_html';
      id?: string;
      sourceVar: string;
      itemSelector?: string;
      fields?: Record<string, FieldSpec>;
      singleField?: FieldSpec;
      saveAs: string;
    }
  | {
      type: 'extract_json';
      id?: string;
      sourceVar: string;
      itemsPath?: string;
      fields?: Record<string, FieldSpec>;
      singlePath?: string;
      saveAs: string;
    }
  | {
      type: 'extract_script_json';
      id?: string;
      sourceVar: string;
      scriptSelector?: string;
      regex?: string;
      captureGroup?: number;
      saveAs: string;
    }
  | {
      type: 'transform';
      id?: string;
      sourceVar: string;
      ops: TransformOp[];
      saveAs: string;
    }
  | {
      type: 'host_resolve';
      id?: string;
      urlVar: string;
      presetId?: string;
      saveAs: string;
    };

export type PaginationConfig =
  | { type: 'page'; start: number; step: number }
  | { type: 'offset'; start: number; limit: number }
  | { type: 'cursor'; cursorVar: string }
  | { type: 'none' };

export interface CardFields {
  title: FieldSpec;
  url: FieldSpec;
  cover?: FieldSpec;
}

export interface FeedConfig {
  pipeline: PipelineStep[];
  itemsVar: string;
  hasNextSelector?: string;
  hasNextJsonPath?: string;
  pagination: PaginationConfig;
  fields: CardFields;
}

export interface SearchConfig extends FeedConfig {
  filters?: unknown[];
}

export interface Blueprint {
  schemaVersion: number;
  meta: {
    id: string;
    name: string;
    mediaType: MediaType;
    targetFormats: TargetFormat[];
    baseUrl: string;
    lang: string;
    versionCode: number;
    nsfw: boolean;
    iconPath?: string;
    description?: string;
  };
  http: {
    defaultHeaders: Record<string, string>;
    userAgent?: string;
    rateLimitPerSecond: number;
    timeoutSecs: number;
    useWebviewSession: boolean;
  };
  feeds: {
    popular?: FeedConfig;
    latest?: FeedConfig;
    search?: SearchConfig;
  };
  details: {
    pipeline: PipelineStep[];
    sourceVar: string;
    fields: {
      title: FieldSpec;
      cover?: FieldSpec;
      synopsis?: FieldSpec;
      genres?: FieldSpec;
      status?: FieldSpec;
      author?: FieldSpec;
      artist?: FieldSpec;
    };
  };
  entries: {
    kind: 'episodes' | 'chapters';
    pipeline: PipelineStep[];
    itemsVar: string;
    reverseOrder: boolean;
    fields: {
      name: FieldSpec;
      url: FieldSpec;
      number?: FieldSpec;
      date?: FieldSpec;
      scanlator?: FieldSpec;
      episodeType?: FieldSpec;
    };
  };
  content: {
    anime?: {
      serverPipeline: PipelineStep[];
      serversVar: string;
      serverFields?: { name: FieldSpec; url: FieldSpec };
      videoPipeline: PipelineStep[];
      videosVar: string;
      videoFields: { url: FieldSpec; quality?: FieldSpec; headers?: FieldSpec };
      subtitlesVar?: string;
      subtitleFields?: { url: FieldSpec; lang?: FieldSpec; label?: FieldSpec };
      requiredHeaders: Record<string, string>;
      useHostPresets: boolean;
    };
    manga?: {
      pagePipeline: PipelineStep[];
      pagesVar: string;
      imageUrl: FieldSpec;
    };
    novel?: {
      chapterPipeline: PipelineStep[];
      sourceVar: string;
      contentSelector: string;
      jsonContentPath?: string;
      removeSelectors: string[];
      keepImages: boolean;
      outputFormat: 'clean_html' | 'plain_text';
    };
  };
  hostRecipes?: unknown[];
}

export interface CookieEntry {
  url: string;
  name: string;
  value: string;
}

export interface CapturedRequest {
  id: string;
  timestamp: string;
  method: string;
  url: string;
  origin: string;
  isCrossDomain: boolean;
  kind: 'xhr' | 'fetch' | 'media' | 'subtitle' | 'document';
  headers: Record<string, string>;
  body?: string;
  status?: number;
  responsePreview?: string;
}

export interface PickedElement {
  targetField: string;
  selector: string;
  listSelector?: string;
  matchCount: number;
  sampleText: string;
  sampleHref?: string;
  sampleSrc?: string;
  suggestedAttr?: string;
  pageUrl: string;
}

export interface ToolCheck {
  name: string;
  found: boolean;
  path?: string;
  version?: string;
  hint?: string;
}

export interface ToolchainReport {
  readyForApk: boolean;
  readyForAdb: boolean;
  defaultToolchainDir: string;
  compileSdk?: number;
  java: ToolCheck;
  keytool: ToolCheck;
  androidSdk: ToolCheck;
  apksigner: ToolCheck;
  gradle: ToolCheck;
  adb: ToolCheck;
}

export interface CheckStepResult {
  step: string;
  ok: boolean;
  durationMs: number;
  summary: string;
  warnings: string[];
  error?: string;
}

export interface HealthReport {
  blueprintName: string;
  passed: boolean;
  steps: CheckStepResult[];
}

export interface MediaCard {
  title: string;
  url: string;
  cover?: string;
}

export interface FeedPage {
  items: MediaCard[];
  hasNextPage: boolean;
}

export interface MediaDetails {
  title: string;
  url: string;
  cover?: string;
  synopsis?: string;
  genres: string[];
  status: string;
  author?: string;
  artist?: string;
}

export interface MediaEntry {
  name: string;
  url: string;
  number?: number;
  date?: string;
  scanlator?: string;
}

export interface VideoSource {
  url: string;
  quality: string;
  headers: Record<string, string>;
  subtitles: Array<{ url: string; lang: string; label?: string }>;
}

export interface BuildResult {
  target: TargetFormat;
  artifactPath: string;
  repoEntryJson: string;
  logs: string[];
}

export interface SiteDetectionReport {
  siteTitle: string;
  lang: string;
  architecture: string;
  suggestedMediaType: MediaType;
  challengeDetected: boolean;
  hasNextData: boolean;
  matchedCardsCount: number;
  popularSelector?: string;
  titleSelector?: string;
  urlSelector?: string;
  coverSelector?: string;
  nextPageSelector?: string;
  searchUrlTemplate?: string;
  detailsTitleSelector?: string;
  detailsCoverSelector?: string;
  detailsSynopsisSelector?: string;
  detailsGenresSelector?: string;
  detailsStatusSelector?: string;
  entriesItemSelector?: string;
  entriesNameSelector?: string;
  entriesUrlSelector?: string;
  entriesCount?: number;
  novelContentSelector?: string;
  mangaPageSelector?: string;
  animeServerSelector?: string;
  animeServerAttr?: string;
  nextPageUrlTemplate?: string;
  scriptSelector?: string;
  scriptItemsPath?: string;
  scriptTitlePath?: string;
  scriptUrlPath?: string;
  scriptCoverPath?: string;
  sampleItemUrl?: string;
  hints: string[];
}

export interface AniyomiRepoSource {
  name: string;
  lang: string;
  id: string;
  baseUrl: string;
}

export interface AniyomiRepoEntry {
  name: string;
  pkg: string;
  apk: string;
  lang: string;
  code: number;
  version: string;
  nsfw: number;
  sources: AniyomiRepoSource[];
}

export interface LnReaderPluginIndexEntry {
  id: string;
  name: string;
  site: string;
  lang: string;
  version: string;
  url: string;
  iconUrl: string;
}

export interface RepoStatus {
  repoDir: string;
  indexMinJsonPath: string;
  pluginsMinJsonPath: string;
  apkEntries: AniyomiRepoEntry[];
  lnreaderEntries: LnReaderPluginIndexEntry[];
}

export interface SourceExportResult {
  exportDir: string;
  kind: 'kotlin' | 'js';
  fileCount: number;
}

export interface RepoServerStatus {
  running: boolean;
  port: number;
  lanIp: string;
  aniyomiRepoUrl: string;
  lnreaderRepoUrl: string;
  localUrl: string;
}
