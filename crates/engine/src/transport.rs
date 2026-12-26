use crate::error::EngineError;
use aniyomi_blueprint::HttpMethod;
use async_trait::async_trait;
use reqwest::cookie::Jar;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, CONTENT_TYPE, USER_AGENT};
use reqwest::{Client, Method};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;
use url::Url;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CookieEntry {
    pub url: String,
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct TransportRequest {
    pub method: HttpMethod,
    pub url: String,
    pub headers: BTreeMap<String, String>,
    pub body: Option<Vec<u8>>,
    pub content_type: Option<String>,
}

#[derive(Debug, Clone)]
pub struct TransportResponse {
    pub status: u16,
    pub final_url: String,
    pub headers: BTreeMap<String, String>,
    pub body: String,
}

#[async_trait]
pub trait HttpTransport: Send + Sync {
    async fn execute(&self, req: TransportRequest) -> Result<TransportResponse, EngineError>;

    /// Executes the request and returns the raw response even on HTTP 4xx/5xx statuses.
    /// Used by auto-detection and diagnostics to distinguish Cloudflare 403 vs origin 502/504.
    async fn execute_raw(&self, req: TransportRequest) -> Result<TransportResponse, EngineError> {
        self.execute(req).await
    }
}

#[derive(Debug, Clone)]
pub struct WebViewResult {
    pub final_url: String,
    pub html: String,
    pub cookies: Vec<CookieEntry>,
}

#[async_trait]
pub trait WebViewProvider: Send + Sync {
    async fn load_page(
        &self,
        url: &str,
        wait_for_selector: Option<&str>,
        wait_ms: Option<u64>,
    ) -> Result<WebViewResult, EngineError>;
}

pub struct ReqwestTransport {
    client: Client,
    cookie_jar: Arc<Jar>,
    user_agent: String,
    min_interval: Option<Duration>,
    last_request: Mutex<Option<Instant>>,
}

impl ReqwestTransport {
    pub fn new(
        user_agent: Option<String>,
        timeout_secs: u64,
        rate_limit_per_second: f64,
        cookies: &[CookieEntry],
    ) -> Result<Self, EngineError> {
        let jar = Arc::new(Jar::default());
        for c in cookies {
            if let Ok(parsed) = Url::parse(&c.url) {
                let cookie_str = format!("{}={}", c.name, c.value);
                jar.add_cookie_str(&cookie_str, &parsed);
            }
        }

        let ua = user_agent.unwrap_or_else(|| {
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36".to_string()
        });

        let client = Client::builder()
            .cookie_provider(jar.clone())
            .timeout(Duration::from_secs(timeout_secs.max(1)))
            .redirect(reqwest::redirect::Policy::limited(10))
            .build()
            .map_err(|e| EngineError::Http {
                url: String::new(),
                message: e.to_string(),
            })?;

        let min_interval = if rate_limit_per_second > 0.0 {
            Some(Duration::from_secs_f64(1.0 / rate_limit_per_second))
        } else {
            None
        };

        Ok(Self {
            client,
            cookie_jar: jar,
            user_agent: ua,
            min_interval,
            last_request: Mutex::new(None),
        })
    }

    pub fn add_cookies(&self, cookies: &[CookieEntry]) {
        for c in cookies {
            if let Ok(parsed) = Url::parse(&c.url) {
                let cookie_str = format!("{}={}", c.name, c.value);
                self.cookie_jar.add_cookie_str(&cookie_str, &parsed);
            }
        }
    }
}

#[async_trait]
impl HttpTransport for ReqwestTransport {
    async fn execute(&self, req: TransportRequest) -> Result<TransportResponse, EngineError> {
        let resp = self.execute_raw(req).await?;
        if resp.status >= 400 {
            let preview: String = resp.body.chars().take(240).collect();
            return Err(EngineError::HttpStatus {
                url: resp.final_url,
                status: resp.status,
                body_preview: preview,
            });
        }
        Ok(resp)
    }

    async fn execute_raw(&self, req: TransportRequest) -> Result<TransportResponse, EngineError> {
        if let Some(interval) = self.min_interval {
            let mut guard = self.last_request.lock().await;
            if let Some(prev) = *guard {
                let elapsed = prev.elapsed();
                if elapsed < interval {
                    tokio::time::sleep(interval - elapsed).await;
                }
            }
            *guard = Some(Instant::now());
        }

        let method = match req.method {
            HttpMethod::Get => Method::GET,
            HttpMethod::Post => Method::POST,
            HttpMethod::Put => Method::PUT,
            HttpMethod::Delete => Method::DELETE,
        };

        let mut header_map = HeaderMap::new();
        header_map.insert(
            USER_AGENT,
            HeaderValue::from_str(&self.user_agent).unwrap_or_else(|_| {
                HeaderValue::from_static("Mozilla/5.0")
            }),
        );
        if let Some(ct) = &req.content_type {
            if let Ok(hv) = HeaderValue::from_str(ct) {
                header_map.insert(CONTENT_TYPE, hv);
            }
        }
        for (k, v) in &req.headers {
            if let (Ok(hn), Ok(hv)) = (
                HeaderName::from_bytes(k.as_bytes()),
                HeaderValue::from_str(v),
            ) {
                header_map.insert(hn, hv);
            }
        }

        let mut builder = self.client.request(method, &req.url).headers(header_map);
        if let Some(body) = req.body {
            builder = builder.body(body);
        }

        let resp = builder.send().await.map_err(|e| EngineError::Http {
            url: req.url.clone(),
            message: e.to_string(),
        })?;

        let status = resp.status().as_u16();
        let final_url = resp.url().to_string();
        let mut resp_headers = BTreeMap::new();
        for (k, v) in resp.headers() {
            if let Ok(s) = v.to_str() {
                resp_headers.insert(k.to_string(), s.to_string());
            }
        }
        let body = resp.text().await.map_err(|e| EngineError::Http {
            url: final_url.clone(),
            message: e.to_string(),
        })?;

        Ok(TransportResponse {
            status,
            final_url,
            headers: resp_headers,
            body,
        })
    }
}

/// Deterministic mock HTTP transport for offline tests & simulations.
#[derive(Default)]
pub struct MockTransport {
    routes: Mutex<BTreeMap<(String, String), String>>,
    pub recorded: Mutex<Vec<TransportRequest>>,
}

impl MockTransport {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn register(&self, method: HttpMethod, url: &str, body: impl Into<String>) {
        let m = format!("{method:?}").to_uppercase();
        self.routes
            .lock()
            .await
            .insert((m, url.to_string()), body.into());
    }
}

#[async_trait]
impl HttpTransport for MockTransport {
    async fn execute(&self, req: TransportRequest) -> Result<TransportResponse, EngineError> {
        self.recorded.lock().await.push(req.clone());
        let m = format!("{:?}", req.method).to_uppercase();
        let routes = self.routes.lock().await;
        if let Some(body) = routes.get(&(m, req.url.clone())) {
            Ok(TransportResponse {
                status: 200,
                final_url: req.url,
                headers: BTreeMap::new(),
                body: body.clone(),
            })
        } else {
            Err(EngineError::HttpStatus {
                url: req.url,
                status: 404,
                body_preview: "Mock route not found".into(),
            })
        }
    }
}
