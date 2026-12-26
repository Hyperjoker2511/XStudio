use crate::error::EngineError;
use crate::models::NovelChapterContent;
use crate::template::{json_scalar_to_string, EvalContext};
use aniyomi_blueprint::{FieldSpec, NovelOutputFormat, TransformOp};
use base64::Engine as _;
use regex::Regex;
use scraper::{ElementRef, Html, Selector};
use serde_json::Value as JsonValue;
use serde_json_path::JsonPath;
use url::Url;

#[derive(Debug, Clone)]
pub enum ExtractedValue {
    Single(String),
    List(Vec<String>),
}

impl ExtractedValue {
    pub fn into_string(self) -> String {
        match self {
            ExtractedValue::Single(s) => s,
            ExtractedValue::List(v) => v.into_iter().next().unwrap_or_default(),
        }
    }

    pub fn into_vec(self) -> Vec<String> {
        match self {
            ExtractedValue::Single(s) => {
                if s.is_empty() {
                    Vec::new()
                } else {
                    vec![s]
                }
            }
            ExtractedValue::List(v) => v,
        }
    }
}

pub fn parse_selector(raw: &str) -> Result<Selector, EngineError> {
    Selector::parse(raw).map_err(|e| EngineError::InvalidSelector {
        selector: raw.to_string(),
        message: format!("{e:?}"),
    })
}

pub fn parse_json_path(raw: &str) -> Result<JsonPath, EngineError> {
    let normalized = if raw.starts_with('$') {
        raw.to_string()
    } else {
        format!("$.{raw}")
    };
    JsonPath::parse(&normalized).map_err(|e| EngineError::InvalidJsonPath {
        path: normalized,
        message: e.to_string(),
    })
}

pub fn resolve_url_against_base(base_url: &str, raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with("//") {
        let scheme = Url::parse(base_url)
            .ok()
            .map(|u| u.scheme().to_string())
            .filter(|s| s == "http" || s == "https")
            .unwrap_or_else(|| "https".into());
        return format!("{scheme}:{trimmed}");
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return trimmed.to_string();
    }
    if let Ok(base) = Url::parse(base_url) {
        if let Ok(joined) = base.join(trimmed) {
            return joined.to_string();
        }
    }
    if trimmed.starts_with('/') {
        format!("{}{}", base_url.trim_end_matches('/'), trimmed)
    } else {
        format!("{}/{}", base_url.trim_end_matches('/'), trimmed)
    }
}

pub fn apply_transforms(
    input: &str,
    ops: &[TransformOp],
    base_url: &str,
    ctx: &EvalContext,
) -> Result<String, EngineError> {
    let mut cur = input.to_string();
    for op in ops {
        cur = match op {
            TransformOp::Trim => cur.trim().to_string(),
            TransformOp::Lowercase => cur.to_lowercase(),
            TransformOp::Uppercase => cur.to_uppercase(),
            TransformOp::RegexCapture { pattern, group } => {
                let re = Regex::new(pattern)?;
                re.captures(&cur)
                    .and_then(|c| c.get(*group))
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_default()
            }
            TransformOp::RegexReplace {
                pattern,
                replacement,
            } => {
                let re = Regex::new(pattern)?;
                re.replace_all(&cur, replacement.as_str()).into_owned()
            }
            TransformOp::Replace { from, to } => cur.replace(from, to),
            TransformOp::PrependBase => resolve_url_against_base(base_url, &cur),
            TransformOp::Prepend { prefix } => {
                let rendered = ctx.render_template(prefix);
                format!("{rendered}{cur}")
            }
            TransformOp::Append { suffix } => {
                let rendered = ctx.render_template(suffix);
                format!("{cur}{rendered}")
            }
            TransformOp::SplitGet { delimiter, index } => {
                let parts: Vec<&str> = cur.split(delimiter.as_str()).collect();
                if parts.is_empty() {
                    String::new()
                } else {
                    let resolved_idx = if *index < 0 {
                        parts.len().saturating_sub(index.unsigned_abs())
                    } else {
                        *index as usize
                    };
                    parts.get(resolved_idx).copied().unwrap_or_default().to_string()
                }
            }
            TransformOp::Base64Decode => {
                let decoded = base64::engine::general_purpose::STANDARD
                    .decode(cur.trim())
                    .or_else(|_| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(cur.trim()))
                    .map_err(|e| EngineError::Extraction(format!("Base64 decode failed: {e}")))?;
                String::from_utf8_lossy(&decoded).into_owned()
            }
            TransformOp::UrlDecode => urlencoding::decode(&cur)
                .map(|c| c.into_owned())
                .unwrap_or(cur),
            TransformOp::UrlEncode => urlencoding::encode(&cur).into_owned(),
            TransformOp::StripHtml => {
                let frag = Html::parse_fragment(&cur);
                frag.root_element()
                    .text()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            }
            TransformOp::ExtractNumber => {
                let re = Regex::new(r"[-+]?\d+(?:\.\d+)?").unwrap();
                re.find(&cur)
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_default()
            }
            TransformOp::JsonParse => {
                let parsed: JsonValue = serde_json::from_str(&cur)?;
                json_scalar_to_string(&parsed)
            }
            TransformOp::DefaultIfEmpty { value } => {
                if cur.trim().is_empty() {
                    ctx.render_template(value)
                } else {
                    cur
                }
            }
        };
    }
    Ok(cur)
}

