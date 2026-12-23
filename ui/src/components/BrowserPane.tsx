import { useEffect, useRef, useState } from 'react';
import {
  ArrowLeft,
  ArrowRight,
  Cookie,
  Crosshair,
  Globe,
  MonitorOff,
  Play,
  RefreshCw,
  ShieldCheck,
} from 'lucide-react';
import { isTauriEnv, studioApi } from '../lib/tauri';

interface BrowserPaneProps {
  baseUrl: string;
  currentUrl: string;
  onUrlChange: (url: string) => void;
  browserActive: boolean;
  onSetBrowserActive: (active: boolean) => void;
  pickerField: string | null;
  onStopPicker: () => void;
  cookiesCount: number;
  onSyncCookies: () => void;
  isSyncingCookies: boolean;
  hideNativeWebview?: boolean;
  navigateRequest?: { url: string; seq: number } | null;
}

export function BrowserPane({
  baseUrl,
  currentUrl,
  onUrlChange,
  browserActive,
  onSetBrowserActive,
  pickerField,
  onStopPicker,
  cookiesCount,
  onSyncCookies,
  isSyncingCookies,
  hideNativeWebview,
  navigateRequest,
}: BrowserPaneProps) {
  const [urlInput, setUrlInput] = useState(currentUrl || baseUrl);
  const viewportRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (currentUrl) setUrlInput(currentUrl);
  }, [currentUrl]);

  const isCrossDomain = (() => {
    try {
      const a = new URL(baseUrl).hostname;
      const b = new URL(currentUrl || baseUrl).hostname;
      return a !== b;
    } catch {
      return false;
    }
  })();

  const getBounds = () => {
    const el = viewportRef.current;
    if (!el) return { x: 480, y: 92, width: 640, height: 480 };
    const r = el.getBoundingClientRect();
    return {
      x: Math.round(r.left),
      y: Math.round(r.top),
      width: Math.max(200, Math.round(r.width)),
      height: Math.max(200, Math.round(r.height)),
    };
  };

  // Sync native child WebView2 bounds cleanly on resize or collapse
  useEffect(() => {
    if (!isTauriEnv() || !browserActive) return;
    if (hideNativeWebview) {
      studioApi.resizeTargetBrowser({ x: 0, y: 0, width: 0, height: 0 }).catch(() => {});
      return;
    }
    const update = () => {
      studioApi.resizeTargetBrowser(getBounds()).catch(() => {});
    };
    update();
    const obs = new ResizeObserver(update);
    if (viewportRef.current) obs.observe(viewportRef.current);
    window.addEventListener('resize', update);
    return () => {
      obs.disconnect();
      window.removeEventListener('resize', update);
    };
  }, [browserActive, hideNativeWebview]);

  const handleLaunchOrNavigate = async (target: string) => {
    const normalized = /^https?:\/\//i.test(target) ? target : `https://${target}`;
    setUrlInput(normalized);
    onUrlChange(normalized);
    if (!isTauriEnv()) {
      onSetBrowserActive(true);
      return;
    }
    if (!browserActive) {
      await studioApi.openTargetBrowser(normalized, getBounds());
      onSetBrowserActive(true);
    } else {
      await studioApi.navigateTargetBrowser(normalized);
    }
  };

  useEffect(() => {
    if (navigateRequest?.url) {
      void handleLaunchOrNavigate(navigateRequest.url);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [navigateRequest?.seq]);

  const handleHibernate = async () => {
    if (isTauriEnv() && browserActive) {
      await studioApi.closeTargetBrowser().catch(() => {});
    }
    onSetBrowserActive(false);
    onStopPicker();
  };

  return (
    <div className="flex flex-1 flex-col min-w-0 bg-[#0A0C12]">
      {/* Arc-style Address & Inspector Toolbar */}
      <div className="flex h-11 shrink-0 items-center gap-2 border-b border-white/10 bg-[#0E121B] px-2.5">
        <div className="flex items-center gap-0.5">
          <button
            onClick={() => isTauriEnv() && browserActive && studioApi.browserBack()}
            disabled={!browserActive}
            className="rounded-md p-1.5 text-slate-400 hover:bg-white/5 hover:text-slate-100 disabled:opacity-35"
            title="Back"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
          </button>
          <button
            onClick={() => isTauriEnv() && browserActive && studioApi.browserForward()}
            disabled={!browserActive}
            className="rounded-md p-1.5 text-slate-400 hover:bg-white/5 hover:text-slate-100 disabled:opacity-35"
            title="Forward"
          >
            <ArrowRight className="h-3.5 w-3.5" />
          </button>
          <button
            onClick={() => isTauriEnv() && browserActive && studioApi.browserReload()}
            disabled={!browserActive}
            className="rounded-md p-1.5 text-slate-400 hover:bg-white/5 hover:text-slate-100 disabled:opacity-35"
            title="Reload"
          >
            <RefreshCw className="h-3.5 w-3.5" />
          </button>
        </div>

        {/* Address Bar */}
        <form
          onSubmit={(e) => {
            e.preventDefault();
            handleLaunchOrNavigate(urlInput);
          }}
          className="flex flex-1 items-center gap-2 rounded-lg border border-white/10 bg-[#080A0F] px-2.5 py-1 focus-within:border-indigo-400/50"
        >
          <Globe className="h-3.5 w-3.5 shrink-0 text-slate-500" />
          <input
            value={urlInput}
            onChange={(e) => setUrlInput(e.target.value)}
            placeholder="https://example.com"
            className="w-full bg-transparent text-xs text-slate-200 placeholder:text-slate-600 focus:outline-none studio-mono"
          />
          {isCrossDomain && (
            <span
              title="Viewing external server / mirror domain inside embedded browser"
              className="shrink-0 rounded bg-amber-500/15 border border-amber-500/30 px-1.5 py-0.5 text-[10px] font-medium text-amber-300"
            >
              External Site
            </span>
          )}
          <button
            type="submit"
            className="shrink-0 rounded bg-indigo-500/20 px-2 py-0.5 text-[11px] font-medium text-indigo-300 hover:bg-indigo-500/30"
          >
            Go
          </button>
        </form>

        {/* Picker Status Pill */}
        {pickerField && (
          <button
            onClick={onStopPicker}
            className="flex items-center gap-1.5 rounded-lg border border-cyan-400/40 bg-cyan-500/15 px-2.5 py-1 text-[11px] font-medium text-cyan-200 animate-pulse"
          >
            <Crosshair className="h-3.5 w-3.5" />
            <span>Picking: {pickerField}</span>
          </button>
        )}

        {/* Sync Cookies (after manual Cloudflare / Login) */}
        <button
          onClick={onSyncCookies}
          disabled={!browserActive || isSyncingCookies}
          title="Sync WebView2 cookies & User-Agent into Live Tester after clearing verification/login"
          className="flex items-center gap-1.5 rounded-lg border border-white/10 bg-white/[0.04] px-2.5 py-1 text-[11px] font-medium text-slate-200 hover:bg-white/[0.08] disabled:opacity-40"
        >
          <Cookie className="h-3.5 w-3.5 text-amber-300" />
          <span>{isSyncingCookies ? 'Syncing...' : `Sync (${cookiesCount})`}</span>
        </button>

        {/* Hibernate Browser (4GB RAM saver) */}
        {browserActive && (
          <button
            onClick={handleHibernate}
            title="Unload WebView2 to free ~350MB RAM on 4GB PCs"
            className="flex items-center gap-1 rounded-lg border border-white/10 bg-white/[0.03] px-2 py-1 text-[11px] text-slate-400 hover:border-rose-400/40 hover:text-rose-300"
          >
            <MonitorOff className="h-3.5 w-3.5" />
            <span className="hidden xl:inline">Hibernate</span>
          </button>
        )}
      </div>

      {/* Embedded WebView2 Viewport Container */}
      <div ref={viewportRef} className="relative flex-1 overflow-hidden bg-[#07090E]">
        {!browserActive ? (
          <div className="flex h-full flex-col items-center justify-center p-6 text-center">
            <div className="mb-4 flex h-14 w-14 items-center justify-center rounded-2xl border border-white/10 bg-gradient-to-br from-indigo-500/20 to-cyan-500/10">
              <Globe className="h-7 w-7 text-indigo-300" />
            </div>
            <h3 className="text-sm font-semibold text-slate-100">
              Built-in Interactive WebView2 Browser
            </h3>
            <p className="mt-1.5 max-w-md text-xs leading-relaxed text-slate-400">
              Loaded lazily to keep RAM usage low on 4 GB PCs. Launch the site here to clear any
              human verification or login, click elements to auto-pick selectors, and capture APIs,
              video servers, or cross-domain embed/reader links.
            </p>
            <div className="mt-5 flex items-center gap-2">
              <button
                onClick={() => handleLaunchOrNavigate(urlInput || baseUrl)}
                className="flex items-center gap-2 rounded-lg bg-indigo-500 px-4 py-2 text-xs font-semibold text-white hover:bg-indigo-400 transition-colors"
              >
                <Play className="h-3.5 w-3.5" />
                Open Site in WebView
              </button>
            </div>
            <div className="mt-5 flex flex-wrap items-center justify-center gap-3 text-[11px] text-slate-500">
              <span className="flex items-center gap-1">
                <ShieldCheck className="h-3.5 w-3.5 text-emerald-400" />
                Cookie & UA Sync
              </span>
              <span className="flex items-center gap-1">
                <Crosshair className="h-3.5 w-3.5 text-cyan-400" />
                DOM Element Picker
              </span>
              <span className="flex items-center gap-1">
                <MonitorOff className="h-3.5 w-3.5 text-slate-400" />
                1-Click RAM Hibernate
              </span>
            </div>
          </div>
        ) : (
          !isTauriEnv() && (
            <div className="flex h-full flex-col items-center justify-center gap-2 p-6 text-center">
              <span className="rounded-full border border-indigo-400/30 bg-indigo-500/10 px-3 py-1 text-xs text-indigo-300">
                WebView2 Native Host Slot ({urlInput})
              </span>
              <p className="max-w-md text-xs text-slate-400">
                Inside the Tauri v2 Windows desktop app, Edge WebView2 docks directly into this
                exact viewport with live click-to-pick DOM overlay and network sniffing.
              </p>
            </div>
          )
        )}
      </div>
    </div>
  );
}
