use crate::schema::*;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use url::Url;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ValidationIssue {
    pub severity: Severity,
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ValidationReport {
    pub valid: bool,
    pub issues: Vec<ValidationIssue>,
}

impl Blueprint {
    pub fn validate(&self) -> ValidationReport {
        let mut issues = Vec::new();

        if self.schema_version != CURRENT_SCHEMA_VERSION {
            issues.push(ValidationIssue {
                severity: Severity::Warning,
                path: "schemaVersion".into(),
                message: format!(
                    "Schema version {} differs from current supported version {}",
                    self.schema_version, CURRENT_SCHEMA_VERSION
                ),
            });
        }

        validate_meta(&self.meta, &mut issues);
        validate_http(&self.http, &mut issues);
        validate_feeds(&self.feeds, &mut issues);
        validate_details(&self.details, &mut issues);
        validate_entries(&self.entries, self.meta.media_type, &mut issues);
        validate_content(&self.content, self.meta.media_type, &mut issues);

        for (idx, recipe) in self.host_recipes.iter().enumerate() {
            if recipe.id.trim().is_empty() {
                issues.push(ValidationIssue {
                    severity: Severity::Error,
                    path: format!("hostRecipes[{idx}].id"),
                    message: "Host recipe id cannot be empty".into(),
                });
            }
            validate_pipeline(
                &format!("hostRecipes[{idx}].pipeline"),
                &recipe.pipeline,
                &["url"],
                &mut issues,
            );
        }

        let has_errors = issues.iter().any(|i| i.severity == Severity::Error);
        ValidationReport {
            valid: !has_errors,
            issues,
        }
    }
}

fn validate_meta(meta: &MetaConfig, issues: &mut Vec<ValidationIssue>) {
    if meta.name.trim().is_empty() {
        issues.push(ValidationIssue {
            severity: Severity::Error,
            path: "meta.name".into(),
            message: "Extension name cannot be empty".into(),
        });
    }

    if !is_valid_android_package(&meta.id) {
        issues.push(ValidationIssue {
            severity: Severity::Error,
            path: "meta.id".into(),
            message: format!(
                "Invalid extension package ID '{}': expected dot-separated Java package segments (e.g. com.example.mysite)",
                meta.id
            ),
        });
    }

    match Url::parse(&meta.base_url) {
        Ok(u) if u.scheme() == "http" || u.scheme() == "https" => {}
        _ => issues.push(ValidationIssue {
            severity: Severity::Error,
            path: "meta.baseUrl".into(),
            message: format!("baseUrl '{}' must be a valid http:// or https:// URL", meta.base_url),
        }),
    }

    if meta.lang.trim().is_empty() {
        issues.push(ValidationIssue {
            severity: Severity::Error,
            path: "meta.lang".into(),
            message: "Language code (e.g. 'en') cannot be empty".into(),
        });
    }

    if meta.version_code == 0 {
        issues.push(ValidationIssue {
            severity: Severity::Error,
            path: "meta.versionCode".into(),
            message: "versionCode must be >= 1".into(),
        });
    }

    if meta.media_type == MediaType::Novel && meta.target_formats.is_empty() {
        issues.push(ValidationIssue {
            severity: Severity::Warning,
            path: "meta.targetFormats".into(),
            message: "Novel extensions should specify targetFormats (recommended: ln_reader_js)".into(),
        });
    }
}

fn is_valid_android_package(id: &str) -> bool {
    let parts: Vec<&str> = id.split('.').collect();
    if parts.len() < 2 {
        return false;
    }
    parts.iter().all(|seg| {
        !seg.is_empty()
            && seg
                .chars()
                .next()
                .map(|c| c.is_ascii_alphabetic() || c == '_')
                .unwrap_or(false)
            && seg.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

fn validate_http(http: &HttpConfig, issues: &mut Vec<ValidationIssue>) {
    if http.rate_limit_per_second <= 0.0 {
        issues.push(ValidationIssue {
            severity: Severity::Warning,
            path: "http.rateLimitPerSecond".into(),
            message: "rateLimitPerSecond <= 0 disables rate limiting; be careful not to overload sites".into(),
        });
    }
    if http.timeout_secs == 0 {
        issues.push(ValidationIssue {
            severity: Severity::Error,
            path: "http.timeoutSecs".into(),
            message: "timeoutSecs must be greater than 0".into(),
        });
    }
}

fn validate_feeds(feeds: &FeedsConfig, issues: &mut Vec<ValidationIssue>) {
    if feeds.popular.is_none() && feeds.latest.is_none() && feeds.search.is_none() {
        issues.push(ValidationIssue {
            severity: Severity::Error,
            path: "feeds".into(),
            message: "At least one feed (popular, latest, or search) must be configured".into(),
        });
    }

    if let Some(pop) = &feeds.popular {
        let vars = validate_pipeline("feeds.popular.pipeline", &pop.pipeline, &["page", "offset", "cursor"], issues);
        if !vars.contains(pop.items_var.as_str()) {
            issues.push(ValidationIssue {
                severity: Severity::Error,
                path: "feeds.popular.itemsVar".into(),
                message: format!("itemsVar '{}' was not produced by any step in feeds.popular.pipeline", pop.items_var),
            });
        }
        validate_card_fields("feeds.popular.fields", &pop.fields, issues);
    }

    if let Some(latest) = &feeds.latest {
        let vars = validate_pipeline("feeds.latest.pipeline", &latest.pipeline, &["page", "offset", "cursor"], issues);
        if !vars.contains(latest.items_var.as_str()) {
            issues.push(ValidationIssue {
                severity: Severity::Error,
                path: "feeds.latest.itemsVar".into(),
                message: format!("itemsVar '{}' was not produced by any step in feeds.latest.pipeline", latest.items_var),
            });
        }
        validate_card_fields("feeds.latest.fields", &latest.fields, issues);
    }

    if let Some(search) = &feeds.search {
        let vars = validate_pipeline(
            "feeds.search.pipeline",
            &search.pipeline,
            &["query", "urlEncodedQuery", "page", "offset", "cursor"],
            issues,
        );
        if !vars.contains(search.items_var.as_str()) {
            issues.push(ValidationIssue {
                severity: Severity::Error,
                path: "feeds.search.itemsVar".into(),
                message: format!("itemsVar '{}' was not produced by any step in feeds.search.pipeline", search.items_var),
            });
        }
        validate_card_fields("feeds.search.fields", &search.fields, issues);
    }
}

fn validate_card_fields(prefix: &str, fields: &CardFields, issues: &mut Vec<ValidationIssue>) {
    validate_field_spec(&format!("{prefix}.title"), &fields.title, true, issues);
    validate_field_spec(&format!("{prefix}.url"), &fields.url, true, issues);
    if let Some(cover) = &fields.cover {
        validate_field_spec(&format!("{prefix}.cover"), cover, false, issues);
    } else {
        issues.push(ValidationIssue {
            severity: Severity::Warning,
            path: format!("{prefix}.cover"),
            message: "No cover selector defined; cards will render without thumbnails".into(),
        });
    }
}

fn validate_details(details: &DetailsConfig, issues: &mut Vec<ValidationIssue>) {
    let vars = validate_pipeline("details.pipeline", &details.pipeline, &["url"], issues);
    if !vars.contains(details.source_var.as_str()) {
        issues.push(ValidationIssue {
            severity: Severity::Error,
            path: "details.sourceVar".into(),
            message: format!("sourceVar '{}' was not produced by details.pipeline", details.source_var),
        });
    }
    validate_field_spec("details.fields.title", &details.fields.title, true, issues);
    if let Some(syn) = &details.fields.synopsis {
        validate_field_spec("details.fields.synopsis", syn, false, issues);
    } else {
        issues.push(ValidationIssue {
            severity: Severity::Warning,
            path: "details.fields.synopsis".into(),
            message: "No synopsis field configured".into(),
        });
    }
    if let Some(cover) = &details.fields.cover {
        validate_field_spec("details.fields.cover", cover, false, issues);
    }
    if let Some(genres) = &details.fields.genres {
        validate_field_spec("details.fields.genres", genres, false, issues);
    }
    if let Some(status) = &details.fields.status {
        validate_field_spec("details.fields.status", status, false, issues);
    }
    if let Some(author) = &details.fields.author {
        validate_field_spec("details.fields.author", author, false, issues);
    }
    if let Some(artist) = &details.fields.artist {
        validate_field_spec("details.fields.artist", artist, false, issues);
    }
}

fn validate_entries(entries: &EntriesConfig, media_type: MediaType, issues: &mut Vec<ValidationIssue>) {
    match (media_type, entries.kind) {
        (MediaType::Anime, EntryKind::Chapters) => issues.push(ValidationIssue {
            severity: Severity::Warning,
            path: "entries.kind".into(),
            message: "MediaType is anime, but entries.kind is chapters (expected episodes)".into(),
        }),
        (MediaType::Manga | MediaType::Novel, EntryKind::Episodes) => issues.push(ValidationIssue {
            severity: Severity::Warning,
            path: "entries.kind".into(),
            message: "MediaType is manga/novel, but entries.kind is episodes (expected chapters)".into(),
        }),
        _ => {}
    }

    let vars = validate_pipeline("entries.pipeline", &entries.pipeline, &["url"], issues);
    if !vars.contains(entries.items_var.as_str()) {
        issues.push(ValidationIssue {
            severity: Severity::Error,
            path: "entries.itemsVar".into(),
            message: format!("itemsVar '{}' was not produced by entries.pipeline", entries.items_var),
        });
    }
    validate_field_spec("entries.fields.name", &entries.fields.name, true, issues);
    validate_field_spec("entries.fields.url", &entries.fields.url, true, issues);
    if let Some(num) = &entries.fields.number {
        validate_field_spec("entries.fields.number", num, false, issues);
    }
    if let Some(date) = &entries.fields.date {
        validate_field_spec("entries.fields.date", date, false, issues);
    }
}

fn validate_content(content: &ContentConfig, media_type: MediaType, issues: &mut Vec<ValidationIssue>) {
    match media_type {
        MediaType::Anime => {
            let Some(anime) = &content.anime else {
                issues.push(ValidationIssue {
                    severity: Severity::Error,
                    path: "content.anime".into(),
                    message: "content.anime configuration is required when mediaType is anime".into(),
                });
                return;
            };
            if !anime.server_pipeline.is_empty() {
                let svars = validate_pipeline("content.anime.serverPipeline", &anime.server_pipeline, &["url"], issues);
                if !svars.contains(anime.servers_var.as_str()) {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        path: "content.anime.serversVar".into(),
                        message: format!("serversVar '{}' not produced by serverPipeline", anime.servers_var),
                    });
                }
                if let Some(sf) = &anime.server_fields {
                    validate_field_spec("content.anime.serverFields.name", &sf.name, true, issues);
                    validate_field_spec("content.anime.serverFields.url", &sf.url, true, issues);
                } else {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        path: "content.anime.serverFields".into(),
                        message: "serverFields must be set when serverPipeline is provided".into(),
                    });
                }
            }
            let vvars = validate_pipeline(
                "content.anime.videoPipeline",
                &anime.video_pipeline,
                &["url", "serverUrl", "serverName"],
                issues,
            );
            if !vvars.contains(anime.videos_var.as_str()) {
                issues.push(ValidationIssue {
                    severity: Severity::Error,
                    path: "content.anime.videosVar".into(),
                    message: format!("videosVar '{}' not produced by videoPipeline", anime.videos_var),
                });
            }
            validate_field_spec("content.anime.videoFields.url", &anime.video_fields.url, true, issues);
        }
        MediaType::Manga => {
            let Some(manga) = &content.manga else {
                issues.push(ValidationIssue {
                    severity: Severity::Error,
                    path: "content.manga".into(),
                    message: "content.manga configuration is required when mediaType is manga".into(),
                });
                return;
            };
            let pvars = validate_pipeline("content.manga.pagePipeline", &manga.page_pipeline, &["url"], issues);
            if !pvars.contains(manga.pages_var.as_str()) {
                issues.push(ValidationIssue {
                    severity: Severity::Error,
                    path: "content.manga.pagesVar".into(),
                    message: format!("pagesVar '{}' not produced by pagePipeline", manga.pages_var),
                });
            }
            validate_field_spec("content.manga.imageUrl", &manga.image_url, true, issues);
        }
        MediaType::Novel => {
            let Some(novel) = &content.novel else {
                issues.push(ValidationIssue {
                    severity: Severity::Error,
                    path: "content.novel".into(),
                    message: "content.novel configuration is required when mediaType is novel".into(),
                });
                return;
            };
            let nvars = validate_pipeline("content.novel.chapterPipeline", &novel.chapter_pipeline, &["url"], issues);
            if !nvars.contains(novel.source_var.as_str()) {
                issues.push(ValidationIssue {
                    severity: Severity::Error,
                    path: "content.novel.sourceVar".into(),
                    message: format!("sourceVar '{}' not produced by chapterPipeline", novel.source_var),
                });
            }
            if novel.content_selector.trim().is_empty() && novel.json_content_path.is_none() {
                issues.push(ValidationIssue {
                    severity: Severity::Error,
                    path: "content.novel.contentSelector".into(),
                    message: "contentSelector or jsonContentPath must be provided for novel chapters".into(),
                });
            }
        }
    }
}

