use crate::error::EngineError;
use crate::transport::{CookieEntry, HttpTransport, ReqwestTransport, TransportRequest};
use aniyomi_blueprint::{HttpMethod, MediaType};
use scraper::{ElementRef, Html, Selector};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SiteDiagnosis {
    Ok,
    SiteDown,
    CloudflareOrGuard,
    MirrorRedirect,
    SpaNeedsBrowser,
    SelectorMismatch,
    NetworkTimeout,
}

impl Default for SiteDiagnosis {
    fn default() -> Self {
        Self::Ok
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteDetectionReport {
    pub site_title: String,
    pub lang: String,
    pub architecture: String,
    #[serde(default)]
    pub template_family: String,
    #[serde(default)]
    pub diagnosis: SiteDiagnosis,
    #[serde(default)]
    pub http_status: u16,
    #[serde(default)]
    pub final_url: String,
    #[serde(default)]
    pub redirected_host: Option<String>,
    pub suggested_media_type: MediaType,
    pub challenge_detected: bool,
    pub has_next_data: bool,
    pub matched_cards_count: usize,
    pub popular_selector: Option<String>,
    pub title_selector: Option<String>,
    pub url_selector: Option<String>,
    pub cover_selector: Option<String>,
    pub next_page_selector: Option<String>,
    pub search_url_template: Option<String>,
    #[serde(default)]
    pub details_title_selector: Option<String>,
    #[serde(default)]
    pub details_cover_selector: Option<String>,
    #[serde(default)]
    pub details_synopsis_selector: Option<String>,
    #[serde(default)]
    pub details_genres_selector: Option<String>,
    #[serde(default)]
    pub details_status_selector: Option<String>,
    #[serde(default)]
    pub entries_item_selector: Option<String>,
    #[serde(default)]
    pub entries_name_selector: Option<String>,
    #[serde(default)]
    pub entries_url_selector: Option<String>,
    #[serde(default)]
    pub entries_count: usize,
    #[serde(default)]
    pub novel_content_selector: Option<String>,
    #[serde(default)]
    pub manga_page_selector: Option<String>,
    #[serde(default)]
    pub anime_server_selector: Option<String>,
    #[serde(default)]
    pub anime_server_attr: Option<String>,
    #[serde(default)]
    pub next_page_url_template: Option<String>,
    #[serde(default)]
    pub script_selector: Option<String>,
    #[serde(default)]
    pub script_items_path: Option<String>,
    #[serde(default)]
    pub script_title_path: Option<String>,
    #[serde(default)]
    pub script_url_path: Option<String>,
    #[serde(default)]
    pub script_cover_path: Option<String>,
    #[serde(default)]
    pub sample_item_url: Option<String>,
    pub hints: Vec<String>,
}

const KNOWN_CARD_SELECTORS: &[&str] = &[
    ".film_list-wrap .flw-item",
    ".listupd .bs",
    ".page-item-detail",
    ".c-tabs-item__content",
    ".anime-card",
    ".manga-card",
    ".novel-item",
    ".book-item",
    ".w-dyn-item",
    ".items .item",
    "article.bs",
    "article[class*='card']",
    "div[class*='card']",
    "a[href*='/title/']",
    "a[href*='/anime/']",
    "a[href*='/watch/']",
    "a[href*='/info/']",
    "a[href*='/manga/']",
    "a[href*='/comic/']",
    "a[href*='/series/']",
    "a[href*='/novel/']",
    "a[href*='/book/']",
    ".grid > div",
    ".grid > a",
    ".post-item",
    "ul.items > li",
];

const KNOWN_NEXT_SELECTORS: &[&str] = &[
    "a[rel='next']",
    "a.next",
    ".pagination a.next",
    ".pagination li.next a",
    "a.next-page",
    "a.page-numbers.next",
    ".nav-previous a",
];

pub async fn auto_detect_site(
    url: &str,
    user_agent: Option<&str>,
    cookies: &[CookieEntry],
) -> Result<SiteDetectionReport, EngineError> {
    let ua = user_agent
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string());
    let transport = ReqwestTransport::new(ua, 20, 4.0, cookies)?;
    let resp = transport
        .execute_raw(TransportRequest {
            method: HttpMethod::Get,
            url: url.to_string(),
            headers: BTreeMap::new(),
            body: None,
            content_type: None,
        })
        .await?;

    Ok(detect_from_response(
        url,
        &resp.final_url,
        resp.status,
        &resp.headers,
        &resp.body,
    ))
}

pub fn detect_from_html(url: &str, html: &str, status: u16) -> SiteDetectionReport {
    detect_from_response(url, url, status, &BTreeMap::new(), html)
}

pub fn detect_from_response(
    original_url: &str,
    final_url: &str,
    status: u16,
    headers: &BTreeMap<String, String>,
    html: &str,
) -> SiteDetectionReport {
    let url = if final_url.trim().is_empty() {
        original_url
    } else {
        final_url
    };
    let doc = Html::parse_document(html);
    let lower_html = html.to_lowercase();

    let site_title = Selector::parse("title")
        .ok()
        .and_then(|sel| doc.select(&sel).next())
        .map(|el| el.text().collect::<String>().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            Url::parse(url)
                .ok()
                .and_then(|u| u.host_str().map(|h| h.to_string()))
                .unwrap_or_else(|| "Target Site".into())
        });
    let lower_title = site_title.to_lowercase();

