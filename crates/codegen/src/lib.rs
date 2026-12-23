pub mod android_project;
pub mod error;
pub mod kotlin;
pub mod lnreader;
pub mod repo;
pub mod runtime_kt;

pub use android_project::{generate_android_project, GeneratedAndroidProject};
pub use error::CodegenError;
pub use kotlin::{generate_kotlin_extension, GeneratedKotlinSource};
pub use lnreader::generate_lnreader_js;
pub use repo::{
    build_aniyomi_repo_entry, build_lnreader_index_entry, resolve_default_targets,
    upsert_aniyomi_repo, upsert_lnreader_repo, AniyomiRepoEntry, LnReaderPluginIndexEntry,
};

#[cfg(test)]
mod tests {
    use super::*;
    use aniyomi_blueprint::{
        example_anime_blueprint, example_manga_blueprint, example_novel_blueprint, TargetFormat,
    };

    #[test]
    fn generates_anime_manga_and_novel_outputs() {
        let anime = example_anime_blueprint();
        let anime_proj = generate_android_project(&anime, TargetFormat::AniyomiApk, 34).unwrap();
        assert!(anime_proj
            .files
            .contains_key("app/src/main/AndroidManifest.xml"));
        let manifest = &anime_proj.files["app/src/main/AndroidManifest.xml"];
        assert!(manifest.contains("tachiyomi.animeextension"));
        assert!(manifest.contains(".ExampleAnime"));

        let manga = example_manga_blueprint();
        let manga_proj = generate_android_project(&manga, TargetFormat::MihonApk, 34).unwrap();
        assert!(manga_proj.files["app/src/main/AndroidManifest.xml"]
            .contains("tachiyomi.extension"));

        let novel = example_novel_blueprint();
        let ln_js = generate_lnreader_js(&novel).unwrap();
        assert!(ln_js.contains("popularNovels"));
        assert!(ln_js.contains("parseNovel"));
        assert!(ln_js.contains("parseChapter"));
        assert!(ln_js.contains("exports.default = new ExampleNovelPlugin()"));

        let novel_apk_proj =
            generate_android_project(&novel, TargetFormat::TsundokuNovelApk, 34).unwrap();
        assert!(novel_apk_proj.files["app/src/main/AndroidManifest.xml"]
            .contains("tachiyomi.novelextension"));
    }

    #[test]
    fn generates_repo_index_entries() {
        let anime = example_anime_blueprint();
        let entry = build_aniyomi_repo_entry(&anime, "aniyomi-en.exampleanime-v14.1.apk", "14");
        assert_eq!(entry.pkg, anime.meta.id);
        assert_eq!(entry.sources.len(), 1);

        let novel = example_novel_blueprint();
        let ln_entry = build_lnreader_index_entry(
            &novel,
            "https://example.com/plugins/examplenovel.js",
            "https://example.com/icons/examplenovel.png",
        );
        assert_eq!(ln_entry.lang, "English");

        let mut second = anime.clone();
        second.meta.id = "eu.kanade.tachiyomi.animeextension.en.alpha".into();
        second.meta.name = "Alpha Anime".into();
        let entry2 = build_aniyomi_repo_entry(&second, "alpha.apk", "14");
        let merged = upsert_aniyomi_repo(vec![entry.clone()], entry2);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].sources[0].name, "Alpha Anime");
        let updated = upsert_aniyomi_repo(merged, build_aniyomi_repo_entry(&second, "alpha-v2.apk", "14"));
        assert_eq!(updated.len(), 2);
        assert_eq!(updated[0].apk, "alpha-v2.apk");
    }
}
