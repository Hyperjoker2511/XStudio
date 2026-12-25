use crate::error::EngineError;
use crate::models::VideoSource;
use aniyomi_blueprint::HostRecipe;
use regex::Regex;
use std::collections::BTreeMap;

/// Built-in common video host/direct stream resolvers.
#[derive(Default)]
pub struct HostPresetRegistry {
    custom_recipes: Vec<HostRecipe>,
}

impl HostPresetRegistry {
    pub fn new(custom_recipes: Vec<HostRecipe>) -> Self {
        Self { custom_recipes }
    }

    pub fn find_custom_recipe(&self, url: &str, preset_id: Option<&str>) -> Option<&HostRecipe> {
        if let Some(pid) = preset_id {
            if let Some(found) = self.custom_recipes.iter().find(|r| r.id == pid) {
                return Some(found);
            }
        }
        self.custom_recipes.iter().find(|r| {
            r.match_hosts
                .iter()
                .any(|h| !h.is_empty() && url.contains(h.as_str()))
        })
    }

    /// Attempts built-in generic resolution when `url` is already a direct `.m3u8`/`.mp4`/`.mpd`
    /// or an external embed HTML/JS page containing stream links.
    pub fn try_builtin_direct(&self, url: &str, body: Option<&str>) -> Result<Vec<VideoSource>, EngineError> {
        let lower = url.to_lowercase();
        if lower.contains(".m3u8") || lower.contains(".mp4") || lower.contains(".mpd") || lower.contains(".webm") {
            let quality = if lower.contains(".m3u8") {
                "HLS Auto".to_string()
            } else if lower.contains(".mpd") {
                "DASH Auto".to_string()
            } else {
                "Direct".to_string()
            };
            return Ok(vec![VideoSource {
                url: url.to_string(),
                quality,
                headers: BTreeMap::new(),
                subtitles: Vec::new(),
            }]);
        }

        if let Some(html_or_js) = body {
            let mut normalized = html_or_js
                .replace("\\u002F", "/")
                .replace("\\/", "/");
            if let Some(unpacked) = unpack_dean_edwards(&normalized) {
                normalized.push('\n');
                normalized.push_str(&unpacked);
            }

            let re = Regex::new(r#"https?://[^\s"'<>\\]+\.(?:m3u8|mp4|mpd|webm)(?:\?[^\s"'<>\\]*)?"#)?;
            let mut seen = Vec::new();
            let mut out = Vec::new();
            for m in re.find_iter(&normalized) {
                let found = m.as_str().to_string();
                if !seen.contains(&found) {
                    seen.push(found.clone());
                    let quality = if found.contains(".m3u8") {
                        "HLS".to_string()
                    } else if found.contains(".mpd") {
                        "DASH".to_string()
                    } else {
                        "MP4".to_string()
                    };
                    out.push(VideoSource {
                        url: found,
                        quality,
                        headers: BTreeMap::new(),
                        subtitles: Vec::new(),
                    });
                }
            }
            if !out.is_empty() {
                return Ok(out);
            }

            let media_tag_re = Regex::new(
                r#"(?i)<(?:video|source)[^>]+src=["'](https?://[^"'\s<>]+)["']"#,
            )?;
            for caps in media_tag_re.captures_iter(&normalized) {
                if let Some(m) = caps.get(1) {
                    let found = m.as_str().to_string();
                    if !seen.contains(&found) {
                        seen.push(found.clone());
                        out.push(VideoSource {
                            url: found,
                            quality: "Direct Video".into(),
                            headers: BTreeMap::new(),
                            subtitles: Vec::new(),
                        });
                    }
                }
            }
            if !out.is_empty() {
                return Ok(out);
            }
        }

        Err(EngineError::Extraction(format!(
            "No built-in direct stream pattern matched for '{url}'"
        )))
    }

    pub fn extract_iframe_embed(&self, parent_url: &str, body: &str) -> Option<String> {
        let re = Regex::new(
            r#"(?is)<iframe[^>]+(?:data-src|src)=["']((?:https?:)?//[^"'\s<>]+|/[^"'\s<>]+)["']"#,
        )
        .ok()?;
        let base = url::Url::parse(parent_url).ok();
        for caps in re.captures_iter(body) {
            let raw = caps.get(1)?.as_str().trim();
            let low = raw.to_lowercase();
            if low.contains("googletagmanager")
                || low.contains("doubleclick")
                || low.contains("facebook.com")
                || low.contains("disqus")
                || low.contains("challenges.cloudflare")
                || low.starts_with("about:")
            {
                continue;
            }
            if let Some(ref b) = base {
                if let Ok(joined) = b.join(raw) {
                    return Some(joined.to_string());
                }
            }
            if raw.starts_with("http://") || raw.starts_with("https://") {
                return Some(raw.to_string());
            }
        }
        None
    }
}

/// Decodes Dean Edwards `eval(function(p,a,c,k,e,d)...('payload',radix,count,'dict'.split('|')))`
/// used by Kwik (AnimePahe), Streamwish, Filemoon, and similar video embeds.
pub fn unpack_dean_edwards(input: &str) -> Option<String> {
    let re = Regex::new(
        r#"(?s)return\s+p\}\('((?:\\'|[^'])*)',\s*(\d+)\s*,\s*(\d+)\s*,\s*'([^']*)'\.split\('\|'\)"#,
    )
    .ok()?;
    let mut combined = String::new();
    for caps in re.captures_iter(input) {
        let payload = caps.get(1)?.as_str().replace("\\'", "'");
        let radix: usize = caps.get(2)?.as_str().parse().ok()?;
        let symtab: Vec<&str> = caps.get(4)?.as_str().split('|').collect();
        if !(2..=62).contains(&radix) || symtab.is_empty() {
            continue;
        }
        let word_re = Regex::new(r"\b([0-9A-Za-z]+)\b").ok()?;
        let unpacked = word_re.replace_all(&payload, |w: &regex::Captures<'_>| {
            let tok = &w[1];
            if let Some(idx) = decode_base_n(tok, radix) {
                if let Some(rep) = symtab.get(idx).copied().filter(|s| !s.is_empty()) {
                    return rep.to_string();
                }
            }
            tok.to_string()
        });
        combined.push_str(&unpacked);
        combined.push('\n');
    }
    if combined.is_empty() {
        None
    } else {
        Some(combined)
    }
}

fn decode_base_n(s: &str, radix: usize) -> Option<usize> {
    let mut acc: usize = 0;
    for b in s.bytes() {
        let d = match b {
            b'0'..=b'9' => (b - b'0') as usize,
            b'a'..=b'z' => (b - b'a' + 10) as usize,
            b'A'..=b'Z' => (b - b'A' + 36) as usize,
            _ => return None,
        };
        if d >= radix {
            return None;
        }
        acc = acc.checked_mul(radix)?.checked_add(d)?;
    }
    Some(acc)
}