    let lang = Selector::parse("html")
        .ok()
        .and_then(|sel| doc.select(&sel).next())
        .and_then(|el| el.value().attr("lang"))
        .map(|l| l.split(['-', '_']).next().unwrap_or("en").to_lowercase())
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| "en".into());

    let redirected_host = {
        let orig_host = Url::parse(original_url)
            .ok()
            .and_then(|u| u.host_str().map(|s| s.to_lowercase()));
        let fin_host = Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(|s| s.to_lowercase()));
        match (orig_host, fin_host) {
            (Some(a), Some(b))
                if a.trim_start_matches("www.") != b.trim_start_matches("www.") =>
            {
                Some(b)
            }
            _ => None,
        }
    };

    let cf_mitigated = headers
        .iter()
        .any(|(k, v)| k.eq_ignore_ascii_case("cf-mitigated") && v.to_lowercase().contains("challenge"));

    let site_down = matches!(status, 500 | 502 | 504 | 520..=527)
        || (status == 503
            && !lower_html.contains("cf-browser-verification")
            && !lower_title.contains("just a moment")
            && !cf_mitigated)
        || lower_title.contains("bad gateway")
        || lower_title.contains("gateway time-out");

    // Avoid false-positive challenge flags on full 200 OK pages that merely embed a Turnstile widget
    // for login/comments (e.g., Webflow novel sites).
    let challenge_detected = !site_down
        && (cf_mitigated
            || status == 403
            || (status == 503
                && (lower_html.contains("cf-browser-verification")
                    || lower_title.contains("just a moment")))
            || lower_title.contains("just a moment")
            || lower_title.contains("attention required! | cloudflare")
            || lower_title.contains("ddos-guard")
            || (html.len() < 15_000
                && (lower_html.contains("cf-browser-verification")
                    || lower_html.contains("challenges.cloudflare.com")
                    || lower_html.contains("ddos-guard"))));

    let has_next_data = Selector::parse("script#__NEXT_DATA__")
        .ok()
        .map(|sel| doc.select(&sel).next().is_some())
        .unwrap_or(false);
    let has_initial_data = Selector::parse("script#initial-data, script#__INITIAL_STATE__, script#boot")
        .ok()
        .map(|sel| doc.select(&sel).next().is_some())
        .unwrap_or(false)
        || html.contains("self.__next_f");
    let has_nuxt = lower_html.contains("__nuxt__") || lower_html.contains("__nuxt_data__");
    let is_madara = lower_html.contains("wp-manga")
        || Selector::parse(".page-item-detail")
            .ok()
            .map(|sel| doc.select(&sel).next().is_some())
            .unwrap_or(false);
    let is_webflow = lower_html.contains("data-wf-page-id")
        || lower_html.contains("webflow.com")
        || Selector::parse(".w-dyn-item")
            .ok()
            .map(|sel| doc.select(&sel).next().is_some())
            .unwrap_or(false);
    let anchor_count = Selector::parse("a[href]")
        .ok()
        .map(|s| doc.select(&s).take(8).count())
        .unwrap_or(0);
    let is_spa_shell = !challenge_detected
        && !site_down
        && anchor_count < 5
        && Selector::parse("#root, #app, #__next")
            .ok()
            .map(|sel| doc.select(&sel).next().is_some())
            .unwrap_or(false);

    let suggested_media_type = infer_media_type(url, &site_title, &lower_html);

    let mut hints = Vec::new();
    if let Some(ref new_host) = redirected_host {
        hints.push(format!(
            "Site redirected to mirror `{new_host}`. Tap Switch Mirror to update Base URL."
        ));
    }
    if site_down {
        hints.push(format!(
            "Origin server appears down (HTTP {status}). This is a website outage, not a broken selector."
        ));
    } else if challenge_detected {
        hints.push(
            "Site returned a Cloudflare / bot guard. Open it in the built-in browser, clear the check, and tap Sync Cookies & UA."
                .into(),
        );
    }
    if has_next_data {
        hints.push("Detected Next.js SSR JSON (<script id=\"__NEXT_DATA__\">). ScriptJson steps can read structured data directly.".into());
    } else if has_initial_data {
        hints.push("Detected inline SSR JSON hydration (<script id=\"initial-data\"> / Next RSC). Open in Browser to pick rendered Tailwind cards or use Network tab JSON import.".into());
    } else if is_spa_shell {
        hints.push("Detected client-rendered SPA (<div id=\"root\">). Click Open to load it in the right browser, then click Auto-Detect or use the Network tab to import its JSON API.".into());
    } else if has_nuxt {
        hints.push("Detected Nuxt SSR hydration state on this page.".into());
    }
    if is_madara {
        hints.push("Detected WordPress / Madara layout (.page-item-detail cards).".into());
    }
    if is_webflow {
        hints.push("Detected Webflow CMS layout (.w-dyn-item / data-wf-page-id).".into());
    }

    // 1. Find card list selector via known templates or structural cluster heuristic
    let (popular_selector, matched_cards_count, sample_card) = detect_card_selector(&doc);
    if let Some(ref sel) = popular_selector {
        hints.push(format!(
            "Found {matched_cards_count} repeating item card(s) matching `{sel}`."
        ));
    } else if !challenge_detected && !site_down && !is_spa_shell {
        hints.push(
            "No standard card grid matched automatically. Open the site in the built-in browser, tap Pick, and tap any anime/manga/novel card."
                .into(),
        );
    }

    // 2. Infer sample item URL and child title / link / cover selectors inside sample card
    let sample_item_url = sample_card.and_then(|card| extract_card_href(card, url));
    let (title_selector, url_selector, cover_selector) = match sample_card {
        Some(card) => infer_card_children(card),
        None => (
            Some("h3, h2, .title, a".into()),
            Some("a".into()),
            Some("img".into()),
        ),
    };

    // 3. Detect pagination next selector & paginated URL template
    let next_page_selector = KNOWN_NEXT_SELECTORS.iter().find_map(|sel| {
        Selector::parse(sel)
            .ok()
            .and_then(|s| doc.select(&s).next().map(|_| (*sel).to_string()))
    });
    let next_page_url_template = next_page_selector
        .as_deref()
        .and_then(|sel| infer_pagination_url_template(&doc, sel, url));
    if let Some(ref next_sel) = next_page_selector {
        hints.push(format!("Detected pagination next link: `{next_sel}`."));
    }

    // 4. Detect search form
    let search_url_template = detect_search_template(&doc, url);
    if let Some(ref search_tpl) = search_url_template {
        hints.push(format!("Detected search endpoint: `{search_tpl}`."));
    }

    // 5. Detect details page selectors (works when user inspects a series/info page)
    let (
        details_title_selector,
        details_cover_selector,
        details_synopsis_selector,
        details_genres_selector,
        details_status_selector,
    ) = detect_details_selectors(&doc);
    if details_synopsis_selector.is_some() || details_genres_selector.is_some() {
        hints.push("Detected series Details selectors (title, synopsis, cover, genres).".into());
    }

    // 6. Detect episode/chapter list selectors
    let (entries_item_selector, entries_name_selector, entries_url_selector, entries_count) =
        detect_entries_selectors(&doc);
    if let Some(ref entry_sel) = entries_item_selector {
        hints.push(format!(
            "Found {entries_count} episode/chapter row(s) matching `{entry_sel}`."
        ));
    }

    // 7. Detect media / reader content selectors
    let (novel_content_selector, manga_page_selector, anime_server_selector, anime_server_attr) =
        detect_content_selectors(&doc);
    if let Some(ref s) = novel_content_selector {
        hints.push(format!("Detected novel reader body `{s}`."));
    }
    if let Some(ref s) = manga_page_selector {
        hints.push(format!("Detected manga reader images `{s}`."));
    }
    if let Some(ref s) = anime_server_selector {
        hints.push(format!("Detected video server/embed selector `{s}`."));
    }

    // 8. Auto-discover SSR embedded JSON catalog when HTML has < 3 cards or JSON script is present
    let (script_selector, script_items_path, script_title_path, script_url_path, script_cover_path) =
        if matched_cards_count < 3 {
            detect_script_catalog(&doc)
        } else {
            (None, None, None, None, None)
        };
    if let Some(ref path) = script_items_path {
        hints.push(format!(
            "Auto-discovered embedded JSON catalog array at `{path}`."
        ));
    }

    let architecture = if site_down {
        format!("Site Down (HTTP {status})")
    } else if challenge_detected {
        "Guarded / Challenge".into()
    } else if has_next_data {
        "Next.js SSR".into()
    } else if has_initial_data {
        "SSR JSON Hydration".into()
    } else if is_madara {
        "WordPress / Madara".into()
    } else if is_webflow {
        "Webflow CMS".into()
    } else if has_nuxt {
        "Nuxt SSR".into()
    } else if is_spa_shell {
        "React / Vite SPA".into()
    } else if matched_cards_count > 0 {
        "HTML Card Grid".into()
    } else {
        "Custom / API Driven".into()
    };

    let template_family = if is_madara {
        "madara"
    } else if is_webflow {
        "webflow"
    } else if has_next_data {
        "nextjs_ssr"
    } else if has_initial_data {
        "ssr_json"
    } else if is_spa_shell {
        "spa_api"
    } else if matched_cards_count > 0 {
        "html_grid"
    } else {
        "custom"
    }
    .to_string();

    let diagnosis = if site_down {
        SiteDiagnosis::SiteDown
    } else if challenge_detected {
        SiteDiagnosis::CloudflareOrGuard
    } else if is_spa_shell {
        SiteDiagnosis::SpaNeedsBrowser
    } else if redirected_host.is_some() && matched_cards_count == 0 && script_items_path.is_none() {
        SiteDiagnosis::MirrorRedirect
    } else if matched_cards_count == 0
        && script_items_path.is_none()
        && entries_count == 0
        && novel_content_selector.is_none()
        && manga_page_selector.is_none()
        && details_synopsis_selector.is_none()
    {
        SiteDiagnosis::SelectorMismatch
    } else {
        SiteDiagnosis::Ok
    };

    SiteDetectionReport {
        site_title,
        lang,
        architecture,
        template_family,
        diagnosis,
        http_status: status,
        final_url: url.to_string(),
        redirected_host,
        suggested_media_type,
        challenge_detected,
        has_next_data,
        matched_cards_count,
        popular_selector,
        title_selector,
        url_selector,
        cover_selector,
        next_page_selector,
        search_url_template,
        details_title_selector,
        details_cover_selector,
        details_synopsis_selector,
        details_genres_selector,
        details_status_selector,
        entries_item_selector,
        entries_name_selector,
        entries_url_selector,
        entries_count,
        novel_content_selector,
        manga_page_selector,
        anime_server_selector,
        anime_server_attr,
        next_page_url_template,
        script_selector,
        script_items_path,
        script_title_path,
        script_url_path,
        script_cover_path,
        sample_item_url,
        hints,
    }
}

