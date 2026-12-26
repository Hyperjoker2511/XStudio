pub mod detect;
pub mod error;
pub mod extract;
pub mod hosts;
pub mod models;
pub mod pipeline;
pub mod runner;
pub mod template;
pub mod transport;

pub use detect::{
    auto_detect_site, detect_from_html, detect_from_response, friendly_stage_hint,
    SiteDetectionReport, SiteDiagnosis,
};
pub use error::EngineError;
pub use models::*;
pub use runner::BlueprintRunner;
pub use transport::{CookieEntry, HttpTransport, MockTransport, ReqwestTransport, WebViewProvider};

#[cfg(test)]
mod tests {
    use super::*;
    use aniyomi_blueprint::{
        example_anime_blueprint, example_manga_blueprint, example_novel_blueprint, HttpMethod,
        PipelineStep, RequestBody,
    };
    use std::collections::BTreeMap;
    use std::sync::Arc;

    #[tokio::test]
    async fn anime_end_to_end_with_mock_transport() {
        let bp = example_anime_blueprint();
        let mock = Arc::new(MockTransport::new());

        let listing_html = r#"
            <html><body>
              <div class="anime-card">
                <a href="/anime/solo-leveling">
                  <img data-src="/covers/sl.jpg" />
                  <h3 class="title">  Solo Leveling  </h3>
                </a>
              </div>
              <a class="next-page" href="?page=2">Next</a>
            </body></html>
        "#;

        mock.register(
            HttpMethod::Get,
            "https://anime.example.com/popular?page=1",
            listing_html,
        )
        .await;
        mock.register(
            HttpMethod::Get,
            "https://anime.example.com/latest?page=1",
            listing_html,
        )
        .await;
        mock.register(
            HttpMethod::Post,
            "https://anime.example.com/api/search",
            r#"{"hasMore": true, "results": [{"title": "Solo Leveling", "slug": "solo-leveling", "poster": "/covers/sl.jpg"}]}"#,
        )
        .await;

        mock.register(
            HttpMethod::Get,
            "https://anime.example.com/anime/solo-leveling",
            r#"
            <html><body>
              <h1 class="anime-title">Solo Leveling</h1>
              <img class="poster" src="/covers/sl-big.jpg" />
              <div class="synopsis"><p>Weakest hunter awakens.</p><p>Rises to S-rank.</p></div>
              <div class="genres"><a>Action</a><a>Fantasy</a></div>
              <span class="status">Ongoing</span>
              <span class="studio">A-1 Pictures</span>
              <ul class="episode-list">
                <li><a href="/watch/sl-2" data-ep="2">Episode 2</a><span class="date">2024-01-13</span></li>
                <li><a href="/watch/sl-1" data-ep="1">Episode 1</a><span class="date">2024-01-06</span></li>
              </ul>
            </body></html>
            "#,
        )
        .await;

        mock.register(
            HttpMethod::Get,
            "https://anime.example.com/watch/sl-1",
            r#"
            <html><body>
              <button class="server-btn" data-embed="/embed/123">VidStream</button>
            </body></html>
            "#,
        )
        .await;

        mock.register(
            HttpMethod::Get,
            "https://anime.example.com/embed/123",
            r#"{
              "sources": [
                {"file": "https://cdn.example.com/ep1/1080p.m3u8", "label": "1080p"}
              ],
              "tracks": [
                {"file": "https://cdn.example.com/ep1/en.vtt", "lang": "en", "label": "English"}
              ]
            }"#,
        )
        .await;

        let runner = BlueprintRunner::with_transport(bp, mock.clone(), None);
        let report = runner.health_check("solo").await;
        assert!(report.passed, "Health check failed: {report:#?}");

        let details = runner
            .fetch_details("https://anime.example.com/anime/solo-leveling")
            .await
            .unwrap();
        assert_eq!(details.title, "Solo Leveling");
        assert_eq!(
            details.synopsis.as_deref(),
            Some("Weakest hunter awakens.\n\nRises to S-rank.")
        );
        assert_eq!(details.genres, vec!["Action", "Fantasy"]);
        assert_eq!(details.status, aniyomi_blueprint::SeriesStatus::Ongoing);

