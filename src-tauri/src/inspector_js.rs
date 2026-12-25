/// Initialization script injected into the Target Site WebView2 pane.
/// Provides:
/// 1. Cross-domain in-webview navigation (keeps external video/novel sites inside Studio)
/// 2. Hover-highlight & click-to-pick CSS selector + repeating list detector
/// 3. Fetch & XHR network sniffer (captures GET/POST APIs, .m3u8/.mp4/.mpd, .vtt/.srt/.ass)
pub const TARGET_WEBVIEW_INIT_JS: &str = r####"
(function () {
  if (window.__aniyomiStudioInjected) return;
  window.__aniyomiStudioInjected = true;

  const BRIDGE_PREFIX = "__ANIYOMI_STUDIO_MSG__:";
  const msgQueue = [];
  let flushing = false;

  function sendToStudio(type, payload) {
    try {
      const msg = JSON.stringify({ type, payload });
      msgQueue.push(msg);
      if (!flushing) flushQueue();
    } catch (_) {}
  }

  function flushQueue() {
    if (!msgQueue.length) {
      flushing = false;
      return;
    }
    flushing = true;
    const next = msgQueue.shift();
    const prev = document.title;
    try {
      document.title = BRIDGE_PREFIX + next;
    } catch (_) {}
    setTimeout(() => {
      try {
        if (document.title.startsWith(BRIDGE_PREFIX)) {
          document.title = prev;
        }
      } catch (_) {}
      setTimeout(flushQueue, 12);
    }, 12);
  }

  // Keep external server / novel reader links inside this WebView
  const origOpen = window.open;
  window.open = function (url) {
    if (url && typeof url === "string") {
      try {
        window.location.href = new URL(url, window.location.href).toString();
        return null;
      } catch (_) {}
    }
    return origOpen ? origOpen.apply(this, arguments) : null;
  };

  document.addEventListener("click", (ev) => {
    const a = ev.target && ev.target.closest ? ev.target.closest("a[target='_blank']") : null;
    if (a && a.href && !window.__studioPickerEnabled) {
      ev.preventDefault();
      window.location.href = a.href;
    }
  }, true);

  // ---- CSS Selector Generator ----
  function isSafeClass(cls) {
    if (!cls || cls.length > 40) return false;
    if (/^(hover|focus|active|selected|open|show|hidden|block|inline|flex|grid|col|row|gap-|space-|p-|px-|py-|pt-|pb-|pl-|pr-|m-|mx-|my-|mt-|mb-|ml-|mr-|w-|h-|min-|max-|text-|bg-|border|rounded|shadow|overflow|relative|absolute|fixed|sticky|inset|top-|left-|right-|bottom-|z-|transition|duration|ease|transform|scale|opacity|cursor|group|peer|aspect-|object-|truncate|line-clamp|font-|leading-|tracking-|sm:|md:|lg:|xl:|2xl:|dark:)/.test(cls)) return false;
    return /^[a-zA-Z_-][a-zA-Z0-9_-]*$/.test(cls);
  }

  function simpleSelector(el) {
    if (!el || el.nodeType !== 1) return "";
    const tag = el.tagName.toLowerCase();
    if (el.id && /^[a-zA-Z][a-zA-Z0-9_-]*$/.test(el.id) && document.querySelectorAll("#" + CSS.escape(el.id)).length === 1) {
      return "#" + CSS.escape(el.id);
    }
    const classes = Array.from(el.classList || []).filter(isSafeClass).slice(0, 2);
    if (classes.length) {
      return tag + "." + classes.map((c) => CSS.escape(c)).join(".");
    }
    return tag;
  }

  function buildUniqueSelector(el) {
    const parts = [];
    let cur = el;
    for (let depth = 0; cur && cur.nodeType === 1 && depth < 5; depth++) {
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
    for (let depth = 0; cur && cur.parentElement && depth < 5; depth++) {
      if (cur.tagName === "A") {
        const href = cur.getAttribute("href") || "";
        const prefixMatch = href.match(/^\/(anime|manga|comic|novel|title|series|book|watch|read|chapter|episode|info)\//i);
        if (prefixMatch) {
          const hrefSel = `a[href*="/${prefixMatch[1].toLowerCase()}/"]`;
          try {
            const count = document.querySelectorAll(hrefSel).length;
            if (count >= 2 && count <= 200) return hrefSel;
          } catch (_) {}
        }
      }
      const seg = simpleSelector(cur);
      if (seg && seg !== "div" && seg !== "span" && seg !== "a") {
        try {
          const count = document.querySelectorAll(seg).length;
          if (count >= 2 && count <= 200) return seg;
        } catch (_) {}
      }
      if (cur.parentElement && cur.parentElement.children.length >= 2) {
        const pSeg = simpleSelector(cur.parentElement);
        if (pSeg && pSeg !== "div" && pSeg !== "span") {
          const combined = pSeg + " > " + cur.tagName.toLowerCase();
          try {
            const count = document.querySelectorAll(combined).length;
            if (count >= 2 && count <= 200) return combined;
          } catch (_) {}
        }
      }
      cur = cur.parentElement;
    }
    return simpleSelector(el);
  }

  // ---- Interactive DOM Picker Overlay ----
  window.__studioPickerEnabled = false;
  window.__studioPickerField = "";
  let overlayBox = null;
  let badgeBox = null;

  function ensureOverlay() {
    if (!overlayBox) {
      overlayBox = document.createElement("div");
      overlayBox.style.cssText =
        "position:fixed;pointer-events:none;z-index:2147483646;border:2px solid #22d3ee;background:rgba(34,211,238,0.14);border-radius:6px;transition:all 60ms ease;display:none;";
      document.documentElement.appendChild(overlayBox);
    }
    if (!badgeBox) {
      badgeBox = document.createElement("div");
      badgeBox.style.cssText =
        "position:fixed;pointer-events:none;z-index:2147483647;background:#0f172a;color:#67e8f9;border:1px solid rgba(34,211,238,0.5);font:600 11px/1.2 ui-monospace,monospace;padding:3px 7px;border-radius:6px;display:none;box-shadow:0 6px 18px rgba(0,0,0,0.45);";
      document.documentElement.appendChild(badgeBox);
    }
  }

  window.__studioSetPicker = function (enabled, fieldKey) {
    window.__studioPickerEnabled = !!enabled;
    window.__studioPickerField = fieldKey || "";
    if (!enabled && overlayBox && badgeBox) {
      overlayBox.style.display = "none";
      badgeBox.style.display = "none";
    }
  };

  let pickerRaf = 0;
  let pendingHoverEl = null;
  let lastHoverEl = null;

  document.addEventListener("mousemove", (ev) => {
    if (!window.__studioPickerEnabled) {
      lastHoverEl = null;
      return;
    }
    const el = ev.target;
    if (!el || el === overlayBox || el === badgeBox || el === document.documentElement || el === lastHoverEl) return;
    pendingHoverEl = el;
    if (pickerRaf) return;
    pickerRaf = window.requestAnimationFrame(() => {
      pickerRaf = 0;
      const target = pendingHoverEl;
      if (!target || !window.__studioPickerEnabled) return;
      lastHoverEl = target;
      ensureOverlay();
      const rect = target.getBoundingClientRect();
      overlayBox.style.display = "block";
      overlayBox.style.left = rect.left + "px";
      overlayBox.style.top = rect.top + "px";
      overlayBox.style.width = rect.width + "px";
      overlayBox.style.height = rect.height + "px";

      const sel = buildListSelector(target) || buildUniqueSelector(target);
      let count = 1;
      try { count = document.querySelectorAll(sel).length; } catch (_) {}
      badgeBox.textContent = `${sel} (${count} match${count === 1 ? "" : "es"})`;
      badgeBox.style.display = "block";
      badgeBox.style.left = Math.max(6, rect.left) + "px";
      badgeBox.style.top = Math.max(6, rect.top - 26) + "px";
    });
  }, true);

  document.addEventListener("click", (ev) => {
    if (!window.__studioPickerEnabled) return;
    ev.preventDefault();
    ev.stopPropagation();
    const el = ev.target;
    if (!el) return;
    lastHoverEl = null;
    pendingHoverEl = null;

    const uniqueSel = buildUniqueSelector(el);
    const listSel = buildListSelector(el);
    let matchCount = 1;
    try { matchCount = document.querySelectorAll(listSel || uniqueSel).length; } catch (_) {}

    const imgEl = el.tagName === "IMG" ? el : el.querySelector && el.querySelector("img");
    const linkEl = el.tagName === "A" ? el : el.closest && el.closest("a");
    let suggestedAttr = "text";
    if (window.__studioPickerField.includes("cover") || window.__studioPickerField.includes("page") || el.tagName === "IMG") {
      suggestedAttr = "data-src|src";
    } else if (window.__studioPickerField.includes("url") || (linkEl && window.__studioPickerField.includes("Url"))) {
      suggestedAttr = "href";
    }

    window.__studioSetPicker(false, "");
    sendToStudio("pick", {
      targetField: window.__studioPickerField,
      selector: uniqueSel,
      listSelector: listSel,
      matchCount,
      sampleText: (el.innerText || el.textContent || "").trim().slice(0, 140),
      sampleHref: linkEl ? linkEl.getAttribute("href") : undefined,
      sampleSrc: imgEl ? (imgEl.getAttribute("data-src") || imgEl.getAttribute("src")) : undefined,
      suggestedAttr,
      pageUrl: window.location.href,
    });
  }, true);

  // ---- Network Fetch & XHR Sniffer ----
  function isIgnoredNetUrl(urlStr) {
    const low = String(urlStr || "").toLowerCase().split("?")[0];
    return (
      low.endsWith(".css") ||
      low.endsWith(".woff") ||
      low.endsWith(".woff2") ||
      low.endsWith(".ttf") ||
      low.endsWith(".ico") ||
      low.includes("google-analytics.com") ||
      low.includes("googletagmanager.com") ||
      low.includes("doubleclick.net") ||
      low.includes("facebook.net")
    );
  }

  function classifyUrl(url) {
    const low = String(url || "").toLowerCase();
    if (low.includes(".m3u8") || low.includes(".mp4") || low.includes(".mpd") || low.includes(".webm")) return "media";
    if (low.includes(".vtt") || low.includes(".srt") || low.includes(".ass")) return "subtitle";
    return "fetch";
  }

  function recordNet(method, url, headers, body, status, preview) {
    try {
      const abs = new URL(url, window.location.href);
      if (abs.hostname === "127.0.0.1" || isIgnoredNetUrl(abs.toString())) return;
      sendToStudio("net", {
        id: Math.random().toString(36).slice(2, 10),
        timestamp: new Date().toISOString(),
        method: String(method || "GET").toUpperCase(),
        url: abs.toString(),
        origin: abs.origin,
        isCrossDomain: abs.hostname !== window.location.hostname,
        kind: classifyUrl(abs.toString()),
        headers: headers || {},
        body: typeof body === "string" ? body.slice(0, 800) : undefined,
        status,
        responsePreview: preview ? String(preview).slice(0, 4096) : undefined,
      });
    } catch (_) {}
  }

  const origFetch = window.fetch;
  if (origFetch) {
    window.fetch = async function (input, init) {
      const url = typeof input === "string" ? input : (input && input.url) || "";
      const method = (init && init.method) || (typeof input !== "string" && input && input.method) || "GET";
      const headers = {};
      if (init && init.headers && typeof init.headers === "object" && !(init.headers instanceof Headers)) {
        Object.assign(headers, init.headers);
      }
      const reqBody = init && typeof init.body === "string" ? init.body : undefined;
      const resp = await origFetch.apply(this, arguments);
      try {
        if (!isIgnoredNetUrl(url)) {
          const ct = (resp.headers && resp.headers.get("content-type")) || "";
          const lenHeader = Number((resp.headers && resp.headers.get("content-length")) || 0);
          const isTextLike = /json|text|html|xml|mpegurl|vtt|subrip/i.test(ct) || ct === "";
          if (isTextLike && (!lenHeader || lenHeader < 262144)) {
            const clone = resp.clone();
            clone.text().then((txt) => recordNet(method, url, headers, reqBody, resp.status, txt)).catch(() => {
              recordNet(method, url, headers, reqBody, resp.status, "");
            });
          } else {
            recordNet(method, url, headers, reqBody, resp.status, "");
          }
        }
      } catch (_) {
        recordNet(method, url, headers, reqBody, resp.status, "");
      }
      return resp;
    };
  }

  const origXhrOpen = XMLHttpRequest.prototype.open;
  const origXhrSend = XMLHttpRequest.prototype.send;
  XMLHttpRequest.prototype.open = function (method, url) {
    this.__studioMethod = method;
    this.__studioUrl = url;
    return origXhrOpen.apply(this, arguments);
  };
  XMLHttpRequest.prototype.send = function (body) {
    this.addEventListener("loadend", () => {
      recordNet(this.__studioMethod || "GET", this.__studioUrl, {}, typeof body === "string" ? body : undefined, this.status, this.responseText);
    });
    return origXhrSend.apply(this, arguments);
  };

  window.__studioRequestDomSnapshot = function () {
    try {
      const clone = document.documentElement ? document.documentElement.cloneNode(true) : null;
      if (clone) {
        clone.querySelectorAll("style, svg path, noscript").forEach((n) => n.remove());
        clone.querySelectorAll("script").forEach((s) => {
          const isJson = (s.getAttribute("type") || "").toLowerCase().includes("json");
          const keepId =
            s.id === "__NEXT_DATA__" ||
            s.id === "__NUXT_DATA__" ||
            s.id === "initial-data" ||
            s.id === "boot" ||
            s.id === "__INITIAL_STATE__";
          if (!isJson && !keepId) {
            s.textContent = "";
          } else if (s.textContent && s.textContent.length > 160000) {
            s.textContent = "";
          }
        });
      }
      const html = (clone ? clone.outerHTML : document.body ? document.body.outerHTML : "").slice(0, 260000);
      sendToStudio("dom", { url: window.location.href, html });
    } catch (_) {
      sendToStudio("dom", { url: window.location.href, html: "" });
    }
  };
})();
"####;