pub fn friendly_stage_hint(stage: &str, detail: &str) -> String {
    let low = detail.to_lowercase();
    if low.contains("502") || low.contains("504") || low.contains("bad gateway") || low.contains("522") || low.contains("524") {
        return "The website's origin server appears down (502/504/52x). This is not a selector bug — retry later or switch mirror.".into();
    }
    if low.contains("405") {
        return "The site rejected the request method (HTTP 405 — usually POST sent to a GET/SPA page). Reset search to GET, or open the site in Browser, search once, and pick the captured API.".into();
    }
    if low.contains("404") {
        return "Page not found (HTTP 404). Open the site in Browser, navigate to the real listing/search page, and scan or copy that URL.".into();
    }
    if low.contains("403") || low.contains("401") || low.contains("cloudflare") {
        return "The site blocked the request (403/401). Open the site in the built-in browser, pass any check or login, tap Sync, then retry.".into();
    }
    if low.contains("0 items") || low.contains("empty") || low.contains("did not find") {
        return match stage {
            "popular" | "latest" | "search" => {
                "No series cards matched via plain HTTP. If the site uses JavaScript (React/Vite/SPA), open Browser, wait for cards to load, and tap a captured JSON API or Scan DOM.".into()
            }
            "details" => {
                "Title or cover wasn't found. Open a specific anime/manga/novel info page in the built-in browser and Pick the title and synopsis.".into()
            }
            "entries" => {
                "No episodes or chapters matched. Open a series page where the episode/chapter list is visible and Pick one episode link.".into()
            }
            "content" => {
                "No video/page/text found. If media loads from an external player or API, check the Network tab or add a HostResolve step.".into()
            }
            _ => "Stage returned empty results — verify the URL and selectors in the built-in browser.".into(),
        };
    }
    if low.contains("timed out") || low.contains("timeout") {
        return "Request timed out. Verify your internet connection and that the URL is reachable in the built-in browser.".into();
    }
    detail.to_string()
}