fn clean_attr_url_value(attr_name: &str, raw: &str) -> String {
    let trimmed = raw.trim();
    if attr_name.ends_with("srcset") {
        return trimmed
            .split(',')
            .next()
            .and_then(|part| part.split_whitespace().next())
            .unwrap_or("")
            .to_string();
    }
    if attr_name.eq_ignore_ascii_case("style") && trimmed.contains("url(") {
        if let Some(start) = trimmed.find("url(") {
            let rest = &trimmed[start + 4..];
            if let Some(end) = rest.find(')') {
                return rest[..end].trim().trim_matches(|c| c == '\'' || c == '"').to_string();
            }
        }
    }
    raw.to_string()
}

fn read_element_attr(el: ElementRef<'_>, attr_spec: Option<&str>) -> String {
    let spec = attr_spec.unwrap_or("text").trim();
    if spec.is_empty() || spec.eq_ignore_ascii_case("text") {
        return el.text().collect::<Vec<_>>().join(" ");
    }
    if spec.eq_ignore_ascii_case("html") || spec.eq_ignore_ascii_case("inner_html") {
        return el.inner_html();
    }
    if spec.eq_ignore_ascii_case("outer_html") {
        return el.html();
    }
    for attr_name in spec.split('|').map(str::trim) {
        if let Some(val) = el.value().attr(attr_name) {
            let cleaned = clean_attr_url_value(attr_name, val);
            if !cleaned.trim().is_empty() {
                return cleaned;
            }
        }
    }
    String::new()
}

pub fn extract_field_from_html_doc(
    html: &str,
    spec: &FieldSpec,
    base_url: &str,
    ctx: &EvalContext,
) -> Result<ExtractedValue, EngineError> {
    if let Some(constant) = &spec.constant {
        let rendered = apply_transforms(&ctx.render_template(constant), &spec.transforms, base_url, ctx)?;
        return Ok(ExtractedValue::Single(rendered));
    }

    let doc = Html::parse_document(html);
    extract_field_from_element_root(doc.root_element(), doc.root_element(), spec, base_url, ctx)
}

pub fn extract_field_from_html_fragment(
    fragment_html: &str,
    spec: &FieldSpec,
    base_url: &str,
    ctx: &EvalContext,
) -> Result<ExtractedValue, EngineError> {
    if let Some(constant) = &spec.constant {
        let rendered = apply_transforms(&ctx.render_template(constant), &spec.transforms, base_url, ctx)?;
        return Ok(ExtractedValue::Single(rendered));
    }

    let frag = Html::parse_fragment(fragment_html);
    let root = frag.root_element();
    let self_el = root.children().find_map(ElementRef::wrap).unwrap_or(root);
    extract_field_from_element_root(root, self_el, spec, base_url, ctx)
}

fn is_self_selector(sel: &str) -> bool {
    let s = sel.trim();
    s.is_empty()
        || s.eq_ignore_ascii_case(":self")
        || s.eq_ignore_ascii_case("self")
        || s.eq_ignore_ascii_case(":scope")
}

