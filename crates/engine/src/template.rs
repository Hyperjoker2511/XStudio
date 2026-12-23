use crate::error::EngineError;
use regex::Regex;
use serde_json::Value as JsonValue;
use std::collections::BTreeMap;
use std::sync::LazyLock;

static TEMPLATE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{\{\s*([a-zA-Z0-9_.\[\]]+)\s*\}\}").unwrap());

static TYPED_TEMPLATE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\{\{\s*(int|float|bool):([a-zA-Z0-9_.\[\]]+)\s*\}\}$").unwrap());

#[derive(Debug, Clone)]
pub enum ContextValue {
    Text(String),
    Json(JsonValue),
    HtmlItems(Vec<String>),
    JsonItems(Vec<JsonValue>),
}

impl ContextValue {
    pub fn as_text(&self) -> String {
        match self {
            ContextValue::Text(s) => s.clone(),
            ContextValue::Json(v) => match v {
                JsonValue::String(s) => s.clone(),
                JsonValue::Null => String::new(),
                other => other.to_string(),
            },
            ContextValue::HtmlItems(items) => items.join("\n"),
            ContextValue::JsonItems(items) => serde_json::to_string(items).unwrap_or_default(),
        }
    }

    pub fn as_json(&self) -> Result<JsonValue, EngineError> {
        match self {
            ContextValue::Json(v) => Ok(v.clone()),
            ContextValue::Text(s) => Ok(serde_json::from_str(s)?),
            ContextValue::JsonItems(items) => Ok(JsonValue::Array(items.clone())),
            ContextValue::HtmlItems(items) => Ok(JsonValue::Array(
                items.iter().cloned().map(JsonValue::String).collect(),
            )),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct EvalContext {
    pub vars: BTreeMap<String, ContextValue>,
}

impl EvalContext {
    pub fn new(base_url: &str) -> Self {
        let mut ctx = Self::default();
        ctx.set_text("baseUrl", base_url.trim_end_matches('/').to_string());
        ctx
    }

    pub fn set_text(&mut self, key: impl Into<String>, val: impl Into<String>) {
        self.vars.insert(key.into(), ContextValue::Text(val.into()));
    }

    pub fn set_json(&mut self, key: impl Into<String>, val: JsonValue) {
        self.vars.insert(key.into(), ContextValue::Json(val));
    }

    pub fn set_value(&mut self, key: impl Into<String>, val: ContextValue) {
        self.vars.insert(key.into(), val);
    }

    pub fn get(&self, key: &str) -> Result<&ContextValue, EngineError> {
        self.vars
            .get(key)
            .ok_or_else(|| EngineError::MissingVariable(key.to_string()))
    }

    /// Resolves simple keys (`baseUrl`) or nested paths (`step1.data.token`, `items[0].id`).
    pub fn resolve_path(&self, path: &str) -> Option<String> {
        if let Some(v) = self.vars.get(path) {
            return Some(v.as_text());
        }

        let mut segments = parse_path_segments(path);
        if segments.is_empty() {
            return None;
        }
        let root_name = match segments.remove(0) {
            PathSeg::Key(k) => k,
            PathSeg::Index(_) => return None,
        };
        let root = self.vars.get(&root_name)?;

        match root {
            ContextValue::Text(s) => {
                if segments.is_empty() {
                    Some(s.clone())
                } else if let Ok(json) = serde_json::from_str::<JsonValue>(s) {
                    walk_json(&json, &segments).map(json_scalar_to_string)
                } else {
                    None
                }
            }
            ContextValue::Json(json) => walk_json(json, &segments).map(json_scalar_to_string),
            ContextValue::JsonItems(items) => {
                let arr = JsonValue::Array(items.clone());
                walk_json(&arr, &segments).map(json_scalar_to_string)
            }
            ContextValue::HtmlItems(items) => {
                if let [PathSeg::Index(idx)] = segments.as_slice() {
                    items.get(*idx).cloned()
                } else {
                    None
                }
            }
        }
    }

    pub fn render_template(&self, template: &str) -> String {
        TEMPLATE_RE
            .replace_all(template, |caps: &regex::Captures| {
                let expr = &caps[1];
                self.resolve_path(expr).unwrap_or_default()
            })
            .into_owned()
    }

    pub fn render_json_template(&self, val: &JsonValue) -> JsonValue {
        match val {
            JsonValue::String(s) => {
                if let Some(caps) = TYPED_TEMPLATE_RE.captures(s.trim()) {
                    let kind = &caps[1];
                    let expr = &caps[2];
                    let raw = self.resolve_path(expr).unwrap_or_default();
                    return match kind {
                        "int" => raw
                            .trim()
                            .parse::<i64>()
                            .map(|n| JsonValue::Number(n.into()))
                            .unwrap_or(JsonValue::Null),
                        "float" => raw
                            .trim()
                            .parse::<f64>()
                            .ok()
                            .and_then(serde_json::Number::from_f64)
                            .map(JsonValue::Number)
                            .unwrap_or(JsonValue::Null),
                        "bool" => {
                            let b = matches!(raw.trim().to_lowercase().as_str(), "true" | "1" | "yes");
                            JsonValue::Bool(b)
                        }
                        _ => JsonValue::String(raw),
                    };
                }
                JsonValue::String(self.render_template(s))
            }
            JsonValue::Array(arr) => {
                JsonValue::Array(arr.iter().map(|v| self.render_json_template(v)).collect())
            }
            JsonValue::Object(map) => JsonValue::Object(
                map.iter()
                    .map(|(k, v)| (k.clone(), self.render_json_template(v)))
                    .collect(),
            ),
            other => other.clone(),
        }
    }
}

#[derive(Debug, Clone)]
enum PathSeg {
    Key(String),
    Index(usize),
}

fn parse_path_segments(path: &str) -> Vec<PathSeg> {
    let mut out = Vec::new();
    for part in path.split('.') {
        if part.is_empty() {
            continue;
        }
        if let Some(bracket_pos) = part.find('[') {
            let key = &part[..bracket_pos];
            if !key.is_empty() {
                out.push(PathSeg::Key(key.to_string()));
            }
            let mut rest = &part[bracket_pos..];
            while let Some(end) = rest.find(']') {
                let inner = &rest[1..end];
                if let Ok(idx) = inner.parse::<usize>() {
                    out.push(PathSeg::Index(idx));
                }
                rest = &rest[end + 1..];
                if let Some(next_b) = rest.find('[') {
                    rest = &rest[next_b..];
                } else {
                    break;
                }
            }
        } else {
            out.push(PathSeg::Key(part.to_string()));
        }
    }
    out
}

fn walk_json<'a>(val: &'a JsonValue, segs: &[PathSeg]) -> Option<&'a JsonValue> {
    let mut cur = val;
    for seg in segs {
        match seg {
            PathSeg::Key(k) => cur = cur.get(k)?,
            PathSeg::Index(i) => cur = cur.get(*i)?,
        }
    }
    Some(cur)
}

pub fn json_scalar_to_string(v: &JsonValue) -> String {
    match v {
        JsonValue::Null => String::new(),
        JsonValue::String(s) => s.clone(),
        JsonValue::Number(n) => n.to_string(),
        JsonValue::Bool(b) => b.to_string(),
        other => other.to_string(),
    }
}
