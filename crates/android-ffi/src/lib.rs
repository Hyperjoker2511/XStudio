use aniyomi_blueprint::{
    example_anime_blueprint, example_manga_blueprint, example_novel_blueprint, Blueprint,
    MediaType, TargetFormat,
};
use aniyomi_codegen::{generate_android_project, generate_lnreader_js};
use aniyomi_engine::{
    auto_detect_site, detect_from_html, friendly_stage_hint, BlueprintRunner, CookieEntry,
};
use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use serde::Serialize;
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::OnceLock;
use tokio::runtime::Runtime;

fn runtime() -> &'static Runtime {
    static RT: OnceLock<Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("failed to build Tokio runtime for XStudio Android")
    })
}

#[derive(Serialize)]
struct FfiResponse<T: Serialize> {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

fn ok_json<T: Serialize>(data: T) -> String {
    serde_json::to_string(&FfiResponse {
        ok: true,
        data: Some(data),
        error: None,
    })
    .unwrap_or_else(|e| err_json(e.to_string()))
}

fn err_json(msg: impl Into<String>) -> String {
    serde_json::to_string(&FfiResponse::<serde_json::Value> {
        ok: false,
        data: None,
        error: Some(msg.into()),
    })
    .unwrap_or_else(|_| r#"{"ok":false,"error":"Serialization failure"}"#.into())
}

fn run_safe(f: impl FnOnce() -> Result<String, String>) -> String {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(json)) => json,
        Ok(Err(e)) => err_json(e),
        Err(_) => err_json("Unexpected panic inside XStudio Rust core"),
    }
}