fn validate_pipeline<'a>(
    prefix: &str,
    steps: &'a [PipelineStep],
    initial_vars: &[&'a str],
    issues: &mut Vec<ValidationIssue>,
) -> HashSet<&'a str> {
    let mut defined: HashSet<&str> = initial_vars.iter().copied().collect();
    if steps.is_empty() {
        issues.push(ValidationIssue {
            severity: Severity::Error,
            path: prefix.into(),
            message: "Pipeline cannot be empty".into(),
        });
        return defined;
    }

    for (idx, step) in steps.iter().enumerate() {
        let step_path = format!("{prefix}[{idx}]");
        match step {
            PipelineStep::HttpRequest { url, save_as, .. } => {
                if url.trim().is_empty() {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        path: format!("{step_path}.url"),
                        message: "HttpRequest url cannot be empty".into(),
                    });
                }
                register_var(&step_path, save_as, &mut defined, issues);
            }
            PipelineStep::WebViewLoad { url, save_as, .. } => {
                if url.trim().is_empty() {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        path: format!("{step_path}.url"),
                        message: "WebViewLoad url cannot be empty".into(),
                    });
                }
                register_var(&step_path, save_as, &mut defined, issues);
            }
            PipelineStep::ExtractHtml {
                source_var,
                fields,
                single_field,
                save_as,
                ..
            } => {
                if !defined.contains(source_var.as_str()) {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        path: format!("{step_path}.sourceVar"),
                        message: format!("Unknown sourceVar '{source_var}'"),
                    });
                }
                for (k, f) in fields {
                    validate_field_spec(&format!("{step_path}.fields.{k}"), f, false, issues);
                }
                if let Some(sf) = single_field {
                    validate_field_spec(&format!("{step_path}.singleField"), sf, false, issues);
                }
                register_var(&step_path, save_as, &mut defined, issues);
            }
            PipelineStep::ExtractJson {
                source_var,
                fields,
                save_as,
                ..
            } => {
                if !defined.contains(source_var.as_str()) {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        path: format!("{step_path}.sourceVar"),
                        message: format!("Unknown sourceVar '{source_var}'"),
                    });
                }
                for (k, f) in fields {
                    validate_field_spec(&format!("{step_path}.fields.{k}"), f, false, issues);
                }
                register_var(&step_path, save_as, &mut defined, issues);
            }
            PipelineStep::ExtractScriptJson {
                source_var,
                regex,
                save_as,
                ..
            } => {
                if !defined.contains(source_var.as_str()) {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        path: format!("{step_path}.sourceVar"),
                        message: format!("Unknown sourceVar '{source_var}'"),
                    });
                }
                if let Some(pat) = regex {
                    if let Err(err) = Regex::new(pat) {
                        issues.push(ValidationIssue {
                            severity: Severity::Error,
                            path: format!("{step_path}.regex"),
                            message: format!("Invalid regex: {err}"),
                        });
                    }
                }
                register_var(&step_path, save_as, &mut defined, issues);
            }
            PipelineStep::Transform {
                source_var,
                ops,
                save_as,
                ..
            } => {
                if !defined.contains(source_var.as_str()) {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        path: format!("{step_path}.sourceVar"),
                        message: format!("Unknown sourceVar '{source_var}'"),
                    });
                }
                validate_transforms(&format!("{step_path}.ops"), ops, issues);
                register_var(&step_path, save_as, &mut defined, issues);
            }
            PipelineStep::HostResolve {
                url_var,
                save_as,
                ..
            } => {
                if !defined.contains(url_var.as_str()) {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        path: format!("{step_path}.urlVar"),
                        message: format!("Unknown urlVar '{url_var}'"),
                    });
                }
                register_var(&step_path, save_as, &mut defined, issues);
            }
        }
    }

    defined
}