        let eps = runner
            .fetch_entries("https://anime.example.com/anime/solo-leveling")
            .await
            .unwrap();
        assert_eq!(eps.len(), 2);
        // reverse_order = true -> Episode 1 first
        assert_eq!(eps[0].name, "Episode 1");
        assert_eq!(eps[0].number, Some(1.0));

        let servers = runner.fetch_anime_servers(&eps[0].url).await.unwrap();
        assert_eq!(servers[0].name, "VidStream");
        let videos = runner
            .fetch_anime_videos(&eps[0].url, Some(&servers[0]))
            .await
            .unwrap();
        assert_eq!(videos[0].url, "https://cdn.example.com/ep1/1080p.m3u8");
        assert_eq!(videos[0].subtitles[0].lang, "en");
        assert_eq!(
            videos[0].headers.get("Referer").map(String::as_str),
            Some("https://anime.example.com/")
        );

        // Verify POST JSON search payload rendered {{query}} properly
        let recorded = mock.recorded.lock().await;
        let search_req = recorded
            .iter()
            .find(|r| r.url == "https://anime.example.com/api/search")
            .unwrap();
        assert_eq!(search_req.method, HttpMethod::Post);
        let body_str = String::from_utf8(search_req.body.clone().unwrap()).unwrap();
        assert!(body_str.contains("\"q\":\"solo\""));
    }

    #[tokio::test]
    async fn manga_pages_and_novel_cleaning_work() {
        let manga_bp = example_manga_blueprint();
        let mock = Arc::new(MockTransport::new());
        mock.register(
            HttpMethod::Get,
            "https://manga.example.com/read/ch-1",
            r#"<div class="reader"><img class="page" data-src="/p/1.webp" /><img class="page" src="/p/2.webp" /></div>"#,
        )
        .await;
        let manga_runner = BlueprintRunner::with_transport(manga_bp, mock, None);
        let pages = manga_runner
            .fetch_manga_pages("https://manga.example.com/read/ch-1")
            .await
            .unwrap();
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].image_url, "https://manga.example.com/p/1.webp");
        assert_eq!(pages[1].image_url, "https://manga.example.com/p/2.webp");

        let novel_bp = example_novel_blueprint();
        let novel_mock = Arc::new(MockTransport::new());
        novel_mock
            .register(
                HttpMethod::Get,
                "https://novel.example.com/book/ch-1",
                r##"
                <html><body>
                  <div id="chapter-content">
                    <div class="ads">Buy coins!</div>
                    <p>First paragraph of the novel.</p>
                    <img data-src="/illus/1.png" alt="Scene 1" />
                    <p class="watermark">Read on Example</p>
                    <p>Second paragraph continues.</p>
                  </div>
                </body></html>
                "##,
            )
            .await;
        let novel_runner = BlueprintRunner::with_transport(novel_bp, novel_mock, None);
        let chap = novel_runner
            .fetch_novel_chapter("https://novel.example.com/book/ch-1")
            .await
            .unwrap();
        assert!(!chap.html.contains("Buy coins"));
        assert!(!chap.html.contains("watermark"));
        assert!(chap.html.contains("https://novel.example.com/illus/1.png"));
        assert!(chap.text.contains("First paragraph of the novel."));
        assert!(chap.text.contains("Second paragraph continues."));
    }

    #[tokio::test]
    async fn html_inside_json_and_script_json_pipelines_work() {
        let mut bp = example_manga_blueprint();
        bp.feeds.popular.as_mut().unwrap().pipeline = vec![
            PipelineStep::HttpRequest {
                id: None,
                method: HttpMethod::Post,
                url: "{{baseUrl}}/wp-admin/admin-ajax.php".into(),
                query: BTreeMap::new(),
                headers: BTreeMap::new(),
                body: RequestBody::Form {
                    fields: BTreeMap::from([("action".into(), "load_more".into()), ("page".into(), "{{page}}".into())]),
                },
                save_as: "ajax".into(),
            },
            PipelineStep::ExtractJson {
                id: None,
                source_var: "ajax".into(),
                items_path: None,
                fields: BTreeMap::new(),
                single_path: Some("$.data.html".into()),
                save_as: "fragment".into(),
            },
            PipelineStep::ExtractHtml {
                id: None,
                source_var: "fragment".into(),
                item_selector: Some("div.card".into()),
                fields: BTreeMap::new(),
                single_field: None,
                save_as: "items".into(),
            },
        ];
        bp.feeds.popular.as_mut().unwrap().fields.title.selector = Some("h4".into());

        let mock = Arc::new(MockTransport::new());
        mock.register(
            HttpMethod::Post,
            "https://manga.example.com/wp-admin/admin-ajax.php",
            r#"{"data": {"html": "<div class='card'><a href='/m/1'><img src='/c/1.jpg'/><h4>Ajax Manga</h4></a></div>"}}"#,
        )
        .await;

        let runner = BlueprintRunner::with_transport(bp, mock, None);
        let feed = runner.fetch_popular(1).await.unwrap();
        assert_eq!(feed.items.len(), 1);
        assert_eq!(feed.items[0].title, "Ajax Manga");
        assert_eq!(feed.items[0].url, "https://manga.example.com/m/1");
    }

    #[tokio::test]
    async fn script_json_graphql_transform_and_host_resolve_work() {
        use aniyomi_blueprint::TransformOp;

        let mut bp = example_anime_blueprint();
        // Test GraphQL search body + Script JSON extraction for details + HostResolve for video
        bp.feeds.search.as_mut().unwrap().pipeline = vec![
            PipelineStep::HttpRequest {
                id: None,
                method: HttpMethod::Post,
                url: "{{baseUrl}}/graphql".into(),
                query: BTreeMap::new(),
                headers: BTreeMap::new(),
                body: RequestBody::GraphQl {
                    query: "query($q:String){search(q:$q){title slug}}".into(),
                    variables: serde_json::json!({ "q": "{{query}}" }),
                },
                save_as: "gql".into(),
            },
            PipelineStep::ExtractJson {
                id: None,
                source_var: "gql".into(),
                items_path: Some("$.data.search[*]".into()),
                fields: BTreeMap::new(),
                single_path: None,
                save_as: "items".into(),
            },
        ];
        bp.feeds.search.as_mut().unwrap().fields.cover = None;

        bp.details.pipeline = vec![
            PipelineStep::HttpRequest {
                id: None,
                method: HttpMethod::Get,
                url: "{{url}}".into(),
                query: BTreeMap::new(),
                headers: BTreeMap::new(),
                body: RequestBody::None,
                save_as: "html".into(),
            },
            PipelineStep::ExtractScriptJson {
                id: None,
                source_var: "html".into(),
                script_selector: Some("script#__NEXT_DATA__".into()),
                regex: None,
                capture_group: 1,
                save_as: "page".into(),
            },
        ];
        bp.details.fields.title = aniyomi_blueprint::FieldSpec {
            json_path: Some("$.props.title".into()),
            ..Default::default()
        };
        bp.details.fields.synopsis = Some(aniyomi_blueprint::FieldSpec {
            json_path: Some("$.props.desc".into()),
            transforms: vec![TransformOp::StripHtml, TransformOp::Trim],
            ..Default::default()
        });
        bp.details.fields.cover = None;
        bp.details.fields.genres = None;
        bp.details.fields.status = None;
        bp.details.fields.author = None;

        bp.content.anime.as_mut().unwrap().video_pipeline = vec![PipelineStep::HostResolve {
            id: None,
            url_var: "serverUrl".into(),
            preset_id: None,
            save_as: "videos".into(),
        }];
        bp.content.anime.as_mut().unwrap().video_fields.url = aniyomi_blueprint::FieldSpec {
            json_path: Some("$.url".into()),
            ..Default::default()
        };
        bp.content.anime.as_mut().unwrap().video_fields.quality = Some(aniyomi_blueprint::FieldSpec {
            json_path: Some("$.quality".into()),
            ..Default::default()
        });

        let mock = Arc::new(MockTransport::new());
        mock.register(
            HttpMethod::Post,
            "https://anime.example.com/graphql",
            r#"{"data":{"search":[{"title":"Frieren","slug":"frieren"}]}}"#,
        )
        .await;
        mock.register(
            HttpMethod::Get,
            "https://anime.example.com/anime/frieren",
            r#"<html><script id="__NEXT_DATA__" type="application/json">{"props":{"title":"Frieren","desc":"<p>Elf mage journey.</p>"}}</script></html>"#,
        )
        .await;
        mock.register(
            HttpMethod::Get,
            "https://embed.example.com/v/1",
            r#"<script>var src = "https://cdn.example.com/frieren/master.m3u8";</script>"#,
        )
        .await;

        let runner = BlueprintRunner::with_transport(bp, mock, None);
        let search_res = runner.search("frieren", 1, &BTreeMap::new()).await.unwrap();
        assert_eq!(search_res.items[0].title, "Frieren");

        let details = runner
            .fetch_details("https://anime.example.com/anime/frieren")
            .await
            .unwrap();
        assert_eq!(details.title, "Frieren");
        assert_eq!(details.synopsis.as_deref(), Some("Elf mage journey."));

        let videos = runner
            .fetch_anime_videos(
                "https://anime.example.com/watch/1",
                Some(&ServerEntry {
                    name: "Embed".into(),
                    url: "https://embed.example.com/v/1".into(),
                }),
            )
            .await
            .unwrap();
        assert_eq!(videos[0].url, "https://cdn.example.com/frieren/master.m3u8");
        assert_eq!(videos[0].quality, "HLS");
    }

    #[test]
    fn site_auto_detect_and_hints_work() {
        let html = r#"
            <html lang="en-US">
              <head><title>Watch Anime Online - TestStream</title></head>
              <body>
                <form action="/search"><input type="search" name="keyword" /></form>
                <div class="film_list-wrap">
                  <div class="flw-item"><a href="/a/1"><img src="/1.jpg" /><h3>One</h3></a></div>
                  <div class="flw-item"><a href="/a/2"><img src="/2.jpg" /><h3>Two</h3></a></div>
                  <div class="flw-item"><a href="/a/3"><img src="/3.jpg" /><h3>Three</h3></a></div>
                </div>
                <a class="next-page" href="?page=2">Next</a>
              </body>
            </html>
        "#;
        let rep = detect_from_html("https://teststream.example/home", html, 200);
        assert_eq!(rep.lang, "en");
        assert_eq!(rep.matched_cards_count, 3);
        assert_eq!(rep.popular_selector.as_deref(), Some(".film_list-wrap .flw-item"));
        assert_eq!(
            rep.search_url_template.as_deref(),
            Some("https://teststream.example/search?keyword={{query}}")
        );
        assert_eq!(rep.next_page_selector.as_deref(), Some("a.next-page"));
        assert!(!rep.challenge_detected);

        let guard = detect_from_html(
            "https://guarded.example",
            "<title>Just a moment...</title>",
            403,
        );
        assert!(guard.challenge_detected);
        assert!(friendly_stage_hint("popular", "HTTP 403 Forbidden").contains("Sync"));
    }

    #[test]
    fn site_auto_detect_extracts_details_entries_and_content() {
        let details_html = r#"
            <html>
              <body>
                <h1 class="anime-title">Solo Leveling</h1>
                <img class="poster" src="/covers/sl.jpg" />
                <div class="synopsis">A weak hunter rises through the Shadow Monarch system.</div>
                <div class="genres"><a>Action</a><a>Fantasy</a></div>
                <span class="status">Ongoing</span>
                <ul class="episode-list">
                  <li><a href="/watch/sl-1">Episode 1</a></li>
                  <li><a href="/watch/sl-2">Episode 2</a></li>
                </ul>
                <button class="server-btn" data-embed="/embed/1">VidStream</button>
              </body>
            </html>
        "#;
        let rep = detect_from_html("https://anime.example/anime/sl", details_html, 200);
        assert_eq!(rep.details_title_selector.as_deref(), Some("h1.anime-title"));
        assert_eq!(rep.details_cover_selector.as_deref(), Some("img.poster"));
        assert_eq!(rep.details_synopsis_selector.as_deref(), Some(".synopsis"));
        assert_eq!(rep.details_genres_selector.as_deref(), Some(".genres a"));
        assert_eq!(rep.details_status_selector.as_deref(), Some(".status"));
        assert_eq!(rep.entries_item_selector.as_deref(), Some(".episode-list li"));
        assert_eq!(rep.entries_name_selector.as_deref(), Some("a"));
        assert_eq!(rep.entries_url_selector.as_deref(), Some("a"));
        assert_eq!(rep.entries_count, 2);
        assert_eq!(rep.anime_server_selector.as_deref(), Some(".server-btn"));

        let novel_html = r#"
            <html><body>
              <div id="chapter-content">
                <p>First paragraph of a long fantasy chapter that introduces the world and characters clearly.</p>
                <p>Second paragraph continues the story with rich narrative prose and dialogue across the scene.</p>
              </div>
            </body></html>
        "#;
        let novel_rep = detect_from_html("https://novel.example/ch/1", novel_html, 200);
        assert_eq!(novel_rep.novel_content_selector.as_deref(), Some("#chapter-content"));

        let home_html = r#"
            <html><body>
              <div class="film_list-wrap">
                <div class="flw-item"><a href="/anime/first-show"><img src="/1.jpg" /><h3>First</h3></a></div>
                <div class="flw-item"><a href="/anime/second-show"><img src="/2.jpg" /><h3>Second</h3></a></div>
                <div class="flw-item"><a href="/anime/third-show"><img src="/3.jpg" /><h3>Third</h3></a></div>
              </div>
            </body></html>
        "#;
        let home_rep = detect_from_html("https://anime.example/home", home_html, 200);
        assert_eq!(
            home_rep.sample_item_url.as_deref(),
            Some("https://anime.example/anime/first-show")
        );
    }

    #[tokio::test]
    async fn self_selector_and_packed_js_and_modern_sites_work() {
        // 1. Test :self extraction on Tailwind-style <a href="/title/..."> cards
        let tw_html = r#"
            <html><body>
              <div class="grid gap-4">
                <a href="/title/one" class="rounded-lg overflow-hidden block"><img src="/1.jpg" /><p class="font-semibold">Title One</p></a>
                <a href="/title/two" class="rounded-lg overflow-hidden block"><img src="/2.jpg" /><p class="font-semibold">Title Two</p></a>
                <a href="/title/three" class="rounded-lg overflow-hidden block"><img src="/3.jpg" /><p class="font-semibold">Title Three</p></a>
              </div>
            </body></html>
        "#;
        let rep = detect_from_html("https://comix.example/", tw_html, 200);
        assert_eq!(rep.popular_selector.as_deref(), Some("a[href*='/title/']"));
        assert_eq!(rep.url_selector.as_deref(), Some(":self"));

        let mut bp = example_manga_blueprint();
        bp.meta.base_url = "https://comix.example".into();
        let pop = bp.feeds.popular.as_mut().unwrap();
        if let Some(PipelineStep::ExtractHtml { item_selector, .. }) = pop.pipeline.get_mut(1) {
            *item_selector = rep.popular_selector.clone();
        }
        pop.fields.title.selector = rep.title_selector.clone();
        pop.fields.url.selector = rep.url_selector.clone();

        let mock = Arc::new(MockTransport::new());
        mock.register(HttpMethod::Get, "https://comix.example/popular?page=1", tw_html)
            .await;
        let runner = BlueprintRunner::with_transport(bp, mock, None);
        let feed = runner.fetch_popular(1).await.unwrap();
        assert_eq!(feed.items.len(), 3);
        assert_eq!(feed.items[0].title, "Title One");
        assert_eq!(feed.items[0].url, "https://comix.example/title/one");

        // 2. Test Dean Edwards p,a,c,k,e,d JS unpacker (Kwik/AnimePahe style)
        let packed = r#"<script>eval(function(p,a,c,k,e,d){e=function(c){return c.toString(36)};if(!''.replace(/^/,String)){while(c--){d[c.toString(a)]=k[c]||c.toString(a)}k=[function(e){return d[e]}];e=function(){return'\\w+'};c=1};while(c--){if(k[c]){p=p.replace(new RegExp('\\b'+e(c)+'\\b','g'),k[c])}}return p}('5 0="4://3.2/1/6.7";',8,8,'src|vault|example|cdn|https|const|master|m3u8'.split('|'),0,{}))</script>"#;
        let hosts = hosts::HostPresetRegistry::default();
        let streams = hosts.try_builtin_direct("https://kwik.example/e/1", Some(packed)).unwrap();
        assert_eq!(streams[0].url, "https://cdn.example/vault/master.m3u8");
        assert_eq!(streams[0].quality, "HLS");

        // 3. Test Comix initial-data hydration & Gotaku SPA shell detection
        let hydration = detect_from_html(
            "https://comix.example/",
            r#"<html><head><title>Comix</title><script type="application/json" id="initial-data">{"queries":{}}</script></head><body></body></html>"#,
            200,
        );
        assert_eq!(hydration.architecture, "SSR JSON Hydration");

        let spa = detect_from_html(
            "https://gotaku.example/",
            r#"<html><head><title>Gotaku</title></head><body><div id="root"></div><script type="module" src="/main.js"></script></body></html>"#,
            200,
        );
        assert_eq!(spa.architecture, "React / Vite SPA");
    }

    #[tokio::test]
    async fn universal_iframe_srcset_pagination_and_script_catalog_work() {
        // 1. Test pagination URL template, server attr detection, and __NEXT_DATA__ JSON catalog discovery
        let ssr_html = r#"
            <html>
              <head>
                <script id="__NEXT_DATA__" type="application/json">
                  {"props":{"pageProps":{"trending":[{"title":"Next Anime","slug":"/anime/next-1","cover":"//cdn.example.com/poster.jpg"},{"title":"Next Two","slug":"/anime/next-2","cover":"//cdn.example.com/poster2.jpg"}]}}}
                </script>
              </head>
              <body>
                <a class="next-page" href="/catalog?page=2">Next</a>
                <button class="server-btn" data-video="/player/99">Mirror 1</button>
              </body>
            </html>
        "#;
        let rep = detect_from_html("https://next.example/catalog", ssr_html, 200);
        assert_eq!(
            rep.next_page_url_template.as_deref(),
            Some("https://next.example/catalog?page={{page}}")
        );
        assert_eq!(rep.anime_server_attr.as_deref(), Some("data-video"));
        assert_eq!(rep.script_selector.as_deref(), Some("script#__NEXT_DATA__"));
        assert_eq!(
            rep.script_items_path.as_deref(),
            Some("$.props.pageProps.trending[*]")
        );
        assert_eq!(rep.script_title_path.as_deref(), Some("$.title"));
        assert_eq!(rep.script_url_path.as_deref(), Some("$.slug"));
        assert_eq!(rep.script_cover_path.as_deref(), Some("$.cover"));

        // 2. Test srcset & protocol-relative // CDN URL cleaning in manga pages
        let mut manga_bp = example_manga_blueprint();
        manga_bp.meta.base_url = "https://manga.example.com".into();
        if let Some(m) = manga_bp.content.manga.as_mut() {
            m.image_url.attr = Some("srcset|data-src|src".into());
        }
        let mock = Arc::new(MockTransport::new());
        mock.register(
            HttpMethod::Get,
            "https://manga.example.com/read/1",
            r#"<div class="reader"><img class="page" srcset="//cdn.example.com/p1-800.webp 800w, //cdn.example.com/p1-1200.webp 1200w" /></div>"#,
        )
        .await;
        let pages = BlueprintRunner::with_transport(manga_bp, mock.clone(), None)
            .fetch_manga_pages("https://manga.example.com/read/1")
            .await
            .unwrap();
        assert_eq!(pages[0].image_url, "https://cdn.example.com/p1-800.webp");

        // 3. Test 1-hop iframe follower with packed JS inside the iframe
        let mut anime_bp = example_anime_blueprint();
        anime_bp.content.anime.as_mut().unwrap().server_pipeline.clear();
        anime_bp.content.anime.as_mut().unwrap().video_pipeline = vec![PipelineStep::HostResolve {
            id: None,
            url_var: "serverUrl".into(),
            preset_id: None,
            save_as: "videos".into(),
        }];
        mock.register(
            HttpMethod::Get,
            "https://anime.example.com/watch/ep-7",
            r#"<html><body><iframe src="https://embed.example.net/v/777"></iframe></body></html>"#,
        )
        .await;
        mock.register(
            HttpMethod::Get,
            "https://embed.example.net/v/777",
            r#"<script>eval(function(p,a,c,k,e,d){return p}('0("https://hls.example.net/stream/index.m3u8");',1,1,'play'.split('|'),0,{}))</script>"#,
        )
        .await;
        let videos = BlueprintRunner::with_transport(anime_bp, mock, None)
            .fetch_anime_videos("https://anime.example.com/watch/ep-7", None)
            .await
            .unwrap();
        assert_eq!(videos.len(), 1);
        assert_eq!(videos[0].url, "https://hls.example.net/stream/index.m3u8");
    }

    #[test]
    fn diagnosis_webflow_redirect_and_cleaner_work() {
        // 1. Origin 502 Bad Gateway -> SiteDown (not Cloudflare)
        let down = detect_from_response(
            "https://www.novelstime.com/",
            "https://www.novelstime.com/",
            502,
            &BTreeMap::new(),
            "<html><head><title>novelstime.com | 502: Bad gateway</title></head></html>",
        );
        assert_eq!(down.diagnosis, SiteDiagnosis::SiteDown);
        assert!(!down.challenge_detected);
        assert!(friendly_stage_hint("popular", "HTTP 502 Bad Gateway").contains("origin server"));

        // 2. Cloudflare 403 with Cf-Mitigated header -> CloudflareOrGuard
        let mut cf_headers = BTreeMap::new();
        cf_headers.insert("Cf-Mitigated".into(), "challenge".into());
        let cf = detect_from_response(
            "https://novelcult.com/",
            "https://novelcult.com/",
            403,
            &cf_headers,
            "<html><head><title>Just a moment...</title></head></html>",
        );
        assert_eq!(cf.diagnosis, SiteDiagnosis::CloudflareOrGuard);
        assert!(cf.challenge_detected);

        // 3. Full 200 OK Webflow novel page with Turnstile script + domain redirect -> NOT blocked!
        let padding = "<div>novel content</div>".repeat(700);
        let webflow_html = format!(
            r#"<html><head><title>MVLEMPYR Novel</title><script src="https://challenges.cloudflare.com/turnstile/v0/api.js"></script></head>
            <body data-wf-page-id="12345">
              <div class="w-dyn-item"><a href="/novel/a"><img src="/a.jpg"/><h3>Novel A</h3></a></div>
              <div class="w-dyn-item"><a href="/novel/b"><img src="/b.jpg"/><h3>Novel B</h3></a></div>
              <div class="w-dyn-item"><a href="/novel/c"><img src="/c.jpg"/><h3>Novel C</h3></a></div>
              {padding}
            </body></html>"#
        );
        let wf = detect_from_response(
            "https://www.mvlempyr.com/",
            "https://www.mvlempyr.io/",
            200,
            &BTreeMap::new(),
            &webflow_html,
        );
        assert!(!wf.challenge_detected);
        assert_eq!(wf.diagnosis, SiteDiagnosis::Ok);
        assert_eq!(wf.template_family, "webflow");
        assert_eq!(wf.redirected_host.as_deref(), Some("www.mvlempyr.io"));
        assert_eq!(wf.matched_cards_count, 3);

        // 4. Upgraded novel cleaner strips script/style/iframe/empty <p> and resolves data-lazy-src/srcset
        let messy_novel = r#"
            <div id="chapter-content">
              <script>alert('ad')</script>
              <style>.x{color:red}</style>
              <p>   </p>
              <p>Chapter opening paragraph.</p>
              <img data-lazy-src="//cdn.novel.example/art.webp" alt="Art" />
              <div class="ad-box"></div>
              <p>Chapter ending paragraph.</p>
            </div>
        "#;
        let cleaned = extract::clean_novel_chapter(
            messy_novel,
            "#chapter-content",
            &[],
            true,
            aniyomi_blueprint::NovelOutputFormat::CleanHtml,
            "https://novel.example/ch/1",
        )
        .unwrap();
        assert!(!cleaned.html.contains("alert('ad')"));
        assert!(!cleaned.html.contains("color:red"));
        assert!(!cleaned.html.contains("ad-box"));
        assert!(cleaned.html.contains("https://cdn.novel.example/art.webp"));
        assert!(cleaned.text.contains("Chapter opening paragraph."));
        assert!(cleaned.text.contains("Chapter ending paragraph."));
    }
}
