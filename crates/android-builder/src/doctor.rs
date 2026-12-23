use serde::{Deserialize, Serialize};
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolCheck {
    pub name: String,
    pub found: bool,
    pub path: Option<String>,
    pub version: Option<String>,
    pub hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolchainReport {
    pub ready_for_apk: bool,
    pub ready_for_adb: bool,
    pub default_toolchain_dir: String,
    pub compile_sdk: Option<u32>,
    pub java: ToolCheck,
    pub keytool: ToolCheck,
    pub android_sdk: ToolCheck,
    pub apksigner: ToolCheck,
    pub gradle: ToolCheck,
    pub adb: ToolCheck,
}

#[derive(Debug, Clone)]
pub struct DiscoveredToolchain {
    pub java_home: Option<PathBuf>,
    pub keytool: Option<PathBuf>,
    pub android_home: Option<PathBuf>,
    pub compile_sdk: Option<u32>,
    pub apksigner: Option<PathBuf>,
    pub gradle: Option<PathBuf>,
    pub adb: Option<PathBuf>,
}

pub fn default_studio_toolchain_dir() -> PathBuf {
    if cfg!(windows) {
        if let Ok(local) = env::var("LOCALAPPDATA") {
            return PathBuf::from(local).join("AniyomiStudio").join("toolchain");
        }
    }
    if let Ok(home) = env::var("HOME") {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("aniyomi-studio")
            .join("toolchain");
    }
    PathBuf::from(".aniyomi-studio-toolchain")
}

pub fn inspect_toolchain() -> (ToolchainReport, DiscoveredToolchain) {
    let studio_dir = default_studio_toolchain_dir();
    let java_bin_name = if cfg!(windows) { "java.exe" } else { "java" };
    let keytool_name = if cfg!(windows) { "keytool.exe" } else { "keytool" };
    let gradle_name = if cfg!(windows) { "gradle.bat" } else { "gradle" };
    let adb_name = if cfg!(windows) { "adb.exe" } else { "adb" };
    let apksigner_name = if cfg!(windows) { "apksigner.bat" } else { "apksigner" };

    // 1. Java & keytool
    let java_home = find_java_home(&studio_dir);
    let java_path = java_home
        .as_ref()
        .map(|h| h.join("bin").join(java_bin_name))
        .filter(|p| p.is_file())
        .or_else(|| which::which("java").ok());
    let java_ver = java_path.as_deref().and_then(|p| run_version(p, &["-version"]));
    let java = ToolCheck {
        name: "JDK (Java 17+)".into(),
        found: java_path.is_some(),
        path: java_path.as_ref().map(|p| p.display().to_string()),
        version: java_ver,
        hint: if java_path.is_none() {
            Some("Install JDK 17 or 21 (e.g. Eclipse Temurin) or place in Studio toolchain/jdk".into())
        } else {
            None
        },
    };

    let keytool_path = java_home
        .as_ref()
        .map(|h| h.join("bin").join(keytool_name))
        .filter(|p| p.is_file())
        .or_else(|| which::which("keytool").ok());
    let keytool = ToolCheck {
        name: "keytool".into(),
        found: keytool_path.is_some(),
        path: keytool_path.as_ref().map(|p| p.display().to_string()),
        version: None,
        hint: if keytool_path.is_none() {
            Some("Bundled with JDK 17+".into())
        } else {
            None
        },
    };

    // 2. Android SDK + compileSdk + apksigner + adb
    let android_home = find_android_home(&studio_dir);
    let compile_sdk = android_home.as_deref().and_then(find_highest_platform);
    let android_sdk = ToolCheck {
        name: "Android SDK".into(),
        found: android_home.is_some() && compile_sdk.is_some(),
        path: android_home.as_ref().map(|p| p.display().to_string()),
        version: compile_sdk.map(|v| format!("android-{v}")),
        hint: if android_home.is_none() || compile_sdk.is_none() {
            Some("Install Android SDK Command-line Tools + platforms;android-34 + build-tools;34.0.0".into())
        } else {
            None
        },
    };

    let apksigner_path = android_home
        .as_deref()
        .and_then(|sdk| find_apksigner(sdk, apksigner_name))
        .or_else(|| which::which("apksigner").ok());
    let apksigner = ToolCheck {
        name: "apksigner".into(),
        found: apksigner_path.is_some(),
        path: apksigner_path.as_ref().map(|p| p.display().to_string()),
        version: None,
        hint: if apksigner_path.is_none() {
            Some("Install Android SDK build-tools (e.g. 34.0.0 or 35.0.0)".into())
        } else {
            None
        },
    };

    // 3. Gradle
    let gradle_path = [
        studio_dir.join("gradle").join("bin").join(gradle_name),
    ]
    .into_iter()
    .find(|p| p.is_file())
    .or_else(|| which::which("gradle").ok());
    let gradle_ver = gradle_path
        .as_deref()
        .and_then(|p| run_version(p, &["--version"]));
    let gradle = ToolCheck {
        name: "Gradle".into(),
        found: gradle_path.is_some(),
        path: gradle_path.as_ref().map(|p| p.display().to_string()),
        version: gradle_ver,
        hint: if gradle_path.is_none() {
            Some("Install Gradle 8.x or extract Gradle into Studio toolchain/gradle".into())
        } else {
            None
        },
    };

    // 4. ADB
    let adb_path = android_home
        .as_ref()
        .map(|sdk| sdk.join("platform-tools").join(adb_name))
        .filter(|p| p.is_file())
        .or_else(|| which::which("adb").ok());
    let adb_ver = adb_path.as_deref().and_then(|p| run_version(p, &["version"]));
    let adb = ToolCheck {
        name: "ADB (platform-tools)".into(),
        found: adb_path.is_some(),
        path: adb_path.as_ref().map(|p| p.display().to_string()),
        version: adb_ver,
        hint: if adb_path.is_none() {
            Some("Optional: install Android platform-tools for 1-click phone install".into())
        } else {
            None
        },
    };

    let ready_for_apk = java.found && keytool.found && android_sdk.found && apksigner.found && gradle.found;
    let ready_for_adb = adb.found;

    let report = ToolchainReport {
        ready_for_apk,
        ready_for_adb,
        default_toolchain_dir: studio_dir.display().to_string(),
        compile_sdk,
        java,
        keytool,
        android_sdk,
        apksigner,
        gradle,
        adb,
    };

    let discovered = DiscoveredToolchain {
        java_home,
        keytool: keytool_path,
        android_home,
        compile_sdk,
        apksigner: apksigner_path,
        gradle: gradle_path,
        adb: adb_path,
    };

    (report, discovered)
}

fn find_java_home(studio_dir: &Path) -> Option<PathBuf> {
    let local_jdk = studio_dir.join("jdk");
    if local_jdk.is_dir() {
        return Some(local_jdk);
    }
    if let Ok(jh) = env::var("JAVA_HOME") {
        let p = PathBuf::from(jh);
        if p.is_dir() {
            return Some(p);
        }
    }
    None
}

fn find_android_home(studio_dir: &Path) -> Option<PathBuf> {
    let local_sdk = studio_dir.join("android-sdk");
    if local_sdk.is_dir() {
        return Some(local_sdk);
    }
    for var in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Ok(v) = env::var(var) {
            let p = PathBuf::from(v);
            if p.is_dir() {
                return Some(p);
            }
        }
    }
    if cfg!(windows) {
        if let Ok(local) = env::var("LOCALAPPDATA") {
            let p = PathBuf::from(local).join("Android").join("Sdk");
            if p.is_dir() {
                return Some(p);
            }
        }
    }
    None
}

fn find_highest_platform(sdk: &Path) -> Option<u32> {
    let platforms = sdk.join("platforms");
    let entries = std::fs::read_dir(platforms).ok()?;
    let mut best: Option<u32> = None;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let s = name.to_string_lossy();
        if let Some(num_str) = s.strip_prefix("android-") {
            if let Ok(n) = num_str.parse::<u32>() {
                best = Some(best.map_or(n, |b| b.max(n)));
            }
        }
    }
    best
}

fn find_apksigner(sdk: &Path, bin_name: &str) -> Option<PathBuf> {
    let bt_dir = sdk.join("build-tools");
    let entries = std::fs::read_dir(bt_dir).ok()?;
    let mut versions: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path().join(bin_name))
        .filter(|p| p.is_file())
        .collect();
    versions.sort();
    versions.pop()
}

fn run_version(bin: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new(bin).args(args).output().ok()?;
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    combined
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with("---"))
        .map(str::to_string)
}