fn extract_field_from_element_root(
    root: ElementRef<'_>,
    self_el: ElementRef<'_>,
    spec: &FieldSpec,
    base_url: &str,
    ctx: &EvalContext,
) -> Result<ExtractedValue, EngineError> {
    let Some(sel_str) = spec
        .selector
        .as_deref()
        .map(str::trim)
        .filter(|s| !is_self_selector(s))
    else {
        let raw = read_element_attr(self_el, spec.attr.as_deref());
        let transformed = apply_transforms(&raw, &spec.transforms, base_url, ctx)?;
        return Ok(ExtractedValue::Single(transformed));
    };

    let sel = parse_selector(sel_str)?;
    let mut matches: Vec<ElementRef<'_>> = root.select(&sel).collect();

    if spec.all {
        let mut results = Vec::new();
        for el in matches {
            let raw = read_element_attr(el, spec.attr.as_deref());
            let transformed = apply_transforms(&raw, &spec.transforms, base_url, ctx)?;
            if !transformed.is_empty() {
                results.push(transformed);
            }
        }
        if let Some(join_with) = &spec.join_with {
            Ok(ExtractedValue::Single(results.join(join_with)))
        } else {
            Ok(ExtractedValue::List(results))
        }
    } else {
        let raw = matches
            .drain(..)
            .next()
            .map(|el| read_element_attr(el, spec.attr.as_deref()))
            .unwrap_or_default();
        let transformed = apply_transforms(&raw, &spec.transforms, base_url, ctx)?;
        Ok(ExtractedValue::Single(transformed))
    }
}

pub fn extract_field_from_json(
    json: &JsonValue,
    spec: &FieldSpec,
    base_url: &str,
    ctx: &EvalContext,
) -> Result<ExtractedValue, EngineError> {
    if let Some(constant) = &spec.constant {
        let rendered = apply_transforms(&ctx.render_template(constant), &spec.transforms, base_url, ctx)?;
        return Ok(ExtractedValue::Single(rendered));
    }

    let path_str = spec
        .json_path
        .as_deref()
        .or(spec.selector.as_deref())
        .unwrap_or("$");

    if spec.all {
        let mut results = Vec::new();
        for candidate in path_str.split('|').map(str::trim).filter(|s| !s.is_empty()) {
            let jp = parse_json_path(candidate)?;
            let nodes = jp.query(json).all();
            for node in nodes {
                if let JsonValue::Array(arr) = node {
                    for item in arr {
                        let s = apply_transforms(&json_scalar_to_string(item), &spec.transforms, base_url, ctx)?;
                        if !s.is_empty() {
                            results.push(s);
                        }
                    }
                } else {
                    let s = apply_transforms(&json_scalar_to_string(node), &spec.transforms, base_url, ctx)?;
                    if !s.is_empty() {
                        results.push(s);
                    }
                }
            }
            if !results.is_empty() {
                break;
            }
        }
        if let Some(join_with) = &spec.join_with {
            Ok(ExtractedValue::Single(results.join(join_with)))
        } else {
            Ok(ExtractedValue::List(results))
        }
    } else {
        let mut raw = String::new();
        for candidate in path_str.split('|').map(str::trim).filter(|s| !s.is_empty()) {
            let jp = parse_json_path(candidate)?;
            let val = jp
                .query(json)
                .all()
                .into_iter()
                .next()
                .map(json_scalar_to_string)
                .unwrap_or_default();
            if !val.trim().is_empty() {
                raw = val;
                break;
            }
        }
        let transformed = apply_transforms(&raw, &spec.transforms, base_url, ctx)?;
        Ok(ExtractedValue::Single(transformed))
    }
}

pub fn extract_script_json(
    html: &str,
    script_selector: Option<&str>,
    regex_pattern: Option<&str>,
    capture_group: usize,
) -> Result<JsonValue, EngineError> {
    let doc = Html::parse_document(html);
    let sel_str = script_selector.unwrap_or("script");
    let sel = parse_selector(sel_str)?;
    let re = regex_pattern.map(Regex::new).transpose()?;

    for el in doc.select(&sel) {
        let content: String = el.text().collect();
        let candidate = if let Some(re) = &re {
            match re.captures(&content).and_then(|c| c.get(capture_group)) {
                Some(m) => m.as_str().trim().to_string(),
                None => continue,
            }
        } else {
            content.trim().to_string()
        };

        if candidate.is_empty() {
            continue;
        }
        if let Ok(parsed) = serde_json::from_str::<JsonValue>(&candidate) {
            return Ok(parsed);
        }
    }

    Err(EngineError::Extraction(format!(
        "No matching JSON found in <script> (selector='{sel_str}')"
    )))
}