fn register_var<'a>(
    step_path: &str,
    save_as: &'a str,
    defined: &mut HashSet<&'a str>,
    issues: &mut Vec<ValidationIssue>,
) {
    if save_as.trim().is_empty() {
        issues.push(ValidationIssue {
            severity: Severity::Error,
            path: format!("{step_path}.saveAs"),
            message: "saveAs variable name cannot be empty".into(),
        });
    } else {
        defined.insert(save_as);
    }
}

fn validate_field_spec(
    path: &str,
    spec: &FieldSpec,
    required: bool,
    issues: &mut Vec<ValidationIssue>,
) {
    if required
        && spec.selector.as_deref().unwrap_or("").trim().is_empty()
        && spec.json_path.as_deref().unwrap_or("").trim().is_empty()
        && spec.constant.as_deref().unwrap_or("").trim().is_empty()
    {
        issues.push(ValidationIssue {
            severity: Severity::Error,
            path: path.into(),
            message: "FieldSpec must define selector, jsonPath, or constant".into(),
        });
    }
    validate_transforms(&format!("{path}.transforms"), &spec.transforms, issues);
}

fn validate_transforms(path: &str, ops: &[TransformOp], issues: &mut Vec<ValidationIssue>) {
    for (idx, op) in ops.iter().enumerate() {
        match op {
            TransformOp::RegexCapture { pattern, .. } | TransformOp::RegexReplace { pattern, .. } => {
                if let Err(err) = Regex::new(pattern) {
                    issues.push(ValidationIssue {
                        severity: Severity::Error,
                        path: format!("{path}[{idx}]"),
                        message: format!("Invalid regex '{pattern}': {err}"),
                    });
                }
            }
            _ => {}
        }
    }
}
