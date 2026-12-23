use aniyomi_android_builder::{
    adb_install_apk, build_extension, inspect_toolchain, load_repo_status, remove_from_repo,
    BuildOptions, ToolCheck,
};
use aniyomi_blueprint::{
    example_anime_blueprint, example_manga_blueprint, example_novel_blueprint, Blueprint, MediaType,
    Severity, TargetFormat,
};
use aniyomi_codegen::{
    generate_android_project, generate_lnreader_js, resolve_default_targets,
};
use aniyomi_engine::{auto_detect_site, BlueprintRunner, CookieEntry};
use clap::{Parser, Subcommand, ValueEnum};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "aniyomi-studio",
    version,
    about = "CLI validator, code generator, APK builder, and live tester for XStudio"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate a blueprint JSON file against the schema & rules
    Validate {
        file: PathBuf,
    },
    /// Generate an example blueprint file (anime, manga, or novel)
    InitExample {
        #[arg(value_enum)]
        kind: ExampleKind,
        out: PathBuf,
    },
    /// Check installed JDK, Android SDK, apksigner, Gradle, and ADB tools
    Doctor {
        #[arg(long)]
        json: bool,
    },
    /// Export generated source project (Kotlin Android project or LNReader JS plugin)
    Generate {
        file: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, value_enum)]
        target: Option<CliTarget>,
    },
    /// Compile and sign an installable APK (or LNReader JS bundle)
    Build {
        file: PathBuf,
        #[arg(long, default_value = "./dist")]
        out_dir: PathBuf,
        #[arg(long)]
        work_dir: Option<PathBuf>,
        #[arg(long, value_enum)]
        target: Option<CliTarget>,
        #[arg(long)]
        icon: Option<PathBuf>,
        #[arg(long)]
        debug: bool,
        #[arg(long)]
        adb_install: bool,
    },
    /// Run a full live health check (Popular -> Latest -> Search -> Details -> Entries -> Content)
    Test {
        file: PathBuf,
        #[arg(long, default_value = "one")]
        query: String,
        #[arg(long)]
        cookies: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Preview a single stage of a blueprint live
    Preview {
        file: PathBuf,
        #[arg(value_enum)]
        stage: PreviewStage,
        #[arg(long)]
        target: Option<String>,
        #[arg(long, default_value_t = 1)]
        page: u32,
        #[arg(long)]
        cookies: Option<PathBuf>,
    },
    /// Auto-detect layout, search form, SSR JSON, and repeating card selectors on a live URL
    Detect {
        url: String,
        #[arg(long)]
        cookies: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Manage the built multi-extension Aniyomi / Kuukiyomi / Mihon / LNReader repository
    Repo {
        #[command(subcommand)]
        action: RepoCommands,
    },
}

#[derive(Subcommand)]
enum RepoCommands {
    /// Show extensions registered in index.min.json and plugins.min.json
    List {
        #[arg(long, default_value = "./dist/repo")]
        dir: PathBuf,
    },
    /// Remove an extension package ID from the repository
    Remove {
        pkg: String,
        #[arg(long, default_value = "./dist/repo")]
        dir: PathBuf,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum ExampleKind {
    Anime,
    Manga,
    Novel,
}

#[derive(Clone, Copy, ValueEnum)]
enum CliTarget {
    AniyomiApk,
    MihonApk,
    LnreaderJs,
    TsundokuNovelApk,
    IreaderNovelApk,
}

impl From<CliTarget> for TargetFormat {
    fn from(v: CliTarget) -> Self {
        match v {
            CliTarget::AniyomiApk => TargetFormat::AniyomiApk,
            CliTarget::MihonApk => TargetFormat::MihonApk,
            CliTarget::LnreaderJs => TargetFormat::LnReaderJs,
            CliTarget::TsundokuNovelApk => TargetFormat::TsundokuNovelApk,
            CliTarget::IreaderNovelApk => TargetFormat::IReaderNovelApk,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum PreviewStage {
    Popular,
    Latest,
    Search,
    Details,
    Entries,
    Content,
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.command {
        Commands::Validate { file } => match load_blueprint(&file) {
            Ok(bp) => {
                let report = bp.validate();
                for issue in &report.issues {
                    let tag = match issue.severity {
                        Severity::Error => "ERROR",
                        Severity::Warning => "WARN ",
                    };
                    println!("[{tag}] {}: {}", issue.path, issue.message);
                }
                if report.valid {
                    println!("Validation PASSED ({} issue(s)).", report.issues.len());
                    ExitCode::SUCCESS
                } else {
                    eprintln!("Validation FAILED.");
                    ExitCode::FAILURE
                }
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        },
        Commands::InitExample { kind, out } => {
            let bp = match kind {
                ExampleKind::Anime => example_anime_blueprint(),
                ExampleKind::Manga => example_manga_blueprint(),
                ExampleKind::Novel => example_novel_blueprint(),
            };
            match bp.to_json_pretty() {
                Ok(json) => match fs::write(&out, json) {
                    Ok(()) => {
                        println!("Wrote example blueprint to {}", out.display());
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("Failed to write {}: {e}", out.display());
                        ExitCode::FAILURE
                    }
                },
                Err(e) => {
                    eprintln!("Serialization failed: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Commands::Doctor { json } => {
            let (report, _) = inspect_toolchain();
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report).unwrap_or_default()
                );
            } else {
                println!("=== Aniyomi Studio Toolchain Doctor ===");
                println!("Studio toolchain dir: {}", report.default_toolchain_dir);
                for tool in [
                    &report.java,
                    &report.keytool,
                    &report.android_sdk,
                    &report.apksigner,
                    &report.gradle,
                    &report.adb,
                ] {
                    print_tool_check(tool);
                }
                println!(
                    "APK Build Ready: {} | ADB Ready: {}",
                    report.ready_for_apk, report.ready_for_adb
                );
            }
            if report.ready_for_apk {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Commands::Generate { file, out, target } => {
            let bp = match load_blueprint(&file) {
                Ok(bp) => bp,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            let resolved_target = target
                .map(TargetFormat::from)
                .unwrap_or_else(|| resolve_default_targets(&bp)[0]);

            if resolved_target == TargetFormat::LnReaderJs {
                match generate_lnreader_js(&bp) {
                    Ok(js) => {
                        if let Some(parent) = out.parent() {
                            let _ = fs::create_dir_all(parent);
                        }
                        if let Err(e) = fs::write(&out, js) {
                            eprintln!("Failed to write {}: {e}", out.display());
                            return ExitCode::FAILURE;
                        }
                        println!("Generated LNReader JS plugin at {}", out.display());
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("Codegen error: {e}");
                        ExitCode::FAILURE
                    }
                }
            } else {
                let (_, tools) = inspect_toolchain();
                let sdk = tools.compile_sdk.unwrap_or(34);
                match generate_android_project(&bp, resolved_target, sdk) {
                    Ok(proj) => {
                        for (rel, content) in &proj.files {
                            let dest = out.join(rel);
                            if let Some(parent) = dest.parent() {
                                let _ = fs::create_dir_all(parent);
                            }
                            if let Err(e) = fs::write(&dest, content) {
                                eprintln!("Failed writing {}: {e}", dest.display());
                                return ExitCode::FAILURE;
                            }
                        }
                        println!(
                            "Generated Android Gradle project ({} files) at {}",
                            proj.files.len(),
                            out.display()
                        );
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("Codegen error: {e}");
                        ExitCode::FAILURE
                    }
                }
            }
        }
        Commands::Build {
            file,
            out_dir,
            work_dir,
            target,
            icon,
            debug,
            adb_install,
        } => {
            let bp = match load_blueprint(&file) {
                Ok(bp) => bp,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            let resolved_target = target
                .map(TargetFormat::from)
                .unwrap_or_else(|| resolve_default_targets(&bp)[0]);
            let work = work_dir.unwrap_or_else(|| std::env::temp_dir().join("aniyomi-studio-build"));
            let opts = BuildOptions {
                work_dir: work,
                out_dir,
                keystore_path: None,
                icon_override: icon,
                release: !debug,
            };

            match build_extension(&bp, resolved_target, &opts) {
                Ok(res) => {
                    for line in &res.logs {
                        println!("{line}");
                    }
                    println!("\nArtifact: {}", res.artifact_path);
                    println!("\nRepo entry JSON:\n{}", res.repo_entry_json);
                    if adb_install && resolved_target != TargetFormat::LnReaderJs {
                        match adb_install_apk(std::path::Path::new(&res.artifact_path), None) {
                            Ok(msg) => println!("ADB install: {msg}"),
                            Err(e) => {
                                eprintln!("ADB install failed: {e}");
                                return ExitCode::FAILURE;
                            }
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Build failed: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Commands::Test {
            file,
            query,
            cookies,
            json,
        } => {
            let bp = match load_blueprint(&file) {
                Ok(bp) => bp,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            let cookie_entries = match load_cookies(cookies.as_ref()) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            let runner = match BlueprintRunner::with_reqwest(bp, &cookie_entries) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("Failed to initialize runner: {e}");
                    return ExitCode::FAILURE;
                }
            };

            let report = runner.health_check(&query).await;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report).unwrap_or_default()
                );
            } else {
                println!("=== Health Check: {} ===", report.blueprint_name);
                for s in &report.steps {
                    let status = if s.ok { "PASS" } else { "FAIL" };
                    println!(
                        "[{status}] {:<18} ({} ms) - {}",
                        s.step, s.duration_ms, s.summary
                    );
                    for w in &s.warnings {
                        println!("       WARN: {w}");
                    }
                    if let Some(err) = &s.error {
                        println!("       ERR : {err}");
                    }
                }
                println!(
                    "Overall: {}",
                    if report.passed { "PASSED" } else { "FAILED" }
                );
            }

            if report.passed {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Commands::Preview {
            file,
            stage,
            target,
            page,
            cookies,
        } => {
            let bp = match load_blueprint(&file) {
                Ok(bp) => bp,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            let cookie_entries = match load_cookies(cookies.as_ref()) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            let media_type = bp.meta.media_type;
            let runner = match BlueprintRunner::with_reqwest(bp, &cookie_entries) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("Failed to initialize runner: {e}");
                    return ExitCode::FAILURE;
                }
            };

            let res: Result<String, String> = match stage {
                PreviewStage::Popular => runner
                    .fetch_popular(page)
                    .await
                    .map(|v| serde_json::to_string_pretty(&v).unwrap_or_default())
                    .map_err(|e| e.to_string()),
                PreviewStage::Latest => runner
                    .fetch_latest(page)
                    .await
                    .map(|v| serde_json::to_string_pretty(&v).unwrap_or_default())
                    .map_err(|e| e.to_string()),
                PreviewStage::Search => {
                    let q = target.unwrap_or_else(|| "one".into());
                    runner
                        .search(&q, page, &BTreeMap::new())
                        .await
                        .map(|v| serde_json::to_string_pretty(&v).unwrap_or_default())
                        .map_err(|e| e.to_string())
                }
                PreviewStage::Details => {
                    let Some(url) = target else {
                        eprintln!("--target <series-url> is required for details");
                        return ExitCode::FAILURE;
                    };
                    runner
                        .fetch_details(&url)
                        .await
                        .map(|v| serde_json::to_string_pretty(&v).unwrap_or_default())
                        .map_err(|e| e.to_string())
                }
                PreviewStage::Entries => {
                    let Some(url) = target else {
                        eprintln!("--target <series-url> is required for entries");
                        return ExitCode::FAILURE;
                    };
                    runner
                        .fetch_entries(&url)
                        .await
                        .map(|v| serde_json::to_string_pretty(&v).unwrap_or_default())
                        .map_err(|e| e.to_string())
                }
                PreviewStage::Content => {
                    let Some(url) = target else {
                        eprintln!("--target <episode-or-chapter-url> is required for content");
                        return ExitCode::FAILURE;
                    };
                    match media_type {
                        MediaType::Anime => match runner.fetch_anime_servers(&url).await {
                            Ok(servers) => {
                                let srv = servers.first();
                                runner
                                    .fetch_anime_videos(&url, srv)
                                    .await
                                    .map(|videos| {
                                        serde_json::to_string_pretty(&serde_json::json!({
                                            "servers": servers,
                                            "videos": videos
                                        }))
                                        .unwrap_or_default()
                                    })
                                    .map_err(|e| e.to_string())
                            }
                            Err(e) => Err(e.to_string()),
                        },
                        MediaType::Manga => runner
                            .fetch_manga_pages(&url)
                            .await
                            .map(|v| serde_json::to_string_pretty(&v).unwrap_or_default())
                            .map_err(|e| e.to_string()),
                        MediaType::Novel => runner
                            .fetch_novel_chapter(&url)
                            .await
                            .map(|v| serde_json::to_string_pretty(&v).unwrap_or_default())
                            .map_err(|e| e.to_string()),
                    }
                }
            };

            match res {
                Ok(out) => {
                    println!("{out}");
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("Error: {err}");
                    ExitCode::FAILURE
                }
            }
        }
        Commands::Detect { url, cookies, json } => {
            let cookie_entries = match load_cookies(cookies.as_ref()) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            match auto_detect_site(&url, None, &cookie_entries).await {
                Ok(report) => {
                    if json {
                        println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
                    } else {
                        println!("Title:        {}", report.site_title);
                        println!("Architecture: {}", report.architecture);
                        println!("Media Type:   {:?}", report.suggested_media_type);
                        if let Some(sel) = &report.popular_selector {
                            println!("Card Grid:    {} ({} matched)", sel, report.matched_cards_count);
                        }
                        if let Some(s) = &report.search_url_template {
                            println!("Search URL:   {s}");
                        }
                        for hint in &report.hints {
                            println!("  - {hint}");
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Auto-detect failed: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Commands::Repo { action } => match action {
            RepoCommands::List { dir } => match load_repo_status(&dir) {
                Ok(st) => {
                    println!("Repository: {}", st.repo_dir);
                    println!("APKs ({}):", st.apk_entries.len());
                    for e in &st.apk_entries {
                        println!("  - {} [{}] {} -> {}", e.name, e.pkg, e.version, e.apk);
                    }
                    println!("LNReader JS Plugins ({}):", st.lnreader_entries.len());
                    for p in &st.lnreader_entries {
                        println!("  - {} [{}] v{} -> {}", p.name, p.id, p.version, p.url);
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Failed to read repo: {e}");
                    ExitCode::FAILURE
                }
            },
            RepoCommands::Remove { pkg, dir } => match remove_from_repo(&dir, &pkg) {
                Ok(st) => {
                    println!(
                        "Removed `{pkg}`. Repo now has {} APK(s) and {} plugin(s).",
                        st.apk_entries.len(),
                        st.lnreader_entries.len()
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Failed to update repo: {e}");
                    ExitCode::FAILURE
                }
            },
        },
    }
}

fn print_tool_check(t: &ToolCheck) {
    let status = if t.found { "OK  " } else { "MISS" };
    let detail = t
        .path
        .as_deref()
        .or(t.hint.as_deref())
        .unwrap_or("not found");
    let ver = t
        .version
        .as_deref()
        .map(|v| format!(" ({v})"))
        .unwrap_or_default();
    println!("[{status}] {:<22} {}{}", t.name, detail, ver);
}

fn load_blueprint(path: &PathBuf) -> Result<Blueprint, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("Failed to read blueprint {}: {e}", path.display()))?;
    Blueprint::from_json_str(&raw)
        .map_err(|e| format!("Failed to parse blueprint {}: {e}", path.display()))
}

fn load_cookies(path: Option<&PathBuf>) -> Result<Vec<CookieEntry>, String> {
    let Some(p) = path else {
        return Ok(Vec::new());
    };
    let raw = fs::read_to_string(p)
        .map_err(|e| format!("Failed to read cookies {}: {e}", p.display()))?;
    serde_json::from_str(&raw)
        .map_err(|e| format!("Failed to parse cookies {}: {e}", p.display()))
}