fn infer_media_type(url: &str, title: &str, lower_html: &str) -> MediaType {
    let combined = format!("{} {} {}", url.to_lowercase(), title.to_lowercase(), &lower_html[..lower_html.len().min(6000)]);
    let novel_score = ["novel", "lightnovel", "webnovel", "chapter-content", "read-novel", "ranobe"]
        .iter()
        .filter(|k| combined.contains(*k))
        .count();
    let manga_score = ["manga", "manhwa", "manhua", "webtoon", "comic", "wp-manga"]
        .iter()
        .filter(|k| combined.contains(*k))
        .count();
    let anime_score = ["anime", "episode", "watch", "sub", "dub", "donghua"]
        .iter()
        .filter(|k| combined.contains(*k))
        .count();

    if novel_score > manga_score && novel_score >= anime_score && novel_score > 0 {
        MediaType::Novel
    } else if manga_score > anime_score && manga_score > 0 {
        MediaType::Manga
    } else {
        MediaType::Anime
    }
}

fn detect_card_selector<'a>(doc: &'a Html) -> (Option<String>, usize, Option<ElementRef<'a>>) {
    for &sel_str in KNOWN_CARD_SELECTORS {
        if let Ok(sel) = Selector::parse(sel_str) {
            let matches: Vec<ElementRef<'a>> = doc.select(&sel).collect();
            let valid_count = matches
                .iter()
                .filter(|el| has_anchor_and_visual_or_heading(**el))
                .count();
            if valid_count >= 3 {
                let first = matches
                    .into_iter()
                    .find(|el| has_anchor_and_visual_or_heading(*el));
                return (Some(sel_str.to_string()), valid_count, first);
            }
        }
    }

    // Fallback structural detector: find a repeated class container with >= 4 card-like items
    let mut class_counts: HashMap<String, Vec<ElementRef<'a>>> = HashMap::new();
    if let Ok(div_sel) = Selector::parse("article, li, div, a") {
        for el in doc.select(&div_sel) {
            if !has_anchor_and_visual_or_heading(el) {
                continue;
            }
            for cls in el.value().classes() {
                if cls.len() >= 3
                    && cls.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                    && !cls.starts_with("col")
                    && !cls.starts_with("flex")
                    && !cls.starts_with("grid")
                    && !cls.starts_with("w-")
                    && !cls.starts_with("h-")
                    && !cls.starts_with("p-")
                    && !cls.starts_with("px-")
                    && !cls.starts_with("py-")
                    && !cls.starts_with("m-")
                    && !cls.starts_with("mx-")
                    && !cls.starts_with("my-")
                    && !cls.starts_with("gap-")
                    && !cls.starts_with("text-")
                    && !cls.starts_with("bg-")
                    && !cls.starts_with("rounded")
                    && !cls.starts_with("border")
                    && !cls.starts_with("shadow")
                    && !cls.starts_with("overflow")
                    && !cls.starts_with("relative")
                    && !cls.starts_with("absolute")
                    && !cls.starts_with("transition")
                    && !cls.starts_with("duration-")
                    && !cls.starts_with("group")
                    && !cls.starts_with("block")
                {
                    let key = format!("{}.{}", el.value().name(), cls);
                    class_counts.entry(key).or_default().push(el);
                }
            }
        }
    }

    let best = class_counts
        .into_iter()
        .filter(|(_, items)| items.len() >= 4 && items.len() <= 120)
        .max_by_key(|(_, items)| items.len());

    match best {
        Some((sel, items)) => {
            let count = items.len();
            let first = items.into_iter().next();
            (Some(sel), count, first)
        }
        None => (None, 0, None),
    }
}

