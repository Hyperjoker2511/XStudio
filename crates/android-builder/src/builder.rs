use crate::doctor::{default_studio_toolchain_dir, inspect_toolchain};
use crate::error::BuilderError;
use crate::icons::{generate_android_icons, generate_lnreader_icon};
use crate::repo_pkg::register_build_in_repo;
use crate::signing::{
    ensure_keystore, sign_apk, DEFAULT_KEYSTORE_ALIAS, DEFAULT_KEYSTORE_PASS,
};
use aniyomi_blueprint::{Blueprint, MediaType, TargetFormat};
use aniyomi_codegen::{
    build_aniyomi_repo_entry, build_lnreader_index_entry, generate_android_project,
    generate_lnreader_js,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct BuildOptions {
    pub work_dir: PathBuf,
    pub out_dir: PathBuf,
    pub keystore_path: Option<PathBuf>,
    pub icon_override: Option<PathBuf>,
    pub release: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildResult {
    pub target: TargetFormat,
    pub artifact_path: String,
    pub repo_entry_json: String,
    pub logs: Vec<String>,
}

pub fn build_extension(
    bp: &Blueprint,
    target: TargetFormat,
    opts: &BuildOptions,
) -> Result<BuildResult, BuilderError> {
    fs::create_dir_all(&opts.out_dir)?;
    let icon_path = opts
        .icon_override
        .as_deref()
        .or_else(|| bp.meta.icon_path.as_deref().map(Path::new));

    if target == TargetFormat::LnReaderJs {
        let mut logs = Vec::new();
        let js = generate_lnreader_js(bp)?;
        let safe_slug = sanitize_slug(&bp.meta.name);
        let js_name = format!("{safe_slug}.js");
        let js_out = opts.out_dir.join(&js_name);
        fs::write(&js_out, js)?;
        logs.push(format!("Wrote LNReader plugin: {}", js_out.display()));

        let icon_out = opts.out_dir.join(format!("{safe_slug}.icon.png"));
        generate_lnreader_icon(icon_path, bp.meta.media_type, &icon_out)?;
        logs.push(format!("Wrote 96x96 plugin icon: {}", icon_out.display()));

        let entry = build_lnreader_index_entry(bp, &js_name, &format!("{safe_slug}.icon.png"));
        let entry_json = serde_json::to_string_pretty(&entry).unwrap_or_default();
        let repo_dir = opts.out_dir.join("repo");
        if let Ok(repo_status) = register_build_in_repo(bp, target, &js_out, icon_path, &repo_dir, None) {
            logs.push(format!(
                "Updated LNReader repo ({} plugin(s)): {}",
                repo_status.lnreader_entries.len(),
                repo_status.plugins_min_json_path
            ));
        }
        return Ok(BuildResult {
            target,
            artifact_path: js_out.display().to_string(),
            repo_entry_json: entry_json,
            logs,
        });
    }

    let (report, tools) = inspect_toolchain();
    if !report.ready_for_apk {
        let missing = [
            (!report.java.found).then_some("JDK 17+"),
            (!report.keytool.found).then_some("keytool"),
            (!report.android_sdk.found).then_some("Android SDK"),
            (!report.apksigner.found).then_some("apksigner"),
            (!report.gradle.found).then_some("Gradle"),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ");
        return Err(BuilderError::MissingTool {
            tool: missing,
            hint: "Run `aniyomi-studio doctor` to see missing Android build tools".into(),
        });
    }

    let compile_sdk = tools.compile_sdk.unwrap_or(34);
    let gradle_bin = tools.gradle.unwrap();
    let keytool_bin = tools.keytool.unwrap();
    let apksigner_bin = tools.apksigner.unwrap();
    let android_home = tools.android_home.unwrap();
    let mut logs = Vec::new();

    // Materialize Gradle project into cached work_dir
    let project = generate_android_project(bp, target, compile_sdk)?;
    fs::create_dir_all(&opts.work_dir)?;
    for (rel, content) in &project.files {
        let dest = opts.work_dir.join(rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        // Only overwrite if content changed so Gradle incremental cache stays hot
        let unchanged = fs::read_to_string(&dest).map(|s| s == *content).unwrap_or(false);
        if !unchanged {
            fs::write(&dest, content)?;
        }
    }
    let res_dir = opts.work_dir.join("app").join("src").join("main").join("res");
    generate_android_icons(icon_path, bp.meta.media_type, &res_dir)?;
    logs.push(format!(
        "Materialized Android project in {} (compileSdk={compile_sdk})",
        opts.work_dir.display()
    ));

    let gradle_task = if opts.release {
        ":app:assembleRelease"
    } else {
        ":app:assembleDebug"
    };
    let mut cmd = Command::new(&gradle_bin);
    cmd.current_dir(&opts.work_dir)
        .arg(gradle_task)
        .arg("--no-daemon")
        .arg("--build-cache")
        .env("ANDROID_HOME", &android_home);
    if let Some(jh) = &tools.java_home {
        cmd.env("JAVA_HOME", jh);
    }

    logs.push(format!("Running {} {gradle_task}...", gradle_bin.display()));
    let output = cmd.output()?;
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    if !output.status.success() {
        return Err(BuilderError::CommandFailed {
            cmd: format!("gradle {gradle_task}"),
            code: output.status.code(),
            output: combined,
        });
    }
    logs.push("Gradle build succeeded.".into());

    let apk_rel = if opts.release {
        "app/build/outputs/apk/release/app-release-unsigned.apk"
    } else {
        "app/build/outputs/apk/debug/app-debug.apk"
    };
    let built_apk = opts.work_dir.join(apk_rel);
    if !built_apk.is_file() {
        return Err(BuilderError::OutputNotFound(built_apk.display().to_string()));
    }

    let prefix = match target {
        TargetFormat::AniyomiApk if bp.meta.media_type == MediaType::Anime => "14",
        _ => "1.4",
    };
    let out_filename = format!(
        "aniyomi-studio-{}-{}-v{prefix}.{}.apk",
        bp.meta.lang.to_lowercase(),
        sanitize_slug(&bp.meta.name),
        bp.meta.version_code
    );
    let final_apk = opts.out_dir.join(&out_filename);

    let ks_path = opts
        .keystore_path
        .clone()
        .unwrap_or_else(|| default_studio_toolchain_dir().join("studio-signing.jks"));
    ensure_keystore(
        &keytool_bin,
        &ks_path,
        DEFAULT_KEYSTORE_ALIAS,
        DEFAULT_KEYSTORE_PASS,
        DEFAULT_KEYSTORE_PASS,
    )?;
    sign_apk(
        &apksigner_bin,
        &built_apk,
        &final_apk,
        &ks_path,
        DEFAULT_KEYSTORE_ALIAS,
        DEFAULT_KEYSTORE_PASS,
        DEFAULT_KEYSTORE_PASS,
    )?;
    logs.push(format!("Signed APK: {}", final_apk.display()));

    let repo_entry = build_aniyomi_repo_entry(bp, &out_filename, prefix);
    let repo_entry_json = serde_json::to_string_pretty(&repo_entry).unwrap_or_default();
    let repo_dir = opts.out_dir.join("repo");
    if let Ok(repo_status) = register_build_in_repo(bp, target, &final_apk, icon_path, &repo_dir, None) {
        logs.push(format!(
            "Updated Aniyomi/Mihon repo ({} extension(s)): {}",
            repo_status.apk_entries.len(),
            repo_status.index_min_json_path
        ));
    }

    Ok(BuildResult {
        target,
        artifact_path: final_apk.display().to_string(),
        repo_entry_json,
        logs,
    })
}

pub fn adb_devices() -> Result<Vec<String>, BuilderError> {
    let (_, tools) = inspect_toolchain();
    let adb = tools.adb.ok_or_else(|| BuilderError::MissingTool {
        tool: "adb".into(),
        hint: "Install Android platform-tools".into(),
    })?;
    let out = Command::new(adb).arg("devices").output()?;
    if !out.status.success() {
        return Err(BuilderError::CommandFailed {
            cmd: "adb devices".into(),
            code: out.status.code(),
            output: String::from_utf8_lossy(&out.stderr).into_owned(),
        });
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let devices = text
        .lines()
        .skip(1)
        .filter_map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 && parts[1] == "device" {
                Some(parts[0].to_string())
            } else {
                None
            }
        })
        .collect();
    Ok(devices)
}

pub fn adb_install_apk(apk_path: &Path, serial: Option<&str>) -> Result<String, BuilderError> {
    let (_, tools) = inspect_toolchain();
    let adb = tools.adb.ok_or_else(|| BuilderError::MissingTool {
        tool: "adb".into(),
        hint: "Install Android platform-tools".into(),
    })?;
    let mut cmd = Command::new(adb);
    if let Some(s) = serial {
        cmd.args(["-s", s]);
    }
    let out = cmd.args(["install", "-r"]).arg(apk_path).output()?;
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    if !out.status.success() {
        return Err(BuilderError::CommandFailed {
            cmd: "adb install -r".into(),
            code: out.status.code(),
            output: combined,
        });
    }
    Ok(combined.trim().to_string())
}

fn sanitize_slug(raw: &str) -> String {
    let s: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    s.trim_matches('-').to_string()
}
