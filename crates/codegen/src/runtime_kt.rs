/// Generates `BlueprintRuntime.kt`, a self-contained Kotlin pipeline interpreter
/// backed purely by OkHttp, Jsoup, and Android's built-in `org.json` package.
pub fn render_blueprint_runtime_kt(package_name: &str) -> String {
    format!(
        r####"package {package_name}

import android.util.Base64
import okhttp3.FormBody
import okhttp3.Headers
import okhttp3.HttpUrl.Companion.toHttpUrlOrNull
import okhttp3.MediaType.Companion.toMediaTypeOrNull
import okhttp3.MultipartBody
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import org.json.JSONArray
import org.json.JSONObject
import org.jsoup.Jsoup
import org.jsoup.nodes.Element
import java.net.URL
import java.net.URLDecoder
import java.net.URLEncoder
import java.util.regex.Pattern

internal class BlueprintRuntime(
    private val client: OkHttpClient,
    private val blueprint: JSONObject,
) {{
    private val meta: JSONObject = blueprint.getJSONObject("meta")
    val baseUrl: String = meta.getString("baseUrl").trimEnd('/')
    private val httpCfg: JSONObject = blueprint.optJSONObject("http") ?: JSONObject()
    private val defaultHeaders: Map<String, String> = jsonToMap(httpCfg.optJSONObject("defaultHeaders"))
    private val hostRecipes: JSONArray = blueprint.optJSONArray("hostRecipes") ?: JSONArray()

    fun newContext(extra: Map<String, Any?> = emptyMap()): MutableMap<String, Any?> {{
        val ctx = LinkedHashMap<String, Any?>()
        ctx["baseUrl"] = baseUrl
        for ((k, v) in extra) {{
            ctx[k] = v
        }}
        return ctx
    }}

    fun injectPagination(ctx: MutableMap<String, Any?>, pag: JSONObject?, page: Int) {{
        val type = pag?.optString("type", "page") ?: "page"
        when (type) {{
            "page" -> {{
                val start = pag?.optLong("start", 1L) ?: 1L
                val step = pag?.optLong("step", 1L) ?: 1L
                ctx["page"] = (start + (page - 1).toLong() * step).toString()
            }}
            "offset" -> {{
                val start = pag?.optLong("start", 0L) ?: 0L
                val limit = pag?.optLong("limit", 20L) ?: 20L
                ctx["page"] = page.toString()
                ctx["limit"] = limit.toString()
                ctx["offset"] = (start + (page - 1).toLong() * limit).toString()
            }}
            "cursor" -> {{
                ctx["page"] = page.toString()
                val cursorVar = pag?.optString("cursorVar", "") ?: ""
                if (cursorVar.isNotEmpty() && !ctx.containsKey(cursorVar)) {{
                    ctx[cursorVar] = ""
                }}
            }}
            else -> ctx["page"] = page.toString()
        }}
    }}

    fun executePipeline(steps: JSONArray?, ctx: MutableMap<String, Any?>) {{
        if (steps == null) return
        for (i in 0 until steps.length()) {{
            val step = steps.getJSONObject(i)
            when (step.getString("type")) {{
                "http_request" -> execHttp(step, ctx)
                "extract_html" -> execExtractHtml(step, ctx)
                "extract_json" -> execExtractJson(step, ctx)
                "extract_script_json" -> execExtractScriptJson(step, ctx)
                "transform" -> execTransform(step, ctx)
                "host_resolve" -> execHostResolve(step, ctx)
            }}
        }}
    }}

    private fun execHttp(step: JSONObject, ctx: MutableMap<String, Any?>) {{
        val method = step.optString("method", "GET").uppercase()
        var rawUrl = renderTemplate(step.getString("url"), ctx)
        val queryObj = step.optJSONObject("query")
        if (queryObj != null && queryObj.length() > 0) {{
            val parsed = rawUrl.toHttpUrlOrNull()
            if (parsed != null) {{
                val b = parsed.newBuilder()
                val keys = queryObj.keys()
                while (keys.hasNext()) {{
                    val k = keys.next()
                    b.addQueryParameter(k, renderTemplate(queryObj.getString(k), ctx))
                }}
                rawUrl = b.build().toString()
            }}
        }}

        val headersBuilder = Headers.Builder()
        for ((k, v) in defaultHeaders) {{
            headersBuilder[k] = v
        }}
        val stepHeaders = step.optJSONObject("headers")
        if (stepHeaders != null) {{
            val keys = stepHeaders.keys()
            while (keys.hasNext()) {{
                val k = keys.next()
                headersBuilder[k] = renderTemplate(stepHeaders.getString(k), ctx)
            }}
        }}

        val bodyObj = step.optJSONObject("body")
        val reqBody = encodeBody(bodyObj, ctx)
        val reqBuilder = Request.Builder()
            .url(rawUrl)
            .headers(headersBuilder.build())

        when (method) {{
            "POST" -> reqBuilder.post(reqBody ?: ByteArray(0).toRequestBody(null))
            "PUT" -> reqBuilder.put(reqBody ?: ByteArray(0).toRequestBody(null))
            "DELETE" -> if (reqBody != null) reqBuilder.delete(reqBody) else reqBuilder.delete()
            else -> reqBuilder.get()
        }}

        val respBody = client.newCall(reqBuilder.build()).execute().use {{ resp ->
            if (!resp.isSuccessful) {{
                throw RuntimeException("HTTP ${{resp.code}} for $rawUrl")
            }}
            resp.body?.string().orEmpty()
        }}

        val saveAs = step.getString("saveAs")
        val trimmed = respBody.trim()
        if (trimmed.startsWith("{{") || trimmed.startsWith("[")) {{
            try {{
                ctx[saveAs] = if (trimmed.startsWith("{{")) JSONObject(trimmed) else JSONArray(trimmed)
                return
            }} catch (_: Exception) {{}}
        }}
        ctx[saveAs] = respBody
    }}

    private fun encodeBody(bodyObj: JSONObject?, ctx: MutableMap<String, Any?>): okhttp3.RequestBody? {{
        if (bodyObj == null) return null
        return when (bodyObj.optString("type", "none")) {{
            "form" -> {{
                val fb = FormBody.Builder()
                val fields = bodyObj.optJSONObject("fields") ?: JSONObject()
                val keys = fields.keys()
                while (keys.hasNext()) {{
                    val k = keys.next()
                    fb.add(k, renderTemplate(fields.getString(k), ctx))
                }}
                fb.build()
            }}
            "json" -> {{
                val rendered = renderJsonValue(bodyObj.get("value"), ctx)
                rendered.toString().toRequestBody("application/json; charset=utf-8".toMediaTypeOrNull())
            }}
            "graph_ql" -> {{
                val payload = JSONObject()
                payload.put("query", bodyObj.getString("query"))
                payload.put("variables", renderJsonValue(bodyObj.opt("variables") ?: JSONObject(), ctx))
                payload.toString().toRequestBody("application/json; charset=utf-8".toMediaTypeOrNull())
            }}
            "multipart" -> {{
                val mb = MultipartBody.Builder().setType(MultipartBody.FORM)
                val parts = bodyObj.optJSONArray("parts") ?: JSONArray()
                for (i in 0 until parts.length()) {{
                    val p = parts.getJSONObject(i)
                    val name = p.getString("name")
                    val value = renderTemplate(p.getString("value"), ctx)
                    val fname = p.optString("filename", "").ifEmpty {{ null }}
                    val ct = p.optString("contentType", "").ifEmpty {{ null }}
                    if (fname != null) {{
                        mb.addFormDataPart(name, fname, value.toRequestBody(ct?.toMediaTypeOrNull()))
                    }} else {{
                        mb.addFormDataPart(name, value)
                    }}
                }}
                mb.build()
            }}
            "raw" -> {{
                val ct = bodyObj.optString("contentType", "text/plain")
                val body = renderTemplate(bodyObj.optString("body", ""), ctx)
                body.toRequestBody(ct.toMediaTypeOrNull())
            }}
            else -> null
        }}
    }}

    private fun execExtractHtml(step: JSONObject, ctx: MutableMap<String, Any?>) {{
        val html = asText(ctx[step.getString("sourceVar")])
        val doc = Jsoup.parse(html, baseUrl)
        val saveAs = step.getString("saveAs")
        val itemSel = step.optString("itemSelector", "").trim()
        val fields = step.optJSONObject("fields")
        val singleField = step.optJSONObject("singleField")

        if (itemSel.isNotEmpty()) {{
            val els = doc.select(itemSel)
            if (fields == null || fields.length() == 0) {{
                ctx[saveAs] = els.map {{ it.outerHtml() }}
            }} else {{
                val rows = JSONArray()
                for (el in els) {{
                    val row = JSONObject()
                    val keys = fields.keys()
                    while (keys.hasNext()) {{
                        val k = keys.next()
                        row.put(k, extractFromElement(el, fields.getJSONObject(k), ctx))
                    }}
                    rows.put(row)
                }}
                ctx[saveAs] = rows
            }}
        }} else if (singleField != null) {{
            ctx[saveAs] = extractFromElement(doc, singleField, ctx)
        }} else if (fields != null && fields.length() > 0) {{
            val obj = JSONObject()
            val keys = fields.keys()
            while (keys.hasNext()) {{
                val k = keys.next()
                obj.put(k, extractFromElement(doc, fields.getJSONObject(k), ctx))
            }}
            ctx[saveAs] = obj
        }} else {{
            ctx[saveAs] = html
        }}
    }}

    private fun execExtractJson(step: JSONObject, ctx: MutableMap<String, Any?>) {{
        val raw = ctx[step.getString("sourceVar")]
        val jsonAny: Any = when (raw) {{
            is JSONObject, is JSONArray -> raw
            else -> {{
                val s = asText(raw).trim()
                if (s.startsWith("[")) JSONArray(s) else JSONObject(s)
            }}
        }}
        val saveAs = step.getString("saveAs")
        val itemsPath = step.optString("itemsPath", "").trim()
        val singlePath = step.optString("singlePath", "").trim()
        val fields = step.optJSONObject("fields")

        if (itemsPath.isNotEmpty()) {{
            val matched = queryJsonPath(jsonAny, itemsPath)
            val expanded = ArrayList<Any?>()
            for (m in matched) {{
                if (m is JSONArray) {{
                    for (j in 0 until m.length()) expanded.add(m.get(j))
                }} else {{
                    expanded.add(m)
                }}
            }}
            if (fields == null || fields.length() == 0) {{
                ctx[saveAs] = expanded
            }} else {{
                val rows = JSONArray()
                for (item in expanded) {{
                    val row = JSONObject()
                    val keys = fields.keys()
                    while (keys.hasNext()) {{
                        val k = keys.next()
                        row.put(k, extractFromJson(item, fields.getJSONObject(k), ctx))
                    }}
                    rows.put(row)
                }}
                ctx[saveAs] = rows
            }}
        }} else if (singlePath.isNotEmpty()) {{
            ctx[saveAs] = queryJsonPath(jsonAny, singlePath).firstOrNull()
        }} else {{
            ctx[saveAs] = jsonAny
        }}
    }}

    private fun execExtractScriptJson(step: JSONObject, ctx: MutableMap<String, Any?>) {{
        val html = asText(ctx[step.getString("sourceVar")])
        val doc = Jsoup.parse(html, baseUrl)
        val sel = step.optString("scriptSelector", "script").ifEmpty {{ "script" }}
        val regexStr = step.optString("regex", "").ifEmpty {{ null }}
        val group = step.optInt("captureGroup", 1)
        val pattern = regexStr?.let {{ Pattern.compile(it) }}

        for (el in doc.select(sel)) {{
            var candidate = el.data().ifEmpty {{ el.text() }}.trim()
            if (pattern != null) {{
                val m = pattern.matcher(candidate)
                candidate = if (m.find() && group <= m.groupCount()) m.group(group)?.trim().orEmpty() else ""
            }}
            if (candidate.isEmpty()) continue
            try {{
                ctx[step.getString("saveAs")] = if (candidate.startsWith("[")) JSONArray(candidate) else JSONObject(candidate)
                return
            }} catch (_: Exception) {{}}
        }}
        throw RuntimeException("No matching JSON found in <script> ($sel)")
    }}

    private fun execTransform(step: JSONObject, ctx: MutableMap<String, Any?>) {{
        val raw = asText(ctx[step.getString("sourceVar")])
        val out = applyTransforms(raw, step.optJSONArray("ops"), ctx)
        ctx[step.getString("saveAs")] = out
    }}

    private fun execHostResolve(step: JSONObject, ctx: MutableMap<String, Any?>) {{
        val url = asText(ctx[step.getString("urlVar")])
        val presetId = step.optString("presetId", "").ifEmpty {{ null }}
        val saveAs = step.getString("saveAs")

        // 1. Check custom hostRecipes
        for (i in 0 until hostRecipes.length()) {{
            val r = hostRecipes.getJSONObject(i)
            val idMatch = presetId != null && r.optString("id") == presetId
            val hosts = r.optJSONArray("matchHosts") ?: JSONArray()
            var hostMatch = false
            for (h in 0 until hosts.length()) {{
                val pat = hosts.getString(h)
                if (pat.isNotEmpty() && url.contains(pat)) {{
                    hostMatch = true
                    break
                }}
            }}
            if (idMatch || hostMatch) {{
                val subCtx = LinkedHashMap(ctx)
                subCtx["url"] = url
                executePipeline(r.optJSONArray("pipeline"), subCtx)
                ctx[saveAs] = subCtx[r.getString("videosVar")]
                return
            }}
        }}

        // 2. Direct stream URL or scan page for .m3u8 / .mp4
        val lower = url.lowercase()
        val found = JSONArray()
        if (lower.contains(".m3u8") || lower.contains(".mp4") || lower.contains(".webm")) {{
            found.put(JSONObject().put("url", url).put("quality", if (lower.contains(".m3u8")) "HLS Auto" else "Direct"))
            ctx[saveAs] = found
            return
        }}

        val reqBuilder = Request.Builder().url(url)
        for ((k, v) in defaultHeaders) reqBuilder.header(k, v)
        val rawBody = client.newCall(reqBuilder.build()).execute().use {{ it.body?.string().orEmpty() }}
        val unescaped = rawBody.replace("\\u002F", "/").replace("\\/", "/")
        val body = unescaped + "\n" + unpackPackerJs(unescaped)
        val matcher = Pattern.compile("https?://[^\\s\"'<>\\\\]+\\.(?:m3u8|mp4|mpd|webm)(?:\\?[^\\s\"'<>\\\\]*)?").matcher(body)
        val seen = HashSet<String>()
        while (matcher.find()) {{
            val s = matcher.group()
            if (seen.add(s)) {{
                found.put(JSONObject().put("url", s).put("quality", if (s.contains(".m3u8")) "HLS" else "MP4"))
            }}
        }}
        if (found.length() == 0) {{
            val tagM = Pattern.compile("<(?:video|source)[^>]+src=[\"'](https?://[^\"'\\s<>]+)[\"']", Pattern.CASE_INSENSITIVE).matcher(body)
            while (tagM.find()) {{
                val s = tagM.group(1) ?: continue
                if (seen.add(s)) found.put(JSONObject().put("url", s).put("quality", "Direct Video"))
            }}
        }}
        if (found.length() == 0) {{
            val iframeUrl = extractIframeEmbed(url, unescaped)
            if (iframeUrl != null) {{
                val ib = Request.Builder().url(iframeUrl)
                for ((k, v) in defaultHeaders) ib.header(k, v)
                ib.header("Referer", url)
                val iRaw = client.newCall(ib.build()).execute().use {{ it.body?.string().orEmpty() }}
                val iUnescaped = iRaw.replace("\\u002F", "/").replace("\\/", "/")
                val iBody = iUnescaped + "\n" + unpackPackerJs(iUnescaped)
                val im = Pattern.compile("https?://[^\\s\"'<>\\\\]+\\.(?:m3u8|mp4|mpd|webm)(?:\\?[^\\s\"'<>\\\\]*)?").matcher(iBody)
                while (im.find()) {{
                    val s = im.group()
                    if (seen.add(s)) {{
                        found.put(JSONObject().put("url", s).put("quality", if (s.contains(".m3u8")) "HLS" else "MP4"))
                    }}
                }}
            }}
        }}
        ctx[saveAs] = found
    }}

    private fun extractIframeEmbed(parentUrl: String, html: String): String? {{
        val m = Pattern.compile("<iframe[^>]+(?:data-src|src)=[\"']((?:https?:)?//[^\"'\\s<>]+|/[^\"'\\s<>]+)[\"']", Pattern.CASE_INSENSITIVE).matcher(html)
        while (m.find()) {{
            val raw = (m.group(1) ?: continue).trim()
            val low = raw.lowercase()
            if (low.contains("googletagmanager") || low.contains("doubleclick") || low.contains("facebook.com") || low.contains("disqus") || low.contains("challenges.cloudflare")) continue
            return try {{
                URL(URL(parentUrl), raw).toString()
            }} catch (_: Exception) {{
                if (raw.startsWith("//")) "https:$raw" else raw
            }}
        }}
        return null
    }}

    private fun unpackPackerJs(src: String): String {{
        val p = Pattern.compile("return\\s+p\\}}\\('((?:\\\\'|[^'])*)',\\s*(\\d+)\\s*,\\s*\\d+\\s*,\\s*'([^']*)'\\.split\\('\\|'\\)", Pattern.DOTALL)
        val m = p.matcher(src)
        val sb = StringBuilder()
        val wordRe = Pattern.compile("\\b([0-9A-Za-z]+)\\b")
        while (m.find()) {{
            val payload = m.group(1)?.replace("\\'", "'") ?: continue
            val radix = m.group(2)?.toIntOrNull() ?: continue
            val dict = m.group(3)?.split("|") ?: continue
            if (radix !in 2..62 || dict.isEmpty()) continue
            val wm = wordRe.matcher(payload)
            val out = StringBuffer()
            while (wm.find()) {{
                val tok = wm.group(1) ?: ""
                val idx = decodeBaseN(tok, radix)
                val rep = if (idx != null && idx in dict.indices && dict[idx].isNotEmpty()) dict[idx] else tok
                wm.appendReplacement(out, java.util.regex.Matcher.quoteReplacement(rep))
            }}
            wm.appendTail(out)
            sb.append(out).append('\n')
        }}
        return sb.toString()
    }}

    private fun decodeBaseN(s: String, radix: Int): Int? {{
        var acc = 0
        for (ch in s) {{
            val d = when (ch) {{
                in '0'..'9' -> ch - '0'
                in 'a'..'z' -> ch - 'a' + 10
                in 'A'..'Z' -> ch - 'A' + 36
                else -> return null
            }}
            if (d >= radix) return null
            acc = acc * radix + d
        }}
        return acc
    }}

    fun toItems(value: Any?): List<Any?> {{
        return when (value) {{
            is List<*> -> value
            is JSONArray -> (0 until value.length()).map {{ value.get(it) }}
            null -> emptyList()
            else -> listOf(value)
        }}
    }}

    fun extractItemField(
        item: Any?,
        spec: JSONObject?,
        ctx: Map<String, Any?>,
        oneBasedIndex: Int? = null,
    ): String {{
        if (spec == null) return ""
        val evalCtx = if (spec.has("constant") && !spec.isNull("constant") || oneBasedIndex != null) {{
            LinkedHashMap(ctx).apply {{
                if (oneBasedIndex != null) put("index", oneBasedIndex.toString())
                put("item", item)
            }}
        }} else {{
            ctx
        }}
        return when (item) {{
            is String -> extractFromHtmlFragment(item, spec, evalCtx)
            else -> extractFromJson(item, spec, evalCtx)
        }}
    }}

    fun extractSourceField(src: Any?, spec: JSONObject?, ctx: Map<String, Any?>): String {{
        if (spec == null) return ""
        return when (src) {{
            is String -> extractFromElement(Jsoup.parse(src, baseUrl), spec, ctx)
            else -> extractFromJson(src, spec, ctx)
        }}
    }}

    fun extractSourceList(src: Any?, spec: JSONObject?, ctx: Map<String, Any?>): List<String> {{
        if (spec == null) return emptyList()
        if (src is String) {{
            val doc = Jsoup.parse(src, baseUrl)
            val sel = spec.optString("selector", "").trim()
            if (sel.isEmpty()) return emptyList()
            val attr = spec.optString("attr", "text").ifEmpty {{ null }}
            val transforms = spec.optJSONArray("transforms")
            return doc.select(sel)
                .map {{ applyTransforms(readAttr(it, attr), transforms, ctx) }}
                .filter {{ it.isNotEmpty() }}
        }}
        val path = spec.optString("jsonPath", "").ifEmpty {{ spec.optString("selector", "$") }}
        val transforms = spec.optJSONArray("transforms")
        return queryJsonPath(src, path)
            .map {{ applyTransforms(scalarToString(it), transforms, ctx) }}
            .filter {{ it.isNotEmpty() }}
    }}

    fun checkHasNext(ctx: Map<String, Any?>, hasNextSel: String?, hasNextJsonPath: String?): Boolean {{
        if (!hasNextSel.isNullOrBlank()) {{
            for (v in ctx.values) {{
                if (v is String && Jsoup.parse(v, baseUrl).select(hasNextSel).isNotEmpty()) {{
                    return true
                }}
            }}
        }}
        if (!hasNextJsonPath.isNullOrBlank()) {{
            for (v in ctx.values) {{
                if (v is JSONObject || v is JSONArray) {{
                    val node = queryJsonPath(v, hasNextJsonPath).firstOrNull() ?: continue
                    return when (node) {{
                        is Boolean -> node
                        is Number -> node.toLong() > 0L
                        is String -> node.isNotEmpty()
                        is JSONArray -> node.length() > 0
                        is JSONObject -> node.length() > 0
                        else -> false
                    }}
                }}
            }}
        }}
        return false
    }}

    fun cleanNovelChapter(rawSource: Any?, novelCfg: JSONObject): String {{
        val jsonPath = novelCfg.optString("jsonContentPath", "").ifEmpty {{ null }}
        val contentSel = novelCfg.optString("contentSelector", "")
        val htmlInput = if (jsonPath != null) {{
            val jsonAny = when (rawSource) {{
                is JSONObject, is JSONArray -> rawSource
                else -> JSONObject(asText(rawSource))
            }}
            val found = scalarToString(queryJsonPath(jsonAny, jsonPath).firstOrNull())
            if (contentSel.isBlank()) "<div id=\"__novel_root__\">$found</div>" else found
        }} else {{
            asText(rawSource)
        }}

        val doc = Jsoup.parse(htmlInput, baseUrl)
        val sel = contentSel.ifBlank {{ "#__novel_root__" }}
        val container = doc.selectFirst(sel) ?: return ""

        val removes = novelCfg.optJSONArray("removeSelectors") ?: JSONArray()
        for (i in 0 until removes.length()) {{
            val r = removes.getString(i)
            if (r.isNotBlank()) container.select(r).remove()
        }}
        val keepImages = novelCfg.optBoolean("keepImages", true)
        if (!keepImages) {{
            container.select("img").remove()
        }} else {{
            for (img in container.select("img")) {{
                val s = img.attr("data-src").ifEmpty {{ img.attr("src") }}
                if (s.isNotEmpty()) img.attr("src", resolveUrl(s))
            }}
        }}

        val fmt = novelCfg.optString("outputFormat", "clean_html")
        return if (fmt == "plain_text") container.text().trim() else container.html().trim()
    }}

    private fun extractFromHtmlFragment(html: String, spec: JSONObject, ctx: Map<String, Any?>): String {{
        val doc = Jsoup.parseBodyFragment(html, baseUrl)
        return extractFromElement(doc.body(), spec, ctx)
    }}

    private fun extractFromElement(root: Element, spec: JSONObject, ctx: Map<String, Any?>): String {{
        val constant = spec.optString("constant", "").ifEmpty {{ null }}
        val transforms = spec.optJSONArray("transforms")
        if (constant != null) {{
            return applyTransforms(renderTemplate(constant, ctx), transforms, ctx)
        }}

        val sel = spec.optString("selector", "").trim()
        val attr = spec.optString("attr", "text").ifEmpty {{ null }}
        val all = spec.optBoolean("all", false)

        if (sel.isEmpty() || sel.equals(":self", ignoreCase = true) || sel.equals("self", ignoreCase = true) || sel.equals(":scope", ignoreCase = true)) {{
            val selfEl = if (root.tagName() == "body") root.children().firstOrNull() ?: root else root
            return applyTransforms(readAttr(selfEl, attr), transforms, ctx)
        }}

        val matches = root.select(sel)
        return if (all) {{
            val joinWith = if (spec.has("joinWith") && !spec.isNull("joinWith")) spec.getString("joinWith") else ", "
            val parts = matches
                .map {{ applyTransforms(readAttr(it, attr), transforms, ctx) }}
                .filter {{ it.isNotEmpty() }}
            parts.joinToString(joinWith)
        }} else {{
            val first = matches.firstOrNull()?.let {{ readAttr(it, attr) }}.orEmpty()
            applyTransforms(first, transforms, ctx)
        }}
    }}

    private fun readAttr(el: Element, attrSpec: String?): String {{
        val spec = (attrSpec ?: "text").trim()
        if (spec.isEmpty() || spec.equals("text", ignoreCase = true)) return el.text()
        if (spec.equals("html", ignoreCase = true) || spec.equals("inner_html", ignoreCase = true)) return el.html()
        if (spec.equals("outer_html", ignoreCase = true)) return el.outerHtml()
        for (rawA in spec.split("|")) {{
            val a = rawA.trim()
            val v = el.attr(a)
            if (v.isNotBlank()) {{
                if (a.endsWith("srcset")) {{
                    val first = v.trim().split(",")[0].trim().split(Regex("\\s+")).firstOrNull().orEmpty()
                    if (first.isNotEmpty()) return first
                }}
                return v
            }}
        }}
        return ""
    }}

    private fun extractFromJson(obj: Any?, spec: JSONObject, ctx: Map<String, Any?>): String {{
        val constant = spec.optString("constant", "").ifEmpty {{ null }}
        val transforms = spec.optJSONArray("transforms")
        if (constant != null) {{
            return applyTransforms(renderTemplate(constant, ctx), transforms, ctx)
        }}
        val path = spec.optString("jsonPath", "").ifEmpty {{ spec.optString("selector", "$") }}
        val candidates = path.split("|").map {{ it.trim() }}.filter {{ it.isNotEmpty() }}
        return if (spec.optBoolean("all", false)) {{
            val joinWith = if (spec.has("joinWith") && !spec.isNull("joinWith")) spec.getString("joinWith") else ", "
            var joined = ""
            for (cand in candidates) {{
                val res = queryJsonPath(obj, cand)
                    .map {{ applyTransforms(scalarToString(it), transforms, ctx) }}
                    .filter {{ it.isNotEmpty() }}
                if (res.isNotEmpty()) {{
                    joined = res.joinToString(joinWith)
                    break
                }}
            }}
            joined
        }} else {{
            var first = ""
            for (cand in candidates) {{
                val candidateVal = scalarToString(queryJsonPath(obj, cand).firstOrNull())
                if (candidateVal.isNotBlank()) {{
                    first = candidateVal
                    break
                }}
            }}
            applyTransforms(first, transforms, ctx)
        }}
    }}

    private fun queryJsonPath(root: Any?, rawPath: String): List<Any?> {{
        if (root == null) return emptyList()
        var p = rawPath.trim()
        if (p == "$" || p.isEmpty()) return listOf(root)
        if (p.startsWith("$.")) p = p.substring(2)
        else if (p.startsWith("$")) p = p.substring(1)

        var current: List<Any?> = listOf(root)
        for (tok in p.split(".").filter {{ it.isNotEmpty() }}) {{
            val next = ArrayList<Any?>()
            val bracketIdx = tok.indexOf('[')
            if (bracketIdx >= 0 && tok.endsWith("]")) {{
                val key = tok.substring(0, bracketIdx)
                val inner = tok.substring(bracketIdx + 1, tok.length - 1)
                for (c in current) {{
                    val target = if (key.isNotEmpty() && c is JSONObject) c.opt(key) else c
                    if (target is JSONArray) {{
                        if (inner == "*") {{
                            for (i in 0 until target.length()) next.add(target.get(i))
                        }} else {{
                            val idx = inner.toIntOrNull()
                            if (idx != null && idx in 0 until target.length()) next.add(target.get(idx))
                        }}
                    }}
                }}
            }} else {{
                for (c in current) {{
                    if (c is JSONObject && c.has(tok) && !c.isNull(tok)) {{
                        next.add(c.get(tok))
                    }}
                }}
            }}
            current = next
        }}
        return current
    }}

    private fun applyTransforms(input: String, ops: JSONArray?, ctx: Map<String, Any?>): String {{
        if (ops == null) return input
        var cur = input
        for (i in 0 until ops.length()) {{
            val op = ops.getJSONObject(i)
            cur = when (op.optString("op")) {{
                "trim" -> cur.trim()
                "lowercase" -> cur.lowercase()
                "uppercase" -> cur.uppercase()
                "regex_capture" -> {{
                    val m = Pattern.compile(op.getString("pattern")).matcher(cur)
                    val g = op.optInt("group", 1)
                    if (m.find() && g <= m.groupCount()) m.group(g).orEmpty() else ""
                }}
                "regex_replace" -> cur.replace(Regex(op.getString("pattern")), op.getString("replacement"))
                "replace" -> cur.replace(op.getString("from"), op.getString("to"))
                "prepend_base" -> resolveUrl(cur)
                "prepend" -> renderTemplate(op.getString("prefix"), ctx) + cur
                "append" -> cur + renderTemplate(op.getString("suffix"), ctx)
                "split_get" -> {{
                    val parts = cur.split(op.getString("delimiter"))
                    val idxRaw = op.getInt("index")
                    val idx = if (idxRaw < 0) parts.size + idxRaw else idxRaw
                    parts.getOrNull(idx).orEmpty()
                }}
                "base64_decode" -> try {{
                    String(Base64.decode(cur.trim(), Base64.DEFAULT))
                }} catch (_: Exception) {{ cur }}
                "url_decode" -> try {{ URLDecoder.decode(cur, "UTF-8") }} catch (_: Exception) {{ cur }}
                "url_encode" -> try {{ URLEncoder.encode(cur, "UTF-8") }} catch (_: Exception) {{ cur }}
                "strip_html" -> Jsoup.parse(cur).text().replace(Regex("\\s+"), " ").trim()
                "extract_number" -> Regex("[-+]?\\d+(?:\\.\\d+)?").find(cur)?.value.orEmpty()
                "default_if_empty" -> if (cur.isBlank()) renderTemplate(op.getString("value"), ctx) else cur
                else -> cur
            }}
        }}
        return cur
    }}

    fun resolveUrl(raw: String): String {{
        val s = raw.trim()
        if (s.isEmpty()) return ""
        if (s.startsWith("//")) return "https:$s"
        if (s.startsWith("http://") || s.startsWith("https://")) return s
        return try {{
            URL(URL("$baseUrl/"), s).toString()
        }} catch (_: Exception) {{
            if (s.startsWith("/")) "$baseUrl$s" else "$baseUrl/$s"
        }}
    }}

    private fun renderTemplate(tpl: String, ctx: Map<String, Any?>): String {{
        val regex = Regex("\\{{\\{{\\s*([a-zA-Z0-9_.\\[\\]]+)\\s*\\}}\\}}")
        return regex.replace(tpl) {{ m ->
            val expr = m.groupValues[1]
            resolveCtxPath(ctx, expr).orEmpty()
        }}
    }}

    private fun renderJsonValue(value: Any?, ctx: Map<String, Any?>): Any? {{
        return when (value) {{
            is String -> {{
                val typed = Regex("""^\{{\{{\s*(int|float|bool):([a-zA-Z0-9_.\[\]]+)\s*\}}\}}$""").find(value.trim())
                if (typed != null) {{
                    val kind = typed.groupValues[1]
                    val raw = resolveCtxPath(ctx, typed.groupValues[2]).orEmpty().trim()
                    when (kind) {{
                        "int" -> raw.toLongOrNull() ?: JSONObject.NULL
                        "float" -> raw.toDoubleOrNull() ?: JSONObject.NULL
                        "bool" -> raw.lowercase() in setOf("true", "1", "yes")
                        else -> raw
                    }}
                }} else {{
                    renderTemplate(value, ctx)
                }}
            }}
            is JSONArray -> JSONArray().also {{ arr ->
                for (i in 0 until value.length()) arr.put(renderJsonValue(value.get(i), ctx))
            }}
            is JSONObject -> JSONObject().also {{ obj ->
                val keys = value.keys()
                while (keys.hasNext()) {{
                    val k = keys.next()
                    obj.put(k, renderJsonValue(value.get(k), ctx))
                }}
            }}
            else -> value
        }}
    }}

    private fun resolveCtxPath(ctx: Map<String, Any?>, path: String): String? {{
        if (ctx.containsKey(path)) return scalarToString(ctx[path])
        val parts = path.replace(Regex("\\[(\\d+)\\]"), ".$1").split(".").filter {{ it.isNotEmpty() }}
        if (parts.isEmpty()) return null
        var cur: Any? = ctx[parts[0]]
        for (i in 1 until parts.size) {{
            val node = cur
            cur = when (node) {{
                is JSONObject -> node.opt(parts[i])
                is JSONArray -> parts[i].toIntOrNull()?.let {{ idx -> if (idx in 0 until node.length()) node.get(idx) else null }}
                is List<*> -> parts[i].toIntOrNull()?.let {{ idx -> node.getOrNull(idx) }}
                is Map<*, *> -> node[parts[i]]
                else -> null
            }} ?: return null
        }}
        return scalarToString(cur)
    }}

    private fun asText(v: Any?): String = when (v) {{
        null -> ""
        is String -> v
        else -> v.toString()
    }}

    private fun scalarToString(v: Any?): String = when (v) {{
        null, JSONObject.NULL -> ""
        is String -> v
        else -> v.toString()
    }}

    private fun jsonToMap(obj: JSONObject?): Map<String, String> {{
        if (obj == null) return emptyMap()
        val out = LinkedHashMap<String, String>()
        val keys = obj.keys()
        while (keys.hasNext()) {{
            val k = keys.next()
            out[k] = obj.optString(k, "")
        }}
        return out
    }}
}}
"####,
        package_name = package_name,
    )
}
