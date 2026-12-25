use crate::error::EngineError;
use crate::extract::{
    apply_transforms, extract_field_from_html_doc, extract_field_from_html_fragment,
    extract_field_from_json, extract_script_json, parse_json_path, parse_selector,
};
use crate::hosts::HostPresetRegistry;
use crate::template::{json_scalar_to_string, ContextValue, EvalContext};
use crate::transport::{HttpTransport, TransportRequest, WebViewProvider};
use aniyomi_blueprint::{FieldSpec, HttpMethod, PipelineStep, RequestBody};
use scraper::Html;
use serde_json::{Map as JsonMap, Value as JsonValue};
use std::collections::BTreeMap;
use url::Url;

pub struct PipelineRuntime<'a> {
    pub base_url: &'a str,
    pub default_headers: &'a BTreeMap<String, String>,
    pub transport: &'a dyn HttpTransport,
    pub webview: Option<&'a dyn WebViewProvider>,
    pub hosts: &'a HostPresetRegistry,
}

pub async fn execute_pipeline(
    steps: &[PipelineStep],
    ctx: &mut EvalContext,
    rt: &PipelineRuntime<'_>,
) -> Result<(), EngineError> {
    for step in steps {
        match step {
            PipelineStep::HttpRequest {
                method,
                url,
                query,
                headers,
                body,
                save_as,
                ..
            } => {
                let mut rendered_url = ctx.render_template(url);
                if !query.is_empty() {
                    if let Ok(mut parsed) = Url::parse(&rendered_url) {
                        {
                            let mut qp = parsed.query_pairs_mut();
                            for (k, v) in query {
                                qp.append_pair(k, &ctx.render_template(v));
                            }
                        }
                        rendered_url = parsed.to_string();
                    }
                }

                let mut merged_headers = rt.default_headers.clone();
                for (k, v) in headers {
                    merged_headers.insert(k.clone(), ctx.render_template(v));
                }

                let (body_bytes, content_type) = encode_body(body, ctx)?;
                let resp = rt
                    .transport
                    .execute(TransportRequest {
                        method: *method,
                        url: rendered_url,
                        headers: merged_headers,
                        body: body_bytes,
                        content_type,
                    })
                    .await?;

                if let Ok(parsed_json) = serde_json::from_str::<JsonValue>(&resp.body) {
                    ctx.set_json(save_as, parsed_json);
                } else {
                    ctx.set_text(save_as, resp.body);
                }
            }
            PipelineStep::WebViewLoad {
                url,
                wait_for_selector,
                wait_ms,
                save_as,
                ..
            } => {
                let rendered_url = ctx.render_template(url);
                let Some(wv) = rt.webview else {
                    return Err(EngineError::WebViewUnavailable { url: rendered_url });
                };
                let res = wv
                    .load_page(&rendered_url, wait_for_selector.as_deref(), *wait_ms)
                    .await?;
                ctx.set_text(save_as, res.html);
            }
            PipelineStep::ExtractHtml {
                source_var,
                item_selector,
                fields,
                single_field,
                save_as,
                ..
            } => {
                let html_str = ctx.get(source_var)?.as_text();
                if let Some(item_sel_str) = item_selector.as_deref().filter(|s| !s.trim().is_empty())
                {
                    let doc = Html::parse_document(&html_str);
                    let sel = parse_selector(item_sel_str)?;
                    let elements: Vec<String> = doc.select(&sel).map(|el| el.html()).collect();

                    if fields.is_empty() {
                        ctx.set_value(save_as, ContextValue::HtmlItems(elements));
                    } else {
                        let mut rows = Vec::with_capacity(elements.len());
                        for el_html in elements {
                            let mut obj = JsonMap::new();
                            for (k, spec) in fields {
                                let val = extract_field_from_html_fragment(
                                    &el_html,
                                    spec,
                                    rt.base_url,
                                    ctx,
                                )?;
                                obj.insert(k.clone(), JsonValue::String(val.into_string()));
                            }
                            rows.push(JsonValue::Object(obj));
                        }
                        ctx.set_value(save_as, ContextValue::JsonItems(rows));
                    }
                } else if let Some(sf) = single_field {
                    let val = extract_field_from_html_doc(&html_str, sf, rt.base_url, ctx)?;
                    match val {
                        crate::extract::ExtractedValue::Single(s) => ctx.set_text(save_as, s),
                        crate::extract::ExtractedValue::List(list) => ctx.set_value(
                            save_as,
                            ContextValue::JsonItems(
                                list.into_iter().map(JsonValue::String).collect(),
                            ),
                        ),
                    }
                } else if !fields.is_empty() {
                    let mut obj = JsonMap::new();
                    for (k, spec) in fields {
                        let val = extract_field_from_html_doc(&html_str, spec, rt.base_url, ctx)?;
                        match val {
                            crate::extract::ExtractedValue::Single(s) => {
                                obj.insert(k.clone(), JsonValue::String(s));
                            }
                            crate::extract::ExtractedValue::List(list) => {
                                obj.insert(
                                    k.clone(),
                                    JsonValue::Array(
                                        list.into_iter().map(JsonValue::String).collect(),
                                    ),
                                );
                            }
                        }
                    }
                    ctx.set_json(save_as, JsonValue::Object(obj));
                } else {
                    ctx.set_text(save_as, html_str);
                }
            }
            PipelineStep::ExtractJson {
                source_var,
                items_path,
                fields,
                single_path,
                save_as,
                ..
            } => {
                let json = ctx.get(source_var)?.as_json()?;
                if let Some(ip) = items_path.as_deref().filter(|s| !s.trim().is_empty()) {
                    let jp = parse_json_path(ip)?;
                    let matched = jp.query(&json).all();
                    let mut raw_items = Vec::new();
                    for node in matched {
                        match node {
                            JsonValue::Array(arr) => raw_items.extend(arr.iter().cloned()),
                            other => raw_items.push(other.clone()),
                        }
                    }

                    if fields.is_empty() {
                        ctx.set_value(save_as, ContextValue::JsonItems(raw_items));
                    } else {
                        let mut rows = Vec::with_capacity(raw_items.len());
                        for item in raw_items {
                            let mut obj = JsonMap::new();
                            for (k, spec) in fields {
                                let val = extract_field_from_json(&item, spec, rt.base_url, ctx)?;
                                obj.insert(k.clone(), JsonValue::String(val.into_string()));
                            }
                            rows.push(JsonValue::Object(obj));
                        }
                        ctx.set_value(save_as, ContextValue::JsonItems(rows));
                    }
                } else if let Some(sp) = single_path.as_deref().filter(|s| !s.trim().is_empty()) {
                    let jp = parse_json_path(sp)?;
                    let first = jp.query(&json).all().into_iter().next().cloned().unwrap_or(JsonValue::Null);
                    ctx.set_json(save_as, first);
                } else if !fields.is_empty() {
                    let mut obj = JsonMap::new();
                    for (k, spec) in fields {
                        let val = extract_field_from_json(&json, spec, rt.base_url, ctx)?;
                        match val {
                            crate::extract::ExtractedValue::Single(s) => {
                                obj.insert(k.clone(), JsonValue::String(s));
                            }
                            crate::extract::ExtractedValue::List(list) => {
                                obj.insert(
                                    k.clone(),
                                    JsonValue::Array(
                                        list.into_iter().map(JsonValue::String).collect(),
                                    ),
                                );
                            }
                        }
                    }
                    ctx.set_json(save_as, JsonValue::Object(obj));
                } else {
                    ctx.set_json(save_as, json);
                }
            }
            PipelineStep::ExtractScriptJson {
                source_var,
                script_selector,
                regex,
                capture_group,
                save_as,
                ..
            } => {
                let html_str = ctx.get(source_var)?.as_text();
                let parsed = extract_script_json(
                    &html_str,
                    script_selector.as_deref(),
                    regex.as_deref(),
                    *capture_group,
                )?;
                ctx.set_json(save_as, parsed);
            }
            PipelineStep::Transform {
                source_var,
                ops,
                save_as,
                ..
            } => {
                let raw = ctx.get(source_var)?.as_text();
                let out = apply_transforms(&raw, ops, rt.base_url, ctx)?;
                if let Ok(parsed) = serde_json::from_str::<JsonValue>(&out) {
                    if matches!(parsed, JsonValue::Object(_) | JsonValue::Array(_)) {
                        ctx.set_json(save_as, parsed);
                        continue;
                    }
                }
                ctx.set_text(save_as, out);
            }
            PipelineStep::HostResolve {
                url_var,
                preset_id,
                save_as,
                ..
            } => {
                let target_url = ctx.get(url_var)?.as_text();
                if let Some(recipe) = rt.hosts.find_custom_recipe(&target_url, preset_id.as_deref()).cloned() {
                    let mut sub_ctx = ctx.clone();
                    sub_ctx.set_text("url", target_url);
                    Box::pin(execute_pipeline(&recipe.pipeline, &mut sub_ctx, rt)).await?;
                    let videos = sub_ctx.get(&recipe.videos_var)?.clone();
                    ctx.set_value(save_as, videos);
                } else if let Ok(direct) = rt.hosts.try_builtin_direct(&target_url, None) {
                    let json_items: Vec<JsonValue> = direct
                        .into_iter()
                        .map(|v| serde_json::json!({ "url": v.url, "quality": v.quality }))
                        .collect();
                    ctx.set_value(save_as, ContextValue::JsonItems(json_items));
                } else {
                    let resp = rt
                        .transport
                        .execute(TransportRequest {
                            method: HttpMethod::Get,
                            url: target_url.clone(),
                            headers: rt.default_headers.clone(),
                            body: None,
                            content_type: None,
                        })
                        .await?;
                    let resolved = match rt.hosts.try_builtin_direct(&target_url, Some(&resp.body)) {
                        Ok(streams) => streams,
                        Err(orig_err) => {
                            if let Some(iframe_url) =
                                rt.hosts.extract_iframe_embed(&target_url, &resp.body)
                            {
                                let mut iframe_headers = rt.default_headers.clone();
                                iframe_headers.insert("Referer".into(), target_url.clone());
                                if let Ok(iframe_resp) = rt
                                    .transport
                                    .execute(TransportRequest {
                                        method: HttpMethod::Get,
                                        url: iframe_url.clone(),
                                        headers: iframe_headers,
                                        body: None,
                                        content_type: None,
                                    })
                                    .await
                                {
                                    rt.hosts
                                        .try_builtin_direct(&iframe_url, Some(&iframe_resp.body))?
                                } else {
                                    return Err(orig_err);
                                }
                            } else {
                                return Err(orig_err);
                            }
                        }
                    };
                    let json_items: Vec<JsonValue> = resolved
                        .into_iter()
                        .map(|v| serde_json::json!({ "url": v.url, "quality": v.quality }))
                        .collect();
                    ctx.set_value(save_as, ContextValue::JsonItems(json_items));
                }
            }
        }
    }
    Ok(())
}

