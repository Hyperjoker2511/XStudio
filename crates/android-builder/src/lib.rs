pub mod builder;
pub mod doctor;
pub mod error;
pub mod icons;
pub mod repo_pkg;
pub mod signing;

pub use builder::{adb_devices, adb_install_apk, build_extension, BuildOptions, BuildResult};
pub use doctor::{default_studio_toolchain_dir, inspect_toolchain, ToolCheck, ToolchainReport};
pub use error::BuilderError;
pub use repo_pkg::{load_repo_status, register_build_in_repo, remove_from_repo, RepoStatus};

#[cfg(test)]
mod tests {
    use super::*;
    use aniyomi_blueprint::{example_novel_blueprint, TargetFormat};
    use std::fs;

    #[test]
    fn toolchain_doctor_runs_without_panicking() {
        let (report, _) = inspect_toolchain();
        assert!(!report.default_toolchain_dir.is_empty());
    }

    #[test]
    fn builds_lnreader_js_bundle_and_icon() {
        let tmp = std::env::temp_dir().join("aniyomi_studio_test_lnreader");
        let _ = fs::remove_dir_all(&tmp);
        let novel = example_novel_blueprint();
        let res = build_extension(
            &novel,
            TargetFormat::LnReaderJs,
            &BuildOptions {
                work_dir: tmp.join("work"),
                out_dir: tmp.join("out"),
                keystore_path: None,
                icon_override: None,
                release: true,
            },
        )
        .unwrap();

        assert!(std::path::Path::new(&res.artifact_path).is_file());
        assert!(tmp.join("out").join("example-novel.icon.png").is_file());
        assert!(tmp.join("out/repo/plugins.min.json").is_file());
        assert!(tmp.join("out/repo/README.md").is_file());

        // Simulate adding an APK entry to the same repository and removing it
        let dummy_apk = tmp.join("out").join("example-anime.apk");
        fs::write(&dummy_apk, b"PK\x03\x04dummy").unwrap();
        let anime = aniyomi_blueprint::example_anime_blueprint();
        let st = register_build_in_repo(
            &anime,
            TargetFormat::AniyomiApk,
            &dummy_apk,
            None,
            &tmp.join("out/repo"),
            None,
        )
        .unwrap();
        assert_eq!(st.apk_entries.len(), 1);
        assert_eq!(st.lnreader_entries.len(), 1);
        assert!(tmp
            .join("out/repo/icon")
            .join(format!("{}.png", anime.meta.id))
            .is_file());

        let after = remove_from_repo(&tmp.join("out/repo"), &anime.meta.id).unwrap();
        assert_eq!(after.apk_entries.len(), 0);
        assert_eq!(after.lnreader_entries.len(), 1);

        let _ = fs::remove_dir_all(&tmp);
    }
}