fn has_anchor_and_visual_or_heading(el: ElementRef<'_>) -> bool {
    let has_a = Selector::parse("a[href]")
        .ok()
        .map(|s| el.select(&s).next().is_some())
        .unwrap_or(false)
        || (el.value().name() == "a" && el.value().attr("href").is_some());
    if !has_a {
        return false;
    }
    let has_img = Selector::parse("img, picture img, [style*='background-image']")
        .ok()
        .map(|s| el.select(&s).next().is_some())
        .unwrap_or(false);
    let has_heading = Selector::parse("h1, h2, h3, h4, .title, .name, [class*='title']")
        .ok()
        .map(|s| el.select(&s).next().is_some())
        .unwrap_or(false);
    has_img || has_heading
}

fn infer_card_children(card: ElementRef<'_>) -> (Option<String>, Option<String>, Option<String>) {
    let is_anchor = card.value().name() == "a";
    let title_sel = [
        "h3",
        "h2",
        "h4",
        ".title",
        ".name",
        ".film-name a",
        "[class*='title']",
        "p",
        "a[title]",
    ]
    .iter()
    .find(|s| {
        Selector::parse(s)
            .ok()
            .and_then(|sel| card.select(&sel).next())
            .map(|el| !el.text().collect::<String>().trim().is_empty())
            .unwrap_or(false)
    })
    .map(|s| (*s).to_string())
    .or_else(|| Some(if is_anchor { ":self" } else { "a" }.into()));

    let url_sel = if is_anchor {
        Some(":self".into())
    } else {
        Some("a".into())
    };

    let cover_sel = Selector::parse("img")
        .ok()
        .and_then(|s| card.select(&s).next())
        .map(|_| "img".to_string());

    (title_sel, url_sel, cover_sel)
}

