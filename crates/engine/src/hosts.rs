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
            let re = Regex::new(r#"https?://[^\s"'<>\\]+\.(?:m3u8|mp4|mpd|webm)(?:\?[^\s"'<>\\]*)?"#)?;
            let mut seen = Vec::new();
            let mut out = Vec::new();
            for m in re.find_iter(html_or_js) {
                let found = m.as_str().replace("\\/", "/");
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
        }

        Err(EngineError::Extraction(format!(
            "No built-in direct stream pattern matched for '{url}'"
        )))
    }
}
