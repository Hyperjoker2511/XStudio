use crate::error::EngineError;
use crate::transport::{CookieEntry, HttpTransport, ReqwestTransport, TransportRequest};
use aniyomi_blueprint::{HttpMethod, MediaType};
use scraper::{ElementRef, Html, Selector};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use url::Url;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteDetectionReport {
    pub site_title: String,
    pub lang: String,
    pub architecture: String,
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
    ".items .item",
    "article.bs",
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
        .execute(TransportRequest {
            method: HttpMethod::Get,
            url: url.to_string(),
            headers: BTreeMap::new(),
            body: None,
            content_type: None,
        })
        .await?;

    Ok(detect_from_html(url, &resp.body, resp.status))
}

pub fn detect_from_html(url: &str, html: &str, status: u16) -> SiteDetectionReport {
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

    let lang = Selector::parse("html")
        .ok()
        .and_then(|sel| doc.select(&sel).next())
        .and_then(|el| el.value().attr("lang"))
        .map(|l| l.split(['-', '_']).next().unwrap_or("en").to_lowercase())
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| "en".into());

    let challenge_detected = status == 403
        || status == 503
        || lower_html.contains("cf-browser-verification")
        || lower_html.contains("challenges.cloudflare.com")
        || lower_html.contains("<title>just a moment")
        || lower_html.contains("attention required! | cloudflare");

    let has_next_data = Selector::parse("script#__NEXT_DATA__")
        .ok()
        .map(|sel| doc.select(&sel).next().is_some())
        .unwrap_or(false);
    let has_nuxt = lower_html.contains("__nuxt__") || lower_html.contains("__nuxt_data__");
    let is_madara = lower_html.contains("wp-manga")
        || Selector::parse(".page-item-detail")
            .ok()
            .map(|sel| doc.select(&sel).next().is_some())
            .unwrap_or(false);

    let suggested_media_type = infer_media_type(url, &site_title, &lower_html);

    let mut hints = Vec::new();
    if challenge_detected {
        hints.push(
            "Site returned a verification or access guard. Open it in the right-hand browser, complete the check, and click Sync."
                .into(),
        );
    }
    if has_next_data {
        hints.push("Detected Next.js SSR JSON (<script id=\"__NEXT_DATA__\">). ScriptJson steps can read structured data directly.".into());
    } else if has_nuxt {
        hints.push("Detected Nuxt SSR hydration state on this page.".into());
    }
    if is_madara {
        hints.push("Detected WordPress / Madara layout (.page-item-detail cards).".into());
    }

    // 1. Find card list selector via known templates or structural cluster heuristic
    let (popular_selector, matched_cards_count, sample_card) = detect_card_selector(&doc);
    if let Some(ref sel) = popular_selector {
        hints.push(format!(
            "Found {matched_cards_count} repeating item card(s) matching `{sel}`."
        ));
    } else if !challenge_detected {
        hints.push(
            "No standard card grid matched automatically. Open the site in WebView2, click Pick, and tap any anime/manga/novel card."
                .into(),
        );
    }

    // 2. Infer child title / link / cover selectors inside sample card
    let (title_selector, url_selector, cover_selector) = match sample_card {
        Some(card) => infer_card_children(card),
        None => (
            Some("h3, h2, .title, a".into()),
            Some("a".into()),
            Some("img".into()),
        ),
    };

    // 3. Detect pagination next selector
    let next_page_selector = KNOWN_NEXT_SELECTORS.iter().find_map(|sel| {
        Selector::parse(sel)
            .ok()
            .and_then(|s| doc.select(&s).next().map(|_| (*sel).to_string()))
    });
    if let Some(ref next_sel) = next_page_selector {
        hints.push(format!("Detected pagination next link: `{next_sel}`."));
    }

    // 4. Detect search form
    let search_url_template = detect_search_template(&doc, url);
    if let Some(ref search_tpl) = search_url_template {
        hints.push(format!("Detected search endpoint: `{search_tpl}`."));
    }

    let architecture = if challenge_detected {
        "Guarded / Challenge".into()
    } else if has_next_data {
        "Next.js SSR".into()
    } else if is_madara {
        "WordPress / Madara".into()
    } else if has_nuxt {
        "Nuxt SSR".into()
    } else if matched_cards_count > 0 {
        "HTML Card Grid".into()
    } else {
        "Custom / API Driven".into()
    };

    SiteDetectionReport {
        site_title,
        lang,
        architecture,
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
        hints,
    }
}

pub fn friendly_stage_hint(stage: &str, detail: &str) -> String {
    let low = detail.to_lowercase();
    if low.contains("403") || low.contains("401") || low.contains("cloudflare") {
        return "The site blocked the request (403/401). Open the site in the right-hand browser, pass any check or login, click Sync, then retry.".into();
    }
    if low.contains("0 items") || low.contains("empty") || low.contains("did not find") {
        return match stage {
            "popular" | "latest" | "search" => {
                "No series cards matched your selector. Open a listing page in WebView2, click Pick on Item Selector, and tap one series card.".into()
            }
            "details" => {
                "Title or cover wasn't found. Open a specific anime/manga/novel info page in WebView2 and Pick the title and synopsis.".into()
            }
            "entries" => {
                "No episodes or chapters matched. Open a series page where the episode/chapter list is visible and Pick one episode link.".into()
            }
            "content" => {
                "No video/page/text found. If the video loads from an external player or API, check the Network tab in the bottom drawer or add a HostResolve step.".into()
            }
            _ => "Stage returned empty results — verify the URL and selectors in WebView2.".into(),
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
    if let Ok(div_sel) = Selector::parse("article, li, div") {
        for el in doc.select(&div_sel) {
            if !has_anchor_and_visual_or_heading(el) {
                continue;
            }
            for cls in el.value().classes() {
                if cls.len() >= 3
                    && !cls.starts_with("col")
                    && !cls.starts_with("flex")
                    && !cls.starts_with("grid")
                    && !cls.starts_with("w-")
                    && !cls.starts_with("p-")
                    && !cls.starts_with("m-")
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
    let has_img = Selector::parse("img")
        .ok()
        .map(|s| el.select(&s).next().is_some())
        .unwrap_or(false);
    let has_heading = Selector::parse("h1, h2, h3, h4, .title, .name")
        .ok()
        .map(|s| el.select(&s).next().is_some())
        .unwrap_or(false);
    has_img || has_heading
}

fn infer_card_children(card: ElementRef<'_>) -> (Option<String>, Option<String>, Option<String>) {
    let title_sel = ["h3", "h2", "h4", ".title", ".name", ".film-name a", "a[title]"]
        .iter()
        .find(|s| {
            Selector::parse(s)
                .ok()
                .and_then(|sel| card.select(&sel).next())
                .map(|el| !el.text().collect::<String>().trim().is_empty())
                .unwrap_or(false)
        })
        .map(|s| (*s).to_string())
        .or_else(|| Some("a".into()));

    let url_sel = if card.value().name() == "a" {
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
    None
}