fn encode_body(
    body: &RequestBody,
    ctx: &EvalContext,
) -> Result<(Option<Vec<u8>>, Option<String>), EngineError> {
    match body {
        RequestBody::None => Ok((None, None)),
        RequestBody::Form { fields } => {
            let mut ser = url::form_urlencoded::Serializer::new(String::new());
            for (k, v) in fields {
                ser.append_pair(k, &ctx.render_template(v));
            }
            Ok((
                Some(ser.finish().into_bytes()),
                Some("application/x-www-form-urlencoded".into()),
            ))
        }
        RequestBody::Json { value } => {
            let rendered = ctx.render_json_template(value);
            Ok((
                Some(serde_json::to_vec(&rendered)?),
                Some("application/json".into()),
            ))
        }
        RequestBody::GraphQl { query, variables } => {
            let rendered_vars = ctx.render_json_template(variables);
            let payload = serde_json::json!({
                "query": query,
                "variables": rendered_vars,
            });
            Ok((
                Some(serde_json::to_vec(&payload)?),
                Some("application/json".into()),
            ))
        }
        RequestBody::Multipart { parts } => {
            let boundary = "----AniyomiStudioBoundary7MA4YWxkTrZu0gW";
            let mut buf = Vec::new();
            for p in parts {
                let val = ctx.render_template(&p.value);
                buf.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
                if let Some(fname) = &p.filename {
                    buf.extend_from_slice(
                        format!(
                            "Content-Disposition: form-data; name=\"{}\"; filename=\"{}\"\r\n",
                            p.name, fname
                        )
                        .as_bytes(),
                    );
                } else {
                    buf.extend_from_slice(
                        format!("Content-Disposition: form-data; name=\"{}\"\r\n", p.name)
                            .as_bytes(),
                    );
                }
                if let Some(ct) = &p.content_type {
                    buf.extend_from_slice(format!("Content-Type: {ct}\r\n").as_bytes());
                }
                buf.extend_from_slice(b"\r\n");
                buf.extend_from_slice(val.as_bytes());
                buf.extend_from_slice(b"\r\n");
            }
            buf.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
            Ok((
                Some(buf),
                Some(format!("multipart/form-data; boundary={boundary}")),
            ))
        }
        RequestBody::Raw { content_type, body } => {
            let rendered = ctx.render_template(body);
            Ok((Some(rendered.into_bytes()), Some(content_type.clone())))
        }
    }
}

