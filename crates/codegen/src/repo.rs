use aniyomi_blueprint::{Blueprint, MediaType, TargetFormat};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AniyomiRepoEntry {
    pub name: String,
    pub pkg: String,
    pub apk: String,
    pub lang: String,
    pub code: u32,
    pub version: String,
    pub nsfw: u8,
    pub sources: Vec<AniyomiRepoSource>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AniyomiRepoSource {
    pub name: String,
    pub lang: String,
    pub id: String,
    pub base_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LnReaderPluginIndexEntry {
    pub id: String,
    pub name: String,
    pub site: String,
    pub lang: String,
    pub version: String,
    pub url: String,
    pub icon_url: String,
}

pub fn build_aniyomi_repo_entry(bp: &Blueprint, apk_filename: &str, lib_version_prefix: &str) -> AniyomiRepoEntry {
    let source_id = deterministic_source_id(&bp.meta.name, &bp.meta.lang).to_string();
    AniyomiRepoEntry {
        name: format!("XStudio: {}", bp.meta.name),
        pkg: bp.meta.id.clone(),
        apk: apk_filename.to_string(),
        lang: bp.meta.lang.clone(),
        code: bp.meta.version_code,
        version: format!("{lib_version_prefix}.{}", bp.meta.version_code),
        nsfw: u8::from(bp.meta.nsfw),
        sources: vec![AniyomiRepoSource {
            name: bp.meta.name.clone(),
            lang: bp.meta.lang.clone(),
            id: source_id,
            base_url: bp.meta.base_url.clone(),
        }],
    }
}

pub fn build_lnreader_index_entry(
    bp: &Blueprint,
    plugin_url: &str,
    icon_url: &str,
) -> LnReaderPluginIndexEntry {
    LnReaderPluginIndexEntry {
        id: bp.meta.id.clone(),
        name: bp.meta.name.clone(),
        site: bp.meta.base_url.clone(),
        lang: full_language_name(&bp.meta.lang).to_string(),
        version: format!("1.0.{}", bp.meta.version_code),
        url: plugin_url.to_string(),
        icon_url: icon_url.to_string(),
    }
}

pub fn resolve_default_targets(bp: &Blueprint) -> Vec<TargetFormat> {
    if !bp.meta.target_formats.is_empty() {
        return bp.meta.target_formats.clone();
    }
    match bp.meta.media_type {
        MediaType::Anime => vec![TargetFormat::AniyomiApk],
        MediaType::Manga => vec![TargetFormat::MihonApk],
        MediaType::Novel => vec![TargetFormat::LnReaderJs],
    }
}

/// FNV-1a / MD5-like stable 63-bit positive source ID matching Tachiyomi/Aniyomi convention.
pub fn deterministic_source_id(name: &str, lang: &str) -> u64 {
    let key = format!("{}/{}/1", name.to_lowercase(), lang.to_lowercase());
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in key.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash & 0x7fff_ffff_ffff_ffff
}

pub fn full_language_name(code: &str) -> &'static str {
    match code.to_lowercase().as_str() {
        "en" | "en-us" | "en-gb" => "English",
        "ja" | "jp" => "Japanese",
        "ko" | "kr" => "Korean",
        "zh" | "zh-cn" | "zh-tw" => "Chinese",
        "es" | "es-419" => "Spanish",
        "pt" | "pt-br" => "Portuguese",
        "fr" => "French",
        "de" => "German",
        "id" => "Indonesian",
        "vi" => "Vietnamese",
        "ru" => "Russian",
        "ar" => "Arabic",
        "tr" => "Turkish",
        "it" => "Italian",
        "pl" => "Polish",
        _ => "English",
    }
}

/// Insert or replace an Aniyomi/Kuukiyomi/Mihon extension entry by `pkg`, keeping deterministic order.
pub fn upsert_aniyomi_repo(mut entries: Vec<AniyomiRepoEntry>, entry: AniyomiRepoEntry) -> Vec<AniyomiRepoEntry> {
    if let Some(existing) = entries.iter_mut().find(|e| e.pkg == entry.pkg) {
        *existing = entry;
    } else {
        entries.push(entry);
    }
    entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.pkg.cmp(&b.pkg)));
    entries
}

/// Insert or replace an LNReader/Tadami plugin entry by `id`, keeping deterministic order.
pub fn upsert_lnreader_repo(
    mut entries: Vec<LnReaderPluginIndexEntry>,
    entry: LnReaderPluginIndexEntry,
) -> Vec<LnReaderPluginIndexEntry> {
    if let Some(existing) = entries.iter_mut().find(|e| e.id == entry.id) {
        *existing = entry;
    } else {
        entries.push(entry);
    }
    entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)));
    entries
}