fn detect_search_template(doc: &Html, page_url: &str) -> Option<String> {
    let form_sel = Selector::parse("form").ok()?;
    let input_sel = Selector::parse("input").ok()?;
    let base = Url::parse(page_url).ok()?;

    for form in doc.select(&form_sel) {
        let action = form.value().attr("action").unwrap_or("/search");
        for input in form.select(&input_sel) {
            let typ = input.value().attr("type").unwrap_or("text");
            let name = input.value().attr("name").unwrap_or("");
            if typ == "search"
                || matches!(
                    name.to_lowercase().as_str(),
                    "q" | "s" | "query" | "keyword" | "keywords" | "search"
                )
            {
                let param = if name.is_empty() { "q" } else { name };
                if let Ok(mut target) = base.join(action) {
                    target.set_query(Some(&format!("{param}={{{{query}}}}")));
                    let rendered = target
                        .to_string()
                        .replace("%7B%7Bquery%7D%7D", "{{query}}");
                    return Some(rendered);
                }
            }
        }
    }

    // Fallback for SPAs that render <input type="search"> or placeholder="Search..." without a <form>
    for input in doc.select(&input_sel) {
        let typ = input.value().attr("type").unwrap_or("text");
        let placeholder = input.value().attr("placeholder").unwrap_or("").to_lowercase();
        let name = input.value().attr("name").unwrap_or("");
        if typ == "search" || placeholder.contains("search") {
            let param = if name.is_empty() { "q" } else { name };
            if let Ok(mut target) = base.join("/search") {
                target.set_query(Some(&format!("{param}={{{{query}}}}")));
                let rendered = target
                    .to_string()
                    .replace("%7B%7Bquery%7D%7D", "{{query}}");
                return Some(rendered);
            }
        }
    }
    None
}

fn first_nonempty_selector(doc: &Html, candidates: &[&str]) -> Option<String> {
    candidates.iter().find_map(|sel| {
        let parsed = Selector::parse(sel).ok()?;
        doc.select(&parsed)
            .find(|el| !el.text().collect::<String>().trim().is_empty())
            .map(|_| (*sel).to_string())
    })
}

fn first_present_selector(doc: &Html, candidates: &[&str]) -> Option<String> {
    candidates.iter().find_map(|sel| {
        let parsed = Selector::parse(sel).ok()?;
        doc.select(&parsed).next().map(|_| (*sel).to_string())
    })
}

fn extract_card_href(card: ElementRef<'_>, base_url: &str) -> Option<String> {
    let raw_href = if card.value().name() == "a" {
        card.value().attr("href")
    } else {
        Selector::parse("a[href]")
            .ok()
            .and_then(|s| card.select(&s).next())
            .and_then(|a| a.value().attr("href"))
    }?;
    let trimmed = raw_href.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("javascript:") {
        return None;
    }
    Url::parse(base_url)
        .ok()
        .and_then(|b| b.join(trimmed).ok())
        .map(|u| u.to_string())
}