/// Extracts a field from either an HTML fragment or a JSON item stored in a list variable.
pub fn extract_item_field(
    item: &ItemContext<'_>,
    spec: &FieldSpec,
    base_url: &str,
    ctx: &EvalContext,
) -> Result<String, EngineError> {
    extract_item_field_at(item, spec, base_url, ctx, None)
}

pub fn extract_item_field_at(
    item: &ItemContext<'_>,
    spec: &FieldSpec,
    base_url: &str,
    ctx: &EvalContext,
    one_based_index: Option<usize>,
) -> Result<String, EngineError> {
    if spec.constant.is_some() || one_based_index.is_some() {
        let mut child = ctx.clone();
        if let Some(idx) = one_based_index {
            child.set_text("index", idx.to_string());
        }
        match item {
            ItemContext::Html(h) => child.set_text("item", (*h).to_string()),
            ItemContext::Json(j) => child.set_json("item", (*j).clone()),
        }
        let val = match item {
            ItemContext::Html(h) => extract_field_from_html_fragment(h, spec, base_url, &child)?,
            ItemContext::Json(j) => extract_field_from_json(j, spec, base_url, &child)?,
        };
        return Ok(val.into_string());
    }
    let val = match item {
        ItemContext::Html(h) => extract_field_from_html_fragment(h, spec, base_url, ctx)?,
        ItemContext::Json(j) => extract_field_from_json(j, spec, base_url, ctx)?,
    };
    Ok(val.into_string())
}

