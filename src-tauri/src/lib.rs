mod inspector_js;
mod repo_server;

use aniyomi_android_builder::{
    adb_devices as builder_adb_devices, adb_install_apk, build_extension as builder_build_extension,
    inspect_toolchain, load_repo_status, remove_from_repo, BuildOptions, BuildResult, RepoStatus,
    ToolchainReport,
};
use aniyomi_blueprint::{Blueprint, TargetFormat, ValidationReport};
use aniyomi_codegen::{generate_android_project, generate_lnreader_js};
use aniyomi_engine::{
    auto_detect_site as engine_auto_detect_site, detect_from_html, friendly_stage_hint,
    BlueprintRunner, CookieEntry, HealthReport, SiteDetectionReport,
};
use repo_server::{start_static_repo_server, RepoServerStatus, RunningRepoServer};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, State, WebviewBuilder, WebviewUrl,
    WebviewWindowBuilder,
};
use url::Url;

const TARGET_WEBVIEW_LABEL: &str = "target-browser";
const BRIDGE_PREFIX: &str = "__ANIYOMI_STUDIO_MSG__:";

#[derive(Default)]
struct StudioState {
    last_url: Mutex<String>,
    repo_server: tokio::sync::Mutex<Option<RunningRepoServer>>,
    dom_tx: Mutex<Option<tokio::sync::oneshot::Sender<(String, String)>>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WebViewBounds {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CodePreviewResponse {
    kind: String,
    files: BTreeMap<String, String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionSyncResponse {
    cookies: Vec<CookieEntry>,
    user_agent: String,
}

#[derive(Debug, Deserialize)]
struct BridgeEnvelope {
    #[serde(rename = "type")]
    kind: String,
    payload: serde_json::Value,
}

#[tauri::command]
fn check_toolchain() -> ToolchainReport {
    inspect_toolchain().0
}

#[tauri::command]
fn validate_blueprint(blueprint: Blueprint) -> ValidationReport {
    blueprint.validate()
}

#[tauri::command]
async fn run_health_check(
    blueprint: Blueprint,
    query: String,
    cookies: Vec<CookieEntry>,
) -> Result<HealthReport, String> {
    let runner = BlueprintRunner::with_reqwest(blueprint, &cookies).map_err(|e| e.to_string())?;
    Ok(runner.health_check(&query).await)
}

#[tauri::command]
async fn preview_stage(
    blueprint: Blueprint,
    stage: String,
    target: Option<String>,
    page: u32,
    cookies: Vec<CookieEntry>,
) -> Result<serde_json::Value, String> {
    let media_type = blueprint.meta.media_type;
    let runner = BlueprintRunner::with_reqwest(blueprint, &cookies).map_err(|e| e.to_string())?;

    let result = match stage.as_str() {
        "popular" => {
            let res = runner.fetch_popular(page).await.map_err(|e| e.to_string())?;
            serde_json::to_value(res).map_err(|e| e.to_string())
        }
        "latest" => {
            let res = runner.fetch_latest(page).await.map_err(|e| e.to_string())?;
            serde_json::to_value(res).map_err(|e| e.to_string())
        }
        "search" => {
            let q = target.unwrap_or_else(|| "one".into());
            let res = runner
                .search(&q, page, &BTreeMap::new())
                .await
                .map_err(|e| e.to_string())?;
            serde_json::to_value(res).map_err(|e| e.to_string())
        }
        "details" => {
            let url = target.ok_or_else(|| "Missing series URL for details".to_string())?;
            let res = runner.fetch_details(&url).await.map_err(|e| e.to_string())?;
            serde_json::to_value(res).map_err(|e| e.to_string())
        }
        "entries" => {
            let url = target.ok_or_else(|| "Missing series URL for entries".to_string())?;
            let res = runner.fetch_entries(&url).await.map_err(|e| e.to_string())?;
            serde_json::to_value(res).map_err(|e| e.to_string())
        }
        "content" => {
            let url = target.ok_or_else(|| "Missing episode/chapter URL".to_string())?;
            match media_type {
                aniyomi_blueprint::MediaType::Anime => {
                    let servers = runner
                        .fetch_anime_servers(&url)
                        .await
                        .unwrap_or_default();
                    let active_srv = servers.iter().find(|s| !s.url.trim().is_empty());
                    let videos = runner
                        .fetch_anime_videos(&url, active_srv)
                        .await
                        .map_err(|e| e.to_string())?;
                    Ok(serde_json::json!({ "servers": servers, "videos": videos }))
                }
                aniyomi_blueprint::MediaType::Manga => {
                    let pages = runner
                        .fetch_manga_pages(&url)
                        .await
                        .map_err(|e| e.to_string())?;
                    serde_json::to_value(pages).map_err(|e| e.to_string())
                }
                aniyomi_blueprint::MediaType::Novel => {
                    let chap = runner
                        .fetch_novel_chapter(&url)
                        .await
                        .map_err(|e| e.to_string())?;
                    serde_json::to_value(chap).map_err(|e| e.to_string())
                }
            }
        }
        other => Err(format!("Unknown preview stage: {other}")),
    };
    result.map_err(|err| format!("{err}\nTip: {}", friendly_stage_hint(&stage, &err)))
}

fn normalize_target_url(raw: &str) -> Result<Url, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Enter a website URL first.".into());
    }
    let with_scheme = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    Url::parse(&with_scheme).map_err(|e| format!("Invalid URL `{trimmed}`: {e}"))
}

#[tauri::command]
async fn auto_detect_site(
    app: AppHandle,
    state: State<'_, StudioState>,
    url: String,
    user_agent: Option<String>,
    cookies: Vec<CookieEntry>,
) -> Result<SiteDetectionReport, String> {
    let parsed = normalize_target_url(&url)?;

    // If the embedded browser is open on this exact page (or redirected from root), scan the live rendered DOM first
    if let Some(wv) = app.get_webview(TARGET_WEBVIEW_LABEL) {
        let same_page = wv
            .url()
            .ok()
            .map(|wv_u| {
                let same_host = wv_u
                    .host_str()
                    .zip(parsed.host_str())
                    .map(|(a, b)| a.eq_ignore_ascii_case(b))
                    .unwrap_or(false);
                let parsed_is_root = parsed.path() == "/" || parsed.path().is_empty();
                let same_path = wv_u.path().trim_end_matches('/') == parsed.path().trim_end_matches('/');
                same_host && (same_path || parsed_is_root)
            })
            .unwrap_or(false);

        if same_page {
            let (tx, rx) = tokio::sync::oneshot::channel();
            {
                let mut guard = state.dom_tx.lock().unwrap();
                *guard = Some(tx);
            }
            if wv
                .eval("window.__studioRequestDomSnapshot && window.__studioRequestDomSnapshot();")
                .is_ok()
            {
                if let Ok(Ok((dom_url, dom_html))) =
                    tokio::time::timeout(std::time::Duration::from_millis(2500), rx).await
                {
                    if dom_html.len() > 200 {
                        let report = detect_from_html(&dom_url, &dom_html, 200);
                        if report.matched_cards_count > 0 || !report.challenge_detected {
                            return Ok(report);
                        }
                    }
                }
            }
            let _ = state.dom_tx.lock().unwrap().take();
        }
    }

    engine_auto_detect_site(parsed.as_str(), user_agent.as_deref(), &cookies)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn generate_code_preview(
    blueprint: Blueprint,
    target: TargetFormat,
) -> Result<CodePreviewResponse, String> {
    if target == TargetFormat::LnReaderJs {
        let js = generate_lnreader_js(&blueprint).map_err(|e| e.to_string())?;
        let mut files = BTreeMap::new();
        files.insert("plugin.js".into(), js);
        return Ok(CodePreviewResponse {
            kind: "js".into(),
            files,
        });
    }
    let (_, tools) = inspect_toolchain();
    let sdk = tools.compile_sdk.unwrap_or(34);
    let proj = generate_android_project(&blueprint, target, sdk).map_err(|e| e.to_string())?;
    Ok(CodePreviewResponse {
        kind: "kotlin".into(),
        files: proj.files,
    })
}

#[tauri::command]
async fn build_extension(
    app: AppHandle,
    blueprint: Blueprint,
    target: TargetFormat,
    release: bool,
    icon_override: Option<String>,
) -> Result<BuildResult, String> {
    let base_dir = app
        .path()
        .app_local_data_dir()
        .unwrap_or_else(|_| std::env::temp_dir().join("XStudio"));
    let opts = BuildOptions {
        work_dir: base_dir.join("build-cache").join(&blueprint.meta.id),
        out_dir: base_dir.join("dist"),
        keystore_path: None,
        icon_override: icon_override.map(PathBuf::from),
        release,
    };

    tokio::task::spawn_blocking(move || builder_build_extension(&blueprint, target, &opts))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn adb_devices() -> Result<Vec<String>, String> {
    builder_adb_devices().map_err(|e| e.to_string())
}

#[tauri::command]
fn adb_install(apk_path: String, serial: Option<String>) -> Result<String, String> {
    adb_install_apk(&PathBuf::from(apk_path), serial.as_deref()).map_err(|e| e.to_string())
}

fn studio_repo_dir(app: &AppHandle) -> PathBuf {
    app.path()
        .app_local_data_dir()
        .unwrap_or_else(|_| std::env::temp_dir().join("XStudio"))
        .join("dist")
        .join("repo")
}

#[tauri::command]
fn get_repo_status(app: AppHandle) -> Result<RepoStatus, String> {
    load_repo_status(&studio_repo_dir(&app)).map_err(|e| e.to_string())
}

#[tauri::command]
fn remove_repo_entry(app: AppHandle, pkg_or_id: String) -> Result<RepoStatus, String> {
    remove_from_repo(&studio_repo_dir(&app), &pkg_or_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn read_repo_index_json(app: AppHandle, kind: String) -> Result<String, String> {
    let repo_dir = studio_repo_dir(&app);
    let path = if kind == "plugins" {
        repo_dir.join("plugins.min.json")
    } else {
        repo_dir.join("index.min.json")
    };
    if !path.is_file() {
        return Ok("[]".into());
    }
    std::fs::read_to_string(path).map_err(|e| e.to_string())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SourceExportResult {
    export_dir: String,
    kind: String,
    file_count: usize,
}

#[tauri::command]
fn export_generated_source(
    app: AppHandle,
    blueprint: Blueprint,
    target: TargetFormat,
    dest_dir: Option<String>,
) -> Result<SourceExportResult, String> {
    let base_dir = app
        .path()
        .app_local_data_dir()
        .unwrap_or_else(|_| std::env::temp_dir().join("XStudio"));
    let slug: String = blueprint
        .meta
        .name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let slug = if slug.is_empty() { "extension".into() } else { slug };

    let export_root = dest_dir
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| base_dir.join("dist").join("exported-source").join(&slug));

    std::fs::create_dir_all(&export_root).map_err(|e| e.to_string())?;
    let icon_path = blueprint.meta.icon_path.as_deref().map(std::path::Path::new);

    if target == TargetFormat::LnReaderJs {
        let js = generate_lnreader_js(&blueprint).map_err(|e| e.to_string())?;
        let js_file = export_root.join(format!("{slug}.js"));
        std::fs::write(&js_file, js).map_err(|e| e.to_string())?;
        let icon_file = export_root.join(format!("{slug}.icon.png"));
        aniyomi_android_builder::icons::generate_lnreader_icon(
            icon_path,
            blueprint.meta.media_type,
            &icon_file,
        )
        .map_err(|e| e.to_string())?;
        return Ok(SourceExportResult {
            export_dir: export_root.display().to_string(),
            kind: "js".into(),
            file_count: 2,
        });
    }

    let (_, tools) = inspect_toolchain();
    let sdk = tools.compile_sdk.unwrap_or(34);
    let proj = generate_android_project(&blueprint, target, sdk).map_err(|e| e.to_string())?;
    let file_count = proj.files.len();
    for (rel, content) in &proj.files {
        let dest = export_root.join(rel);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&dest, content).map_err(|e| e.to_string())?;
    }
    let res_dir = export_root.join("app").join("src").join("main").join("res");
    aniyomi_android_builder::icons::generate_android_icons(
        icon_path,
        blueprint.meta.media_type,
        &res_dir,
    )
    .map_err(|e| e.to_string())?;

    Ok(SourceExportResult {
        export_dir: export_root.display().to_string(),
        kind: "kotlin".into(),
        file_count,
    })
}

#[tauri::command]
fn open_folder(path: String) -> Result<(), String> {
    let target = PathBuf::from(&path);
    let dir = if target.is_file() {
        target.parent().unwrap_or(&target).to_path_buf()
    } else {
        target
    };
    if !dir.exists() {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(&dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn start_repo_server(
    app: AppHandle,
    state: State<'_, StudioState>,
    port: Option<u16>,
) -> Result<RepoServerStatus, String> {
    let mut guard = state.repo_server.lock().await;
    if let Some(existing) = guard.as_ref() {
        return Ok(existing.status.clone());
    }
    let repo_dir = studio_repo_dir(&app);
    let srv = start_static_repo_server(repo_dir, port.unwrap_or(8787)).await?;
    let st = srv.status.clone();
    *guard = Some(srv);
    Ok(st)
}

#[tauri::command]
async fn stop_repo_server(state: State<'_, StudioState>) -> Result<RepoServerStatus, String> {
    let mut guard = state.repo_server.lock().await;
    if let Some(mut srv) = guard.take() {
        srv.stop();
    }
    Ok(RepoServerStatus {
        running: false,
        port: 0,
        lan_ip: String::new(),
        aniyomi_repo_url: String::new(),
        lnreader_repo_url: String::new(),
        local_url: String::new(),
    })
}

#[tauri::command]
async fn get_repo_server_status(state: State<'_, StudioState>) -> Result<RepoServerStatus, String> {
    let guard = state.repo_server.lock().await;
    if let Some(srv) = guard.as_ref() {
        return Ok(srv.status.clone());
    }
    Ok(RepoServerStatus {
        running: false,
        port: 0,
        lan_ip: String::new(),
        aniyomi_repo_url: String::new(),
        lnreader_repo_url: String::new(),
        local_url: String::new(),
    })
}

fn handle_bridge_title(app: &AppHandle, title: &str) {
    if let Some(raw_json) = title.strip_prefix(BRIDGE_PREFIX) {
        if let Ok(env) = serde_json::from_str::<BridgeEnvelope>(raw_json) {
            match env.kind.as_str() {
                "pick" => {
                    let _ = app.emit("studio://element-picked", env.payload);
                }
                "net" => {
                    let _ = app.emit("studio://network-captured", env.payload);
                }
                "dom" => {
                    let u = env
                        .payload
                        .get("url")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let h = env
                        .payload
                        .get("html")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    if let Some(tx) = app.state::<StudioState>().dom_tx.lock().unwrap().take() {
                        let _ = tx.send((u, h));
                    }
                }
                _ => {}
            }
        }
    }
}

#[tauri::command]
async fn open_target_browser(
    app: AppHandle,
    state: State<'_, StudioState>,
    url: String,
    bounds: WebViewBounds,
    user_agent: Option<String>,
    popout: Option<bool>,
) -> Result<(), String> {
    let parsed = normalize_target_url(&url)?;
    *state.last_url.lock().unwrap() = parsed.to_string();

    if popout == Some(true) {
        if let Some(existing) = app.get_webview(TARGET_WEBVIEW_LABEL) {
            let _ = existing.close();
        }
    } else if let Some(existing) = app.get_webview(TARGET_WEBVIEW_LABEL) {
        existing.navigate(parsed).map_err(|e| e.to_string())?;
        if app.get_webview_window(TARGET_WEBVIEW_LABEL).is_none() {
            let _ = existing.set_position(LogicalPosition::new(bounds.x.max(0.0), bounds.y.max(0.0)));
            let _ = existing.set_size(LogicalSize::new(bounds.width.max(200.0), bounds.height.max(200.0)));
        }
        let _ = existing.set_focus();
        return Ok(());
    }

    let ua = user_agent
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36".into()
        });

    if popout != Some(true) {
        if let Some(window) = app.get_window("main") {
            let app_for_title = app.clone();
            let app_for_nav = app.clone();
            let builder = WebviewBuilder::new(TARGET_WEBVIEW_LABEL, WebviewUrl::External(parsed.clone()))
                .initialization_script(inspector_js::TARGET_WEBVIEW_INIT_JS)
                .user_agent(&ua)
                .on_document_title_changed(move |_wv, title| {
                    handle_bridge_title(&app_for_title, &title);
                })
                .on_navigation(move |nav_url| {
                    let _ = app_for_nav.emit("studio://browser-navigated", nav_url.to_string());
                    true
                });

            if let Ok(wv) = window.add_child(
                builder,
                LogicalPosition::new(bounds.x.max(0.0), bounds.y.max(0.0)),
                LogicalSize::new(bounds.width.max(200.0), bounds.height.max(200.0)),
            ) {
                let _ = wv.set_focus();
                return Ok(());
            }
        }
    }

    // Dedicated browser window (used for Pop Out or automatic fallback if child WebView cannot attach)
    let app_for_title = app.clone();
    let app_for_nav = app.clone();
    let win_builder = WebviewWindowBuilder::new(&app, TARGET_WEBVIEW_LABEL, WebviewUrl::External(parsed))
        .title("XStudio Browser")
        .inner_size(980.0, 740.0)
        .initialization_script(inspector_js::TARGET_WEBVIEW_INIT_JS)
        .user_agent(&ua)
        .on_document_title_changed(move |_wv, title| {
            handle_bridge_title(&app_for_title, &title);
        })
        .on_navigation(move |nav_url| {
            let _ = app_for_nav.emit("studio://browser-navigated", nav_url.to_string());
            true
        });

    let win = win_builder.build().map_err(|e| e.to_string())?;
    let _ = win.set_focus();
    Ok(())
}

#[tauri::command]
async fn resize_target_browser(app: AppHandle, bounds: WebViewBounds) -> Result<(), String> {
    if app.get_webview_window(TARGET_WEBVIEW_LABEL).is_some() {
        return Ok(());
    }
    if let Some(wv) = app.get_webview(TARGET_WEBVIEW_LABEL) {
        wv.set_position(LogicalPosition::new(bounds.x.max(0.0), bounds.y.max(0.0)))
            .map_err(|e| e.to_string())?;
        wv.set_size(LogicalSize::new(bounds.width.max(0.0), bounds.height.max(0.0)))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn navigate_target_browser(
    app: AppHandle,
    state: State<'_, StudioState>,
    url: String,
) -> Result<(), String> {
    let parsed = normalize_target_url(&url)?;
    let wv = app
        .get_webview(TARGET_WEBVIEW_LABEL)
        .ok_or_else(|| "Target browser is not open".to_string())?;
    *state.last_url.lock().unwrap() = parsed.to_string();
    wv.navigate(parsed).map_err(|e| e.to_string())
}

#[tauri::command]
async fn target_browser_back(app: AppHandle) -> Result<(), String> {
    if let Some(wv) = app.get_webview(TARGET_WEBVIEW_LABEL) {
        wv.eval("window.history.back()").map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn target_browser_forward(app: AppHandle) -> Result<(), String> {
    if let Some(wv) = app.get_webview(TARGET_WEBVIEW_LABEL) {
        wv.eval("window.history.forward()")
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn target_browser_reload(app: AppHandle) -> Result<(), String> {
    if let Some(wv) = app.get_webview(TARGET_WEBVIEW_LABEL) {
        wv.eval("window.location.reload()")
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn close_target_browser(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window(TARGET_WEBVIEW_LABEL) {
        win.close().map_err(|e| e.to_string())?;
    } else if let Some(wv) = app.get_webview(TARGET_WEBVIEW_LABEL) {
        wv.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn set_picker_mode(app: AppHandle, enabled: bool, target_field: String) -> Result<(), String> {
    if let Some(wv) = app.get_webview(TARGET_WEBVIEW_LABEL) {
        let field_lit = serde_json::to_string(&target_field).unwrap_or_else(|_| "\"\"".into());
        let js = format!("window.__studioSetPicker && window.__studioSetPicker({enabled}, {field_lit});");
        wv.eval(&js).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn sync_browser_session(app: AppHandle, url: String) -> Result<SessionSyncResponse, String> {
    let parsed = normalize_target_url(&url)?;
    let wv = app
        .get_webview(TARGET_WEBVIEW_LABEL)
        .ok_or_else(|| "Target browser is not open".to_string())?;
    let raw_cookies = wv.cookies_for_url(parsed.clone()).map_err(|e| e.to_string())?;

    let cookies = raw_cookies
        .into_iter()
        .map(|c| CookieEntry {
            url: format!(
                "{}://{}",
                parsed.scheme(),
                c.domain().unwrap_or_else(|| parsed.host_str().unwrap_or(""))
            ),
            name: c.name().to_string(),
            value: c.value().to_string(),
        })
        .collect();

    Ok(SessionSyncResponse {
        cookies,
        user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36".into(),
    })
}

pub fn run() {
    tauri::Builder::default()
        .manage(StudioState::default())
        .invoke_handler(tauri::generate_handler![
            check_toolchain,
            validate_blueprint,
            run_health_check,
            preview_stage,
            auto_detect_site,
            generate_code_preview,
            build_extension,
            adb_devices,
            adb_install,
            get_repo_status,
            remove_repo_entry,
            read_repo_index_json,
            export_generated_source,
            open_folder,
            start_repo_server,
            stop_repo_server,
            get_repo_server_status,
            open_target_browser,
            resize_target_browser,
            navigate_target_browser,
            target_browser_back,
            target_browser_forward,
            target_browser_reload,
            close_target_browser,
            set_picker_mode,
            sync_browser_session,
        ])
        .run(tauri::generate_context!())
        .expect("error while running XStudio");
}