fn detect_details_selectors(
    doc: &Html,
) -> (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
) {
    let title = first_nonempty_selector(
        doc,
        &[
            "h1.anime-title",
            "h1.entry-title",
            ".post-title h1",
            ".film-name.dynamic-name",
            ".anisc-detail .film-name",
            ".infox h1",
            ".novel-title",
            "h1",
        ],
    );
    let cover = first_present_selector(
        doc,
        &[
            "img.poster",
            ".post-thumb img",
            ".summary_image img",
            ".film-poster img",
            ".thumb img",
            ".novel-cover img",
            "img[class*=\"poster\"]",
            "img[class*=\"cover\"]",
        ],
    );
    let synopsis = first_nonempty_selector(
        doc,
        &[
            ".synopsis",
            ".description",
            ".summary__content",
            ".film-description .text",
            "#synopsis",
            "#summary",
            "[itemprop=\"description\"]",
            ".entry-content p",
            ".desc",
        ],
    );
    let genres = first_nonempty_selector(
        doc,
        &[
            ".genres a",
            ".genres-content a",
            ".genre-info a",
            ".mgen a",
            "a[rel=\"tag\"]",
            "a[href*=\"/genre/\"]",
            ".tags a",
        ],
    );
    let status = first_nonempty_selector(
        doc,
        &[
            ".status",
            ".post-status .summary-content",
            "[itemprop=\"creativeWorkStatus\"]",
        ],
    );
    (title, cover, synopsis, genres, status)
}

fn detect_entries_selectors(
    doc: &Html,
) -> (Option<String>, Option<String>, Option<String>, usize) {
    const CANDIDATES: &[&str] = &[
        ".episode-list li",
        ".episodes-list a",
        ".ep-list a",
        ".eplister ul li",
        ".ss-list a.ep-item",
        "#episodes-list a",
        ".wp-manga-chapter",
        ".listing-chapters_wrap li",
        ".chapter-list li",
        ".chapter-list a",
        "ul.chapters li",
        ".list-chapter li",
        ".row-content-chapter li",
        "a[href*=\"/episode\"]",
        "a[href*=\"/watch\"]",
        "a[href*=\"/chapter\"]",
        "a[href*=\"/read\"]",
    ];

    for sel in CANDIDATES {
        let Ok(parsed) = Selector::parse(sel) else {
            continue;
        };
        let items: Vec<_> = doc.select(&parsed).take(150).collect();
        if items.len() < 2 {
            continue;
        }
        let sample = items[0];
        let is_anchor = sample.value().name() == "a";
        let has_href = if is_anchor {
            sample.value().attr("href").is_some()
        } else {
            Selector::parse("a[href]")
                .ok()
                .and_then(|a| sample.select(&a).next())
                .is_some()
        };
        if !has_href {
            continue;
        }
        let url_sel = if is_anchor {
            Some(":self".to_string())
        } else {
            Some("a".to_string())
        };
        let name_sel = if is_anchor {
            [".ep-title", ".chap-name", "span"]
                .iter()
                .find(|s| {
                    Selector::parse(s)
                        .ok()
                        .and_then(|p| sample.select(&p).next())
                        .map(|el| !el.text().collect::<String>().trim().is_empty())
                        .unwrap_or(false)
                })
                .map(|s| (*s).to_string())
                .or_else(|| Some(":self".to_string()))
        } else {
            ["a", ".chapternum", ".chapter-title"]
                .iter()
                .find(|s| {
                    Selector::parse(s)
                        .ok()
                        .and_then(|p| sample.select(&p).next())
                        .map(|el| !el.text().collect::<String>().trim().is_empty())
                        .unwrap_or(false)
                })
                .map(|s| (*s).to_string())
                .or_else(|| Some(":self".to_string()))
        };
        return (Some((*sel).to_string()), name_sel, url_sel, items.len());
    }
    (None, None, None, 0)
}