pub fn clean_novel_chapter(
    html: &str,
    content_selector: &str,
    remove_selectors: &[String],
    keep_images: bool,
    output_format: NovelOutputFormat,
    base_url: &str,
) -> Result<NovelChapterContent, EngineError> {
    let doc = Html::parse_document(html);
    let content_sel = parse_selector(content_selector)?;
    let Some(container) = doc.select(&content_sel).next() else {
        return Err(EngineError::Extraction(format!(
            "Novel content selector '{content_selector}' matched nothing"
        )));
    };

    // Re-parse inner HTML and build a cleaned HTML string by removing unwanted nodes.
    let mut cleaned_html = container.inner_html();
    let mut all_remove: Vec<String> = vec![
        "script".into(),
        "style".into(),
        "noscript".into(),
        "iframe".into(),
        "ins".into(),
        "svg".into(),
    ];
    all_remove.extend(remove_selectors.iter().cloned());
    if !keep_images {
        all_remove.push("img".into());
    }
    for rem in &all_remove {
        if rem.trim().is_empty() {
            continue;
        }
        let frag = Html::parse_fragment(&cleaned_html);
        let rem_sel = parse_selector(rem)?;
        let snippets_to_strip: Vec<String> = frag.select(&rem_sel).map(|e| e.html()).collect();
        for snippet in snippets_to_strip {
            cleaned_html = cleaned_html.replace(&snippet, "");
        }
    }

    // Resolve relative/lazy/srcset <img src> inside cleaned HTML
    if keep_images {
        let frag = Html::parse_fragment(&cleaned_html);
        let img_sel = parse_selector("img")?;
        let mut replacements = Vec::new();
        for img in frag.select(&img_sel) {
            let src_opt = img
                .value()
                .attr("data-src")
                .or_else(|| img.value().attr("data-lazy-src"))
                .or_else(|| img.value().attr("data-original"))
                .or_else(|| img.value().attr("src"))
                .map(|s| s.to_string())
                .or_else(|| {
                    img.value()
                        .attr("srcset")
                        .map(|s| clean_attr_url_value("srcset", s))
                });
            if let Some(src) = src_opt.filter(|s| !s.trim().is_empty()) {
                let abs = resolve_url_against_base(base_url, &src);
                let original = img.html();
                let alt = img.value().attr("alt").unwrap_or("");
                let updated = format!("<img src=\"{abs}\" alt=\"{alt}\" />");
                replacements.push((original, updated));
            }
        }
        for (orig, upd) in replacements {
            cleaned_html = cleaned_html.replace(&orig, &upd);
        }
    }

    // Remove empty paragraph / div boilerplate nodes left behind after stripping ads
    {
        let frag = Html::parse_fragment(&cleaned_html);
        if let Ok(empty_sel) = Selector::parse("p, div") {
            let img_sel = Selector::parse("img").ok();
            let to_drop: Vec<String> = frag
                .select(&empty_sel)
                .filter(|el| {
                    let has_img = img_sel
                        .as_ref()
                        .map(|s| el.select(s).next().is_some())
                        .unwrap_or(false);
                    !has_img && el.text().collect::<String>().trim().is_empty()
                })
                .map(|el| el.html())
                .collect();
            for snippet in to_drop {
                cleaned_html = cleaned_html.replace(&snippet, "");
            }
        }
    }

    let final_frag = Html::parse_fragment(&cleaned_html);
    let text = extract_readable_text(final_frag.root_element());
    let final_html = match output_format {
        NovelOutputFormat::CleanHtml => cleaned_html.trim().to_string(),
        NovelOutputFormat::PlainText => text.clone(),
    };

    Ok(NovelChapterContent {
        html: final_html,
        text,
    })
}

fn extract_readable_text(root: ElementRef<'_>) -> String {
    let p_sel = Selector::parse("p, h1, h2, h3, h4, li, blockquote, div").ok();
    if let Some(sel) = p_sel {
        let blocks: Vec<String> = root
            .select(&sel)
            .filter(|el| {
                // Only emit leaf-ish block elements that don't wrap other <p> tags
                let inner_p = Selector::parse("p").unwrap();
                el.value().name() != "div" || el.select(&inner_p).next().is_none()
            })
            .map(|el| {
                el.text()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .filter(|s| !s.is_empty())
            .collect();
        if !blocks.is_empty() {
            return blocks.join("\n\n");
        }
    }

    root.text()
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
