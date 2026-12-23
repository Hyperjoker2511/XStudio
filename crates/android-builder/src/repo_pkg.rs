use crate::error::BuilderError;
use crate::icons::generate_square_icon;
use aniyomi_blueprint::{Blueprint, MediaType, TargetFormat};
use aniyomi_codegen::{
    build_aniyomi_repo_entry, build_lnreader_index_entry, upsert_aniyomi_repo,
    upsert_lnreader_repo, AniyomiRepoEntry, LnReaderPluginIndexEntry,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoStatus {
    pub repo_dir: String,
    pub index_min_json_path: String,
    pub plugins_min_json_path: String,
    pub apk_entries: Vec<AniyomiRepoEntry>,
    pub lnreader_entries: Vec<LnReaderPluginIndexEntry>,
}

pub fn load_repo_status(repo_dir: &Path) -> Result<RepoStatus, BuilderError> {
    let index_min_path = repo_dir.join("index.min.json");
    let plugins_min_path = repo_dir.join("plugins.min.json");

    let apk_entries: Vec<AniyomiRepoEntry> = if index_min_path.is_file() {
        let raw = fs::read_to_string(&index_min_path)?;
        serde_json::from_str(&raw).unwrap_or_default()
    } else {
        Vec::new()
    };

    let lnreader_entries: Vec<LnReaderPluginIndexEntry> = if plugins_min_path.is_file() {
        let raw = fs::read_to_string(&plugins_min_path)?;
        serde_json::from_str(&raw).unwrap_or_default()
    } else {
        Vec::new()
    };

    Ok(RepoStatus {
        repo_dir: repo_dir.display().to_string(),
        index_min_json_path: index_min_path.display().to_string(),
        plugins_min_json_path: plugins_min_path.display().to_string(),
        apk_entries,
        lnreader_entries,
    })
}

/// Package a built extension artifact (.apk or .js) into a standard
/// Aniyomi / Kuukiyomi / Mihon / LNReader repository directory.
pub fn register_build_in_repo(
    bp: &Blueprint,
    target: TargetFormat,
    artifact_path: &Path,
    icon_override: Option<&Path>,
    repo_dir: &Path,
    public_base_url: Option<&str>,
) -> Result<RepoStatus, BuilderError> {
    fs::create_dir_all(repo_dir)?;
    let mut status = load_repo_status(repo_dir)?;

    let icon_path = icon_override.or_else(|| bp.meta.icon_path.as_deref().map(Path::new));
    let base_prefix = public_base_url
        .map(|s| s.trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty());

    if target == TargetFormat::LnReaderJs {
        let plugins_dir = repo_dir.join("plugins");
        let icons_dir = plugins_dir.join("icons");
        fs::create_dir_all(&icons_dir)?;

        let filename = artifact_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("plugin.js")
            .to_string();
        let dest_js = plugins_dir.join(&filename);
        if artifact_path != dest_js {
            fs::copy(artifact_path, &dest_js)?;
        }

        let icon_name = format!("{}.png", filename.trim_end_matches(".js"));
        let dest_icon = icons_dir.join(&icon_name);
        generate_square_icon(icon_path, bp.meta.media_type, 96, &dest_icon)?;

        let plugin_url = match &base_prefix {
            Some(base) => format!("{base}/plugins/{filename}"),
            None => format!("plugins/{filename}"),
        };
        let icon_url = match &base_prefix {
            Some(base) => format!("{base}/plugins/icons/{icon_name}"),
            None => format!("plugins/icons/{icon_name}"),
        };

        let entry = build_lnreader_index_entry(bp, &plugin_url, &icon_url);
        status.lnreader_entries = upsert_lnreader_repo(status.lnreader_entries, entry);
        write_repo_files(repo_dir, &status.apk_entries, &status.lnreader_entries)?;
    } else {
        let apk_dir = repo_dir.join("apk");
        let icon_dir = repo_dir.join("icon");
        fs::create_dir_all(&apk_dir)?;
        fs::create_dir_all(&icon_dir)?;

        let apk_filename = artifact_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("extension.apk")
            .to_string();
        let dest_apk = apk_dir.join(&apk_filename);
        if artifact_path != dest_apk {
            fs::copy(artifact_path, &dest_apk)?;
        }

        let dest_icon = icon_dir.join(format!("{}.png", bp.meta.id));
        generate_square_icon(icon_path, bp.meta.media_type, 192, &dest_icon)?;

        let prefix = match target {
            TargetFormat::AniyomiApk if bp.meta.media_type == MediaType::Anime => "14",
            _ => "1.4",
        };
        let entry = build_aniyomi_repo_entry(bp, &apk_filename, prefix);
        status.apk_entries = upsert_aniyomi_repo(status.apk_entries, entry);
        write_repo_files(repo_dir, &status.apk_entries, &status.lnreader_entries)?;
    }

    load_repo_status(repo_dir)
}

pub fn remove_from_repo(repo_dir: &Path, pkg_or_id: &str) -> Result<RepoStatus, BuilderError> {
    let mut status = load_repo_status(repo_dir)?;
    status.apk_entries.retain(|e| {
        if e.pkg == pkg_or_id {
            let _ = fs::remove_file(repo_dir.join("apk").join(&e.apk));
            let _ = fs::remove_file(repo_dir.join("icon").join(format!("{}.png", e.pkg)));
            false
        } else {
            true
        }
    });
    status.lnreader_entries.retain(|e| e.id != pkg_or_id);
    write_repo_files(repo_dir, &status.apk_entries, &status.lnreader_entries)?;
    load_repo_status(repo_dir)
}

fn write_repo_files(
    repo_dir: &Path,
    apk_entries: &[AniyomiRepoEntry],
    lnreader_entries: &[LnReaderPluginIndexEntry],
) -> Result<(), BuilderError> {
    fs::write(
        repo_dir.join("index.min.json"),
        serde_json::to_string(apk_entries)?,
    )?;
    fs::write(
        repo_dir.join("index.json"),
        serde_json::to_string_pretty(apk_entries)?,
    )?;
    fs::write(
        repo_dir.join("plugins.min.json"),
        serde_json::to_string(lnreader_entries)?,
    )?;
    fs::write(
        repo_dir.join("plugins.json"),
        serde_json::to_string_pretty(lnreader_entries)?,
    )?;

    let readme = format!(
        "# XStudio Extension Repository\n\n\
         Host this folder on GitHub Pages, Cloudflare Pages, Netlify, or any static HTTP server.\n\n\
         - **Aniyomi / Kuukiyomi / Mihon Repo URL**: `<your-host-url>/index.min.json` ({} APK extension(s))\n\
         - **LNReader / Tadami Repo URL**: `<your-host-url>/plugins.min.json` ({} JS plugin(s))\n",
        apk_entries.len(),
        lnreader_entries.len()
    );
    fs::write(repo_dir.join("README.md"), readme)?;
    Ok(())
}