fn detect_content_selectors(
    doc: &Html,
) -> (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
) {
    const NOVEL_CANDIDATES: &[&str] = &[
        "#chapter-content",
        ".reading-content",
        ".chapter-content",
        "#chr-content",
        ".text-left",
        ".novel-content",
        "article.chapter",
        ".entry-content",
        "#content",
    ];
    let p_sel = Selector::parse("p").ok();
    let novel = NOVEL_CANDIDATES.iter().find_map(|sel| {
        let parsed = Selector::parse(sel).ok()?;
        let el = doc.select(&parsed).next()?;
        let text_len = el.text().collect::<String>().trim().len();
        let p_count = p_sel
            .as_ref()
            .map(|p| el.select(p).count())
            .unwrap_or(0);
        if text_len >= 120 || p_count >= 2 {
            Some((*sel).to_string())
        } else {
            None
        }
    });

    const MANGA_CANDIDATES: &[&str] = &[
        ".reading-content img",
        ".container-chapter-reader img",
        "#readerarea img",
        ".chapter-images img",
        ".page-break img",
        ".reader-area img",
        "img.wp-manga-chapter-img",
        "img.page-img",
    ];
    let manga = MANGA_CANDIDATES.iter().find_map(|sel| {
        let parsed = Selector::parse(sel).ok()?;
        if doc.select(&parsed).take(2).count() >= 2 {
            Some((*sel).to_string())
        } else {
            None
        }
    });

    let anime_candidates = [
        ".server-btn",
        ".server-item",
        ".servers-list .item",
        ".ps_-block .server-item a",
        ".link-server",
        "button[data-embed]",
        "button[data-src]",
        "[data-video]",
        ".mirror-btn",
        "iframe[src]",
    ];
    let mut anime_server = None;
    let mut anime_attr = None;
    for sel in anime_candidates {
        let Ok(parsed) = Selector::parse(sel) else {
            continue;
        };
        if let Some(el) = doc.select(&parsed).next() {
            anime_server = Some(sel.to_string());
            let attr = [
                "data-video",
                "data-embed",
                "data-src",
                "data-url",
                "data-link",
                "data-frame",
                "src",
                "href",
            ]
            .iter()
            .find(|a| el.value().attr(a).map(|v| !v.trim().is_empty()).unwrap_or(false))
            .map(|a| (*a).to_string())
            .unwrap_or_else(|| "data-embed|data-video|data-src|src|href".into());
            anime_attr = Some(attr);
            break;
        }
    }

    (novel, manga, anime_server, anime_attr)
}

fn infer_pagination_url_template(doc: &Html, next_sel: &str, page_url: &str) -> Option<String> {
    let sel = Selector::parse(next_sel).ok()?;
    let href = doc.select(&sel).next()?.value().attr("href")?.trim();
    if href.is_empty() || href.starts_with('#') || href.starts_with("javascript:") {
        return None;
    }
    let resolved = Url::parse(page_url).ok()?.join(href).ok()?.to_string();
    let re = regex::Regex::new(r"(?i)([?&](?:page|paged|p)=|/page/)(\d+)(/?)").ok()?;
    if re.is_match(&resolved) {
        let templated = re.replace(&resolved, "${1}{{page}}${3}").into_owned();
        return Some(templated);
    }
    None
}

fn detect_script_catalog(
    doc: &Html,
) -> (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
) {
    for sel_str in [
        "script#__NEXT_DATA__",
        "script#initial-data",
        "script#__INITIAL_STATE__",
    ] {
        let Ok(sel) = Selector::parse(sel_str) else {
            continue;
        };
        let Some(script_el) = doc.select(&sel).next() else {
            continue;
        };
        let raw_json: String = script_el.text().collect();
        let Ok(parsed) = serde_json::from_str::<serde_json::Value>(raw_json.trim()) else {
            continue;
        };
        if let Some((items_path, sample)) = find_json_catalog_array(&parsed, "$", 0) {
            let pick = |candidates: &[&str]| -> Option<String> {
                candidates
                    .iter()
                    .find(|c| sample.get(**c).is_some())
                    .map(|c| format!("$.{c}"))
            };
            let title_path = pick(&["title", "name", "romaji", "english"]);
            let url_path = pick(&["url", "slug", "id", "hid"]);
            let cover_path = pick(&["cover", "poster", "image", "thumbnail", "coverImage"]);
            return (
                Some(sel_str.to_string()),
                Some(format!("{items_path}[*]")),
                title_path,
                url_path,
                cover_path,
            );
        }
    }
    (None, None, None, None, None)
}

fn find_json_catalog_array<'a>(
    val: &'a serde_json::Value,
    prefix: &str,
    depth: usize,
) -> Option<(String, &'a serde_json::Map<String, serde_json::Value>)> {
    if depth > 5 {
        return None;
    }
    match val {
        serde_json::Value::Array(arr) if arr.len() >= 2 => {
            let obj = arr.first()?.as_object()?;
            let has_title = obj.contains_key("title") || obj.contains_key("name");
            let has_link = obj.contains_key("url")
                || obj.contains_key("slug")
                || obj.contains_key("id")
                || obj.contains_key("hid");
            if has_title && has_link {
                return Some((prefix.to_string(), obj));
            }
            None
        }
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                let is_ident = !k.is_empty()
                    && k.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_');
                if !is_ident {
                    continue;
                }
                let next_prefix = format!("{prefix}.{k}");
                if let Some(hit) = find_json_catalog_array(v, &next_prefix, depth + 1) {
                    return Some(hit);
                }
            }
            None
        }
        _ => None,
    }
}