pub fn core_version() -> String {
    ok_json(serde_json::json!({
        "name": "XStudio Core",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

pub fn core_starter_blueprint(media_type_str: &str) -> Result<String, String> {
    let mut bp = match media_type_str.trim().to_lowercase().as_str() {
        "manga" => example_manga_blueprint(),
        "novel" => example_novel_blueprint(),
        _ => {
            let mut anime = example_anime_blueprint();
            if let Some(pop) = anime.feeds.popular.clone() {
                anime.feeds.search = Some(aniyomi_blueprint::SearchConfig {
                    pipeline: vec![
                        aniyomi_blueprint::PipelineStep::HttpRequest {
                            id: None,
                            method: aniyomi_blueprint::HttpMethod::Get,
                            url: "{{baseUrl}}/search?q={{urlEncodedQuery}}&page={{page}}".into(),
                            query: BTreeMap::new(),
                            headers: BTreeMap::new(),
                            body: aniyomi_blueprint::RequestBody::None,
                            save_as: "html".into(),
                        },
                        aniyomi_blueprint::PipelineStep::ExtractHtml {
                            id: None,
                            source_var: "html".into(),
                            item_selector: Some("div.anime-card".into()),
                            fields: BTreeMap::new(),
                            single_field: None,
                            save_as: "items".into(),
                        },
                    ],
                    items_var: "items".into(),
                    has_next_selector: pop.has_next_selector,
                    has_next_json_path: None,
                    pagination: pop.pagination,
                    fields: pop.fields,
                    filters: Vec::new(),
                });
            }
            anime
        }
    };
    let _ = &mut bp;
    Ok(ok_json(bp))
}

pub fn core_validate_blueprint(blueprint_json: &str) -> Result<String, String> {
    let bp: Blueprint =
        serde_json::from_str(blueprint_json).map_err(|e| format!("Invalid blueprint JSON: {e}"))?;
    Ok(ok_json(bp.validate()))
}

pub fn core_auto_detect_html(url: &str, html: &str, status: u16) -> Result<String, String> {
    let report = detect_from_html(url, html, status);
    Ok(ok_json(report))
}

pub fn core_auto_detect_url(
    url: &str,
    user_agent: &str,
    cookies_json: &str,
) -> Result<String, String> {
    let cookies: Vec<CookieEntry> = if cookies_json.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(cookies_json).unwrap_or_default()
    };
    let ua = if user_agent.trim().is_empty() {
        None
    } else {
        Some(user_agent)
    };
    let report = runtime()
        .block_on(auto_detect_site(url, ua, &cookies))
        .map_err(|e| e.to_string())?;
    Ok(ok_json(report))
}

pub fn core_preview_stage(
    blueprint_json: &str,
    stage: &str,
    target: &str,
    page: u32,
    cookies_json: &str,
) -> Result<String, String> {
    let bp: Blueprint =
        serde_json::from_str(blueprint_json).map_err(|e| format!("Invalid blueprint JSON: {e}"))?;
    let cookies: Vec<CookieEntry> = if cookies_json.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(cookies_json).unwrap_or_default()
    };
    let target_opt = if target.trim().is_empty() {
        None
    } else {
        Some(target.trim().to_string())
    };
    let media_type = bp.meta.media_type;
    let runner = BlueprintRunner::with_reqwest(bp, &cookies).map_err(|e| e.to_string())?;
    let page_num = page.max(1);

    let result: Result<serde_json::Value, String> = runtime().block_on(async {
        match stage.trim() {
            "popular" => {
                let res = runner
                    .fetch_popular(page_num)
                    .await
                    .map_err(|e| e.to_string())?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
            "latest" => {
                let res = runner
                    .fetch_latest(page_num)
                    .await
                    .map_err(|e| e.to_string())?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
            "search" => {
                let q = target_opt.unwrap_or_else(|| "one".into());
                let res = runner
                    .search(&q, page_num, &BTreeMap::new())
                    .await
                    .map_err(|e| e.to_string())?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
            "details" => {
                let url = target_opt.ok_or_else(|| "Missing series URL for details".to_string())?;
                let res = runner
                    .fetch_details(&url)
                    .await
                    .map_err(|e| e.to_string())?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
            "entries" => {
                let url = target_opt.ok_or_else(|| "Missing series URL for entries".to_string())?;
                let res = runner
                    .fetch_entries(&url)
                    .await
                    .map_err(|e| e.to_string())?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
            "content" => {
                let url =
                    target_opt.ok_or_else(|| "Missing episode/chapter URL".to_string())?;
                match media_type {
                    MediaType::Anime => {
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
                    MediaType::Manga => {
                        let pages = runner
                            .fetch_manga_pages(&url)
                            .await
                            .map_err(|e| e.to_string())?;
                        serde_json::to_value(pages).map_err(|e| e.to_string())
                    }
                    MediaType::Novel => {
                        let chap = runner
                            .fetch_novel_chapter(&url)
                            .await
                            .map_err(|e| e.to_string())?;
                        serde_json::to_value(chap).map_err(|e| e.to_string())
                    }
                }
            }
            other => Err(format!("Unknown preview stage: {other}")),
        }
    });

    match result {
        Ok(v) => Ok(ok_json(v)),
        Err(err) => Err(format!("{err}\nTip: {}", friendly_stage_hint(stage, &err))),
    }
}

pub fn core_run_health_check(
    blueprint_json: &str,
    search_query: &str,
    cookies_json: &str,
) -> Result<String, String> {
    let bp: Blueprint =
        serde_json::from_str(blueprint_json).map_err(|e| format!("Invalid blueprint JSON: {e}"))?;
    let cookies: Vec<CookieEntry> = if cookies_json.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(cookies_json).unwrap_or_default()
    };
    let q = if search_query.trim().is_empty() {
        "one"
    } else {
        search_query.trim()
    };
    let runner = BlueprintRunner::with_reqwest(bp, &cookies).map_err(|e| e.to_string())?;
    let report = runtime().block_on(runner.health_check(q));
    Ok(ok_json(report))
}

fn parse_target(target_str: &str) -> TargetFormat {
    match target_str.trim().to_lowercase().as_str() {
        "mihon_apk" | "mihon" => TargetFormat::MihonApk,
        "tsundoku_novel_apk" | "tsundoku" => TargetFormat::TsundokuNovelApk,
        "ireader_novel_apk" | "ireader" => TargetFormat::IReaderNovelApk,
        "ln_reader_js" | "lnreader" | "js" => TargetFormat::LnReaderJs,
        _ => TargetFormat::AniyomiApk,
    }
}

pub fn core_generate_lnreader_js(blueprint_json: &str) -> Result<String, String> {
    let bp: Blueprint =
        serde_json::from_str(blueprint_json).map_err(|e| format!("Invalid blueprint JSON: {e}"))?;
    let js = generate_lnreader_js(&bp).map_err(|e| e.to_string())?;
    Ok(ok_json(serde_json::json!({
        "kind": "js",
        "filename": format!("{}.js", bp.meta.name.to_lowercase().replace(|c: char| !c.is_ascii_alphanumeric(), "-")),
        "content": js,
    })))
}

pub fn core_generate_android_project(
    blueprint_json: &str,
    target_str: &str,
    compile_sdk: u32,
) -> Result<String, String> {
    let bp: Blueprint =
        serde_json::from_str(blueprint_json).map_err(|e| format!("Invalid blueprint JSON: {e}"))?;
    let target = parse_target(target_str);
    if target == TargetFormat::LnReaderJs {
        let js = generate_lnreader_js(&bp).map_err(|e| e.to_string())?;
        let mut files = BTreeMap::new();
        files.insert("plugin.js".to_string(), js);
        return Ok(ok_json(serde_json::json!({
            "kind": "js",
            "packageName": bp.meta.id,
            "files": files,
        })));
    }
    let sdk = if compile_sdk >= 31 { compile_sdk } else { 34 };
    let proj = generate_android_project(&bp, target, sdk).map_err(|e| e.to_string())?;
    Ok(ok_json(serde_json::json!({
        "kind": "kotlin",
        "packageName": proj.package_name,
        "files": proj.files,
    })))
}

// ---- JNI Helpers ----

fn get_string(env: &mut JNIEnv, input: &JString) -> String {
    env.get_string(input)
        .map(|s| s.into())
        .unwrap_or_default()
}

fn to_jstring(env: &mut JNIEnv, value: String) -> jstring {
    env.new_string(value)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_xstudio_app_core_XStudioNative_nativeVersion(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    to_jstring(&mut env, core_version())
}

#[no_mangle]
pub extern "system" fn Java_com_xstudio_app_core_XStudioNative_nativeStarterBlueprint(
    mut env: JNIEnv,
    _class: JClass,
    media_type: JString,
) -> jstring {
    let mt = get_string(&mut env, &media_type);
    let out = run_safe(|| core_starter_blueprint(&mt));
    to_jstring(&mut env, out)
}

#[no_mangle]
pub extern "system" fn Java_com_xstudio_app_core_XStudioNative_nativeValidateBlueprint(
    mut env: JNIEnv,
    _class: JClass,
    blueprint_json: JString,
) -> jstring {
    let bp = get_string(&mut env, &blueprint_json);
    let out = run_safe(|| core_validate_blueprint(&bp));
    to_jstring(&mut env, out)
}

#[no_mangle]
pub extern "system" fn Java_com_xstudio_app_core_XStudioNative_nativeAutoDetectHtml(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
    html: JString,
    status: i32,
) -> jstring {
    let u = get_string(&mut env, &url);
    let h = get_string(&mut env, &html);
    let out = run_safe(|| core_auto_detect_html(&u, &h, status.clamp(0, 999) as u16));
    to_jstring(&mut env, out)
}

#[no_mangle]
pub extern "system" fn Java_com_xstudio_app_core_XStudioNative_nativeAutoDetectUrl(
    mut env: JNIEnv,
    _class: JClass,
    url: JString,
    user_agent: JString,
    cookies_json: JString,
) -> jstring {
    let u = get_string(&mut env, &url);
    let ua = get_string(&mut env, &user_agent);
    let c = get_string(&mut env, &cookies_json);
    let out = run_safe(|| core_auto_detect_url(&u, &ua, &c));
    to_jstring(&mut env, out)
}

#[no_mangle]
pub extern "system" fn Java_com_xstudio_app_core_XStudioNative_nativePreviewStage(
    mut env: JNIEnv,
    _class: JClass,
    blueprint_json: JString,
    stage: JString,
    target: JString,
    page: i32,
    cookies_json: JString,
) -> jstring {
    let bp = get_string(&mut env, &blueprint_json);
    let st = get_string(&mut env, &stage);
    let tg = get_string(&mut env, &target);
    let ck = get_string(&mut env, &cookies_json);
    let out = run_safe(|| core_preview_stage(&bp, &st, &tg, page.max(1) as u32, &ck));
    to_jstring(&mut env, out)
}

#[no_mangle]
pub extern "system" fn Java_com_xstudio_app_core_XStudioNative_nativeRunHealthCheck(
    mut env: JNIEnv,
    _class: JClass,
    blueprint_json: JString,
    search_query: JString,
    cookies_json: JString,
) -> jstring {
    let bp = get_string(&mut env, &blueprint_json);
    let q = get_string(&mut env, &search_query);
    let ck = get_string(&mut env, &cookies_json);
    let out = run_safe(|| core_run_health_check(&bp, &q, &ck));
    to_jstring(&mut env, out)
}

#[no_mangle]
pub extern "system" fn Java_com_xstudio_app_core_XStudioNative_nativeGenerateLnReaderJs(
    mut env: JNIEnv,
    _class: JClass,
    blueprint_json: JString,
) -> jstring {
    let bp = get_string(&mut env, &blueprint_json);
    let out = run_safe(|| core_generate_lnreader_js(&bp));
    to_jstring(&mut env, out)
}

#[no_mangle]
pub extern "system" fn Java_com_xstudio_app_core_XStudioNative_nativeGenerateAndroidProject(
    mut env: JNIEnv,
    _class: JClass,
    blueprint_json: JString,
    target: JString,
    compile_sdk: i32,
) -> jstring {
    let bp = get_string(&mut env, &blueprint_json);
    let tgt = get_string(&mut env, &target);
    let out = run_safe(|| core_generate_android_project(&bp, &tgt, compile_sdk.max(31) as u32));
    to_jstring(&mut env, out)
}

pub fn core_seal_github_secret(public_key_b64: &str, secret_value: &str) -> Result<String, String> {
    use base64::Engine as _;
    use crypto_box::PublicKey;
    let pk_bytes = base64::engine::general_purpose::STANDARD
        .decode(public_key_b64.trim())
        .map_err(|e| format!("Invalid GitHub public key base64: {e}"))?;
    let pk_arr: [u8; 32] = pk_bytes
        .try_into()
        .map_err(|_| "GitHub public key must be 32 bytes".to_string())?;
    let pk = PublicKey::from(pk_arr);
    let sealed = pk
        .seal(&mut rand_core::OsRng, secret_value.as_bytes())
        .map_err(|e| format!("Secret encryption failed: {e}"))?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(sealed);
    Ok(ok_json(serde_json::json!({ "encrypted": encoded })))
}

#[no_mangle]
pub extern "system" fn Java_com_xstudio_app_core_XStudioNative_nativeSealGitHubSecret(
    mut env: JNIEnv,
    _class: JClass,
    public_key_base64: JString,
    secret_value: JString,
) -> jstring {
    let pk = get_string(&mut env, &public_key_base64);
    let val = get_string(&mut env, &secret_value);
    let out = run_safe(|| core_seal_github_secret(&pk, &val));
    to_jstring(&mut env, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_core_starter_validate_detect_and_codegen_work() {
        let ver: serde_json::Value = serde_json::from_str(&core_version()).unwrap();
        assert_eq!(ver["ok"], true);

        let anime_env: serde_json::Value =
            serde_json::from_str(&core_starter_blueprint("anime").unwrap()).unwrap();
        assert_eq!(anime_env["ok"], true);
        let anime_bp = serde_json::to_string(&anime_env["data"]).unwrap();

        let val_env: serde_json::Value =
            serde_json::from_str(&core_validate_blueprint(&anime_bp).unwrap()).unwrap();
        assert_eq!(val_env["ok"], true);
        assert_eq!(val_env["data"]["valid"], true);

        let det_env: serde_json::Value = serde_json::from_str(
            &core_auto_detect_html(
                "https://anime.example/home",
                r#"<html><head><title>Demo Anime</title></head><body><div class="anime-card"><a href="/a/1"><img src="/1.jpg"/><h3>One</h3></a></div><div class="anime-card"><a href="/a/2"><img src="/2.jpg"/><h3>Two</h3></a></div><div class="anime-card"><a href="/a/3"><img src="/3.jpg"/><h3>Three</h3></a></div></body></html>"#,
                200,
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(det_env["ok"], true);
        assert_eq!(det_env["data"]["matchedCardsCount"], 3);

        let proj_env: serde_json::Value = serde_json::from_str(
            &core_generate_android_project(&anime_bp, "aniyomi_apk", 34).unwrap(),
        )
        .unwrap();
        assert_eq!(proj_env["ok"], true);
        assert_eq!(proj_env["data"]["kind"], "kotlin");
        assert!(proj_env["data"]["files"].as_object().unwrap().len() >= 5);

        let novel_env: serde_json::Value =
            serde_json::from_str(&core_starter_blueprint("novel").unwrap()).unwrap();
        let novel_bp = serde_json::to_string(&novel_env["data"]).unwrap();
        let js_env: serde_json::Value =
            serde_json::from_str(&core_generate_lnreader_js(&novel_bp).unwrap()).unwrap();
        assert_eq!(js_env["ok"], true);
        assert_eq!(js_env["data"]["kind"], "js");

        // Verify pure-Rust NaCl sealed-box roundtrip for GitHub Actions secret upload
        use base64::Engine as _;
        let sk = crypto_box::SecretKey::generate(&mut rand_core::OsRng);
        let pk_b64 = base64::engine::general_purpose::STANDARD.encode(sk.public_key().as_bytes());
        let sealed_env: serde_json::Value =
            serde_json::from_str(&core_seal_github_secret(&pk_b64, "top-secret-ks-pass").unwrap())
                .unwrap();
        assert_eq!(sealed_env["ok"], true);
        let ct = base64::engine::general_purpose::STANDARD
            .decode(sealed_env["data"]["encrypted"].as_str().unwrap())
            .unwrap();
        let plain = sk.unseal(&ct).unwrap();
        assert_eq!(String::from_utf8(plain).unwrap(), "top-secret-ks-pass");
    }
}