pub fn extract_item_list_field(
    item: &ItemContext<'_>,
    spec: &FieldSpec,
    base_url: &str,
    ctx: &EvalContext,
) -> Result<Vec<String>, EngineError> {
    let val = match item {
        ItemContext::Html(h) => extract_field_from_html_fragment(h, spec, base_url, ctx)?,
        ItemContext::Json(j) => extract_field_from_json(j, spec, base_url, ctx)?,
    };
    Ok(val.into_vec())
}

pub enum ItemContext<'a> {
    Html(&'a str),
    Json(&'a JsonValue),
}

pub fn context_to_items(val: &ContextValue) -> Result<Vec<ItemContext<'_>>, EngineError> {
    match val {
        ContextValue::HtmlItems(items) => Ok(items.iter().map(|s| ItemContext::Html(s.as_str())).collect()),
        ContextValue::JsonItems(items) => Ok(items.iter().map(ItemContext::Json).collect()),
        ContextValue::Json(JsonValue::Array(arr)) => Ok(arr.iter().map(ItemContext::Json).collect()),
        ContextValue::Text(t) => Err(EngineError::Extraction(format!(
            "Expected list of items, got plain text ({} chars)",
            t.len()
        ))),
        ContextValue::Json(other) => Err(EngineError::Extraction(format!(
            "Expected JSON array of items, got {}",
            json_scalar_to_string(other)
        ))),
    }
}
