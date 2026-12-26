package com.xstudio.app.ui.browser

/**
 * Injected into Android WebView pages for touch tap-to-pick selector discovery,
 * Fetch/XHR API sniffing, and full DOM snapshot extraction (preserving SSR JSON scripts).
 */
object InspectorJs {
    val SCRIPT: String = """
(function() {
  if (window.__xstudioInjected) return;
  window.__xstudioInjected = true;

  function send(type, payload) {
    try {
      if (window.XStudioBridge && typeof window.XStudioBridge.post === "function") {
        window.XStudioBridge.post(type, JSON.stringify(payload));
      }
    } catch (_) {}
  }

  function isSafeClass(cls) {
    if (!cls || cls.length > 40) return false;
    if (/^(hover|focus|active|selected|open|show|hidden|block|inline|flex|grid|col|row|gap-|space-|p-|px-|py-|pt-|pb-|pl-|pr-|m-|mx-|my-|mt-|mb-|ml-|mr-|w-|h-|min-|max-|text-|bg-|border|rounded|shadow|overflow|relative|absolute|fixed|sticky|inset|top-|left-|right-|bottom-|z-|transition|duration|ease|transform|scale|opacity|cursor|group|peer|aspect-|object-|truncate|line-clamp|font-|leading-|tracking-|sm:|md:|lg:|xl:|2xl:|dark:)/.test(cls)) return false;
    return /^[a-zA-Z_-][a-zA-Z0-9_-]*$/.test(cls);
  }

  function simpleSelector(el) {
    if (!el || el.nodeType !== 1) return "";
    const tag = el.tagName.toLowerCase();
    if (el.id && /^[a-zA-Z][a-zA-Z0-9_-]*$/.test(el.id)) {
      try {
        if (document.querySelectorAll("#" + CSS.escape(el.id)).length === 1) {
          return "#" + CSS.escape(el.id);
        }
      } catch (_) {}
    }
    const classes = Array.from(el.classList || []).filter(isSafeClass).slice(0, 2);
    if (classes.length) return tag + "." + classes.map((c) => CSS.escape(c)).join(".");
    return tag;
  }

  function buildUniqueSelector(el) {
    const parts = [];
    let cur = el;
    for (let d = 0; cur && cur.nodeType === 1 && d < 5; d++) {
      const seg = simpleSelector(cur);
      parts.unshift(seg);
      const joined = parts.join(" > ");
      try {
        if (document.querySelectorAll(joined).length === 1) return joined;
      } catch (_) {}
      cur = cur.parentElement;
    }
    return parts.join(" > ");
  }

  function buildListSelector(el) {
    let cur = el;
    for (let d = 0; cur && cur.parentElement && d < 5; d++) {
      if (cur.tagName === "A") {
        const href = cur.getAttribute("href") || "";
        const m = href.match(/^\/(anime|manga|comic|novel|title|series|book|watch|read|chapter|episode|info)\//i);
        if (m) {
          const sel = 'a[href*="/' + m[1].toLowerCase() + '/"]';
          try {
            const c = document.querySelectorAll(sel).length;
            if (c >= 2 && c <= 200) return sel;
          } catch (_) {}
        }
      }
      const seg = simpleSelector(cur);
      if (seg && seg !== "div" && seg !== "span" && seg !== "a") {
        try {
          const c = document.querySelectorAll(seg).length;
          if (c >= 2 && c <= 200) return seg;
        } catch (_) {}
      }
      if (cur.parentElement && cur.parentElement.children.length >= 2) {
        const pSeg = simpleSelector(cur.parentElement);
        if (pSeg && pSeg !== "div" && pSeg !== "span") {
          const combined = pSeg + " > " + cur.tagName.toLowerCase();
          try {
            const c = document.querySelectorAll(combined).length;
            if (c >= 2 && c <= 200) return combined;
          } catch (_) {}
        }
      }
      cur = cur.parentElement;
    }
    return simpleSelector(el);
  }

  window.__xstudioPickerEnabled = false;
  window.__xstudioPickerField = "";
  let overlay = null;

  function showBox(el) {
    if (!overlay) {
      overlay = document.createElement("div");
      overlay.style.cssText = "position:fixed;pointer-events:none;z-index:2147483647;border:2px solid #fff;background:rgba(255,255,255,0.14);border-radius:6px;display:none;";
      document.documentElement.appendChild(overlay);
    }
    const r = el.getBoundingClientRect();
    overlay.style.left = r.left + "px";
    overlay.style.top = r.top + "px";
    overlay.style.width = r.width + "px";
    overlay.style.height = r.height + "px";
    overlay.style.display = "block";
    setTimeout(() => { if (overlay) overlay.style.display = "none"; }, 900);
  }

  window.__xstudioSetPicker = function(enabled, fieldKey) {
    window.__xstudioPickerEnabled = !!enabled;
    window.__xstudioPickerField = fieldKey || "";
    if (!enabled && overlay) overlay.style.display = "none";
  };

  document.addEventListener("click", function(ev) {
    if (!window.__xstudioPickerEnabled) return;
    ev.preventDefault();
    ev.stopPropagation();
    const el = ev.target;
    if (!el || el === overlay) return;
    showBox(el);

    const uniqueSel = buildUniqueSelector(el);
    const listSel = buildListSelector(el);
    let matchCount = 1;
    try { matchCount = document.querySelectorAll(listSel || uniqueSel).length; } catch (_) {}

    const imgEl = el.tagName === "IMG" ? el : (el.querySelector && el.querySelector("img"));
    const linkEl = el.tagName === "A" ? el : (el.closest && el.closest("a"));
    let suggestedAttr = "text";
    if (window.__xstudioPickerField.includes("cover") || window.__xstudioPickerField.includes("page") || el.tagName === "IMG") {
      suggestedAttr = "data-src|data-lazy-src|data-original|src|srcset";
    } else if (window.__xstudioPickerField.includes("url") || window.__xstudioPickerField.includes("Url")) {
      suggestedAttr = "href";
    }

    window.__xstudioSetPicker(false, "");
    send("pick", {
      targetField: window.__xstudioPickerField,
      selector: uniqueSel,
      listSelector: listSel,
      matchCount: matchCount,
      sampleText: (el.innerText || el.textContent || "").trim().slice(0, 140),
      sampleHref: linkEl ? linkEl.getAttribute("href") : null,
      sampleSrc: imgEl ? (imgEl.getAttribute("data-src") || imgEl.getAttribute("src")) : null,
      suggestedAttr: suggestedAttr,
      pageUrl: window.location.href,
    });
  }, true);

  function ignored(u) {
    const low = String(u || "").toLowerCase().split("?")[0];
    return low.endsWith(".css") || low.endsWith(".woff") || low.endsWith(".woff2") ||
           low.endsWith(".ttf") || low.endsWith(".ico") ||
           low.includes("google-analytics.com") || low.includes("googletagmanager.com") ||
           low.includes("doubleclick.net");
  }

  function classify(u) {
    const low = String(u || "").toLowerCase();
    if (low.includes(".m3u8") || low.includes(".mp4") || low.includes(".mpd") || low.includes(".webm")) return "media";
    if (low.includes(".vtt") || low.includes(".srt") || low.includes(".ass")) return "subtitle";
    return "fetch";
  }

  function emitNet(method, url, status, preview) {
    try {
      const abs = new URL(url, window.location.href);
      if (ignored(abs.toString())) return;
      send("net", {
        id: Math.random().toString(36).slice(2, 10),
        method: String(method || "GET").toUpperCase(),
        url: abs.toString(),
        origin: abs.origin,
        isCrossDomain: abs.hostname !== window.location.hostname,
        kind: classify(abs.toString()),
        status: status || 0,
        responsePreview: preview ? String(preview).slice(0, 4096) : null,
        source: "js",
      });
    } catch (_) {}
  }

  const origFetch = window.fetch;
  if (origFetch) {
    window.fetch = async function(input, init) {
      const url = typeof input === "string" ? input : (input && input.url) || "";
      const method = (init && init.method) || (typeof input !== "string" && input && input.method) || "GET";
      const resp = await origFetch.apply(this, arguments);
      try {
        if (!ignored(url)) {
          const ct = (resp.headers && resp.headers.get("content-type")) || "";
          const len = Number((resp.headers && resp.headers.get("content-length")) || 0);
          if ((/json|text|html|mpegurl|vtt/i.test(ct) || ct === "") && (!len || len < 262144)) {
            resp.clone().text().then((t) => emitNet(method, url, resp.status, t)).catch(() => emitNet(method, url, resp.status, ""));
          } else {
            emitNet(method, url, resp.status, "");
          }
        }
      } catch (_) {}
      return resp;
    };
  }

  const origOpen = XMLHttpRequest.prototype.open;
  const origSend = XMLHttpRequest.prototype.send;
  XMLHttpRequest.prototype.open = function(m, u) {
    this.__xsMethod = m;
    this.__xsUrl = u;
    return origOpen.apply(this, arguments);
  };
  XMLHttpRequest.prototype.send = function() {
    this.addEventListener("loadend", () => {
      try { emitNet(this.__xsMethod, this.__xsUrl, this.status, this.responseText); } catch (_) {}
    });
    return origSend.apply(this, arguments);
  };

  window.__xstudioSnapshot = function(mode) {
    try {
      const clone = document.documentElement.cloneNode(true);
      clone.querySelectorAll("style, svg path, noscript").forEach((n) => n.remove());
      clone.querySelectorAll("script").forEach((s) => {
        const isJson = (s.getAttribute("type") || "").toLowerCase().includes("json");
        const keep = s.id === "__NEXT_DATA__" || s.id === "__NUXT_DATA__" ||
                     s.id === "initial-data" || s.id === "boot" || s.id === "__INITIAL_STATE__";
        if (!isJson && !keep) s.textContent = "";
        else if (s.textContent && s.textContent.length > 160000) s.textContent = "";
      });
      send(mode === "autobuild" ? "autobuild" : "dom", { url: window.location.href, html: clone.outerHTML.slice(0, 260000) });
    } catch (_) {
      send(mode === "autobuild" ? "autobuild" : "dom", { url: window.location.href, html: "" });
    }
  };
})();
""".trimIndent()
}
