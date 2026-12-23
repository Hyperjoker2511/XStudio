use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("Blueprint validation failed: {0}")]
    Validation(String),

    #[error("HTTP request failed for {url}: {message}")]
    Http { url: String, message: String },

    #[error("HTTP status {status} for {url}")]
    HttpStatus { url: String, status: u16, body_preview: String },

    #[error("Missing variable '{0}' in pipeline context")]
    MissingVariable(String),

    #[error("Invalid CSS selector '{selector}': {message}")]
    InvalidSelector { selector: String, message: String },

    #[error("Invalid JSONPath '{path}': {message}")]
    InvalidJsonPath { path: String, message: String },

    #[error("JSON parse error: {0}")]
    JsonParse(#[from] serde_json::Error),

    #[error("Regex error: {0}")]
    Regex(#[from] regex::Error),

    #[error("Extraction failed: {0}")]
    Extraction(String),

    #[error("WebView load required for '{url}', but no WebView provider is attached")]
    WebViewUnavailable { url: String },

    #[error("Unsupported media operation: {0}")]
    Unsupported(String),
}
