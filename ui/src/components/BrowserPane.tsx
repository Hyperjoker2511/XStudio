import { useEffect, useRef, useState } from 'react';
import {
  AlertCircle,
  ArrowLeft,
  ArrowRight,
  Cookie,
  Crosshair,
  ExternalLink,
  Globe,
  Loader2,
  MonitorOff,
  Play,
  RefreshCw,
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

function normalizeUrl(raw: string): string {
  const trimmed = raw.trim();
  if (!trimmed) return '';
  return /^https?:\/\//i.test(trimmed) ? trimmed : `https://${trimmed}`;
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
  const [isOpening, setIsOpening] = useState(false);
  const [browserError, setBrowserError] = useState<string | null>(null);
  const viewportRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (currentUrl) setUrlInput(currentUrl);
  }, [currentUrl]);

  const isCrossDomain = (() => {
    try {
      const a = new URL(normalizeUrl(baseUrl)).hostname;
      const b = new URL(normalizeUrl(currentUrl || baseUrl)).hostname;
      return a !== b;
    } catch {
      return false;
    }
  })();

  const getBounds = () => {
    const el = viewportRef.current;
    if (!el) return { x: 460, y: 92, width: 640, height: 480 };
    const r = el.getBoundingClientRect();
    return {
      x: Math.max(0, Math.round(r.left)),
      y: Math.max(0, Math.round(r.top)),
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
    const normalized = normalizeUrl(target);
    if (!normalized) {
      setBrowserError('Enter a valid website URL first (e.g. https://example.com).');
      return;
    }
    setBrowserError(null);
    setUrlInput(normalized);
    onUrlChange(normalized);
    if (!isTauriEnv()) {
      onSetBrowserActive(true);
      return;
    }
    setIsOpening(true);
    try {
      if (!browserActive) {
        await studioApi.openTargetBrowser(normalized, getBounds());
        onSetBrowserActive(true);
      } else {
        await studioApi.navigateTargetBrowser(normalized);
      }
    } catch (err) {
      setBrowserError(`Could not open WebView2: ${String(err)}`);
    } finally {
      setIsOpening(false);
    }
  };

  useEffect(() => {
    if (navigateRequest?.url) {
      void handleLaunchOrNavigate(navigateRequest.url);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [navigateRequest?.seq]);

  const handleHibernate = async () => {
    setBrowserError(null);
    if (isTauriEnv() && browserActive) {
      await studioApi.closeTargetBrowser().catch(() => {});
    }
    onSetBrowserActive(false);
    onStopPicker();
  };

  return (
    <div className="flex flex-1 flex-col min-w-0 bg-[#0A0A0B]">
      {/* Address & Controls Toolbar */}
      <div className="flex h-11 shrink-0 items-center gap-2 border-b border-[#27272A] bg-[#0C0C0E] px-2.5">
        <div className="flex items-center gap-0.5">
          <button
            onClick={() =>
              isTauriEnv() &&
              browserActive &&
              studioApi.browserBack().catch((e) => setBrowserError(String(e)))
            }
            disabled={!browserActive}
            className="rounded p-1.5 text-[#A1A1AA] hover:bg-[#18181B] hover:text-white disabled:opacity-35"
            title="Back"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
          </button>
          <button
            onClick={() =>
              isTauriEnv() &&
              browserActive &&
              studioApi.browserForward().catch((e) => setBrowserError(String(e)))
            }
            disabled={!browserActive}
            className="rounded p-1.5 text-[#A1A1AA] hover:bg-[#18181B] hover:text-white disabled:opacity-35"
            title="Forward"
          >
            <ArrowRight className="h-3.5 w-3.5" />
          </button>
          <button
            onClick={() =>
              isTauriEnv() &&
              browserActive &&
              studioApi.browserReload().catch((e) => setBrowserError(String(e)))
            }
            disabled={!browserActive}
            className="rounded p-1.5 text-[#A1A1AA] hover:bg-[#18181B] hover:text-white disabled:opacity-35"
            title="Reload"
          >
            <RefreshCw className="h-3.5 w-3.5" />
          </button>
        </div>

        {/* Address Bar */}
        <form
          onSubmit={(e) => {
            e.preventDefault();
            void handleLaunchOrNavigate(urlInput);
          }}
          className="flex flex-1 items-center gap-2 rounded-md border border-[#27272A] bg-[#09090B] px-2.5 py-1 focus-within:border-[#71717A]"
        >
          <Globe className="h-3.5 w-3.5 shrink-0 text-[#52525B]" />
          <input
            value={urlInput}
            onChange={(e) => {
              setUrlInput(e.target.value);
              if (browserError) setBrowserError(null);
            }}
            placeholder="https://example.com"
            className="w-full bg-transparent text-xs text-[#FAFAFA] placeholder:text-[#52525B] focus:outline-none studio-mono"
          />
          {isCrossDomain && (
            <span
              title="Viewing external server / mirror domain inside embedded browser"
              className="shrink-0 rounded border border-amber-500/30 bg-amber-500/10 px-1.5 py-0.5 text-[10px] font-medium text-amber-300"
            >
              External Site
            </span>
          )}
          <button
            type="submit"
            disabled={isOpening}
            className="shrink-0 flex items-center gap-1 rounded bg-white px-2.5 py-0.5 text-[11px] font-semibold text-[#09090B] hover:bg-[#E4E4E7] disabled:opacity-50"
          >
            {isOpening && <Loader2 className="h-3 w-3 animate-spin" />}
            Go
          </button>
        </form>

        {/* Picker Status Pill */}
        {pickerField && (
          <button
            onClick={onStopPicker}
            className="flex items-center gap-1.5 rounded-md border border-white/40 bg-white/10 px-2.5 py-1 text-[11px] font-medium text-white"
          >
            <Crosshair className="h-3.5 w-3.5" />
            <span>Picking: {pickerField}</span>
          </button>
        )}

        {/* Sync Cookies */}
        <button
          onClick={onSyncCookies}
          disabled={!browserActive || isSyncingCookies}
          title="Sync browser cookies & User-Agent into Live Tester after clearing verification/login"
          className="flex items-center gap-1.5 rounded-md border border-[#27272A] bg-[#141417] px-2.5 py-1 text-[11px] font-medium text-[#E4E4E7] hover:border-[#52525B] disabled:opacity-40"
        >
          <Cookie className="h-3.5 w-3.5 text-[#A1A1AA]" />
          <span>{isSyncingCookies ? 'Syncing...' : `Sync (${cookiesCount})`}</span>
        </button>

        {/* Pop Out Browser Window */}
        <button
          onClick={async () => {
            const target = normalizeUrl(urlInput || baseUrl);
            if (!target) {
              setBrowserError('Enter a valid website URL first.');
              return;
            }
            setBrowserError(null);
            if (!isTauriEnv()) {
              onSetBrowserActive(true);
              return;
            }
            setIsOpening(true);
            try {
              await studioApi.openTargetBrowser(target, getBounds(), undefined, true);
              onSetBrowserActive(true);
            } catch (err) {
              setBrowserError(`Pop-out failed: ${String(err)}`);
            } finally {
              setIsOpening(false);
            }
          }}
          title="Open site in a separate browser window"
          className="flex items-center gap-1 rounded-md border border-[#27272A] bg-[#141417] px-2 py-1 text-[11px] text-[#D4D4D8] hover:border-[#52525B]"
        >
          <ExternalLink className="h-3.5 w-3.5" />
          <span className="hidden xl:inline">Pop Out</span>
        </button>

        {/* Hibernate Browser (4GB RAM saver) */}
        {browserActive && (
          <button
            onClick={handleHibernate}
            title="Unload WebView2 to free ~350MB RAM on 4GB PCs"
            className="flex items-center gap-1 rounded-md border border-[#27272A] bg-[#141417] px-2 py-1 text-[11px] text-[#A1A1AA] hover:border-rose-500/40 hover:text-rose-300"
          >
            <MonitorOff className="h-3.5 w-3.5" />
            <span className="hidden xl:inline">Hibernate</span>
          </button>
        )}
      </div>

      {/* Inline Error Banner */}
      {browserError && (
        <div className="flex items-center justify-between gap-2 border-b border-rose-500/30 bg-rose-950/40 px-3 py-2 text-xs text-rose-200">
          <div className="flex items-center gap-2 min-w-0">
            <AlertCircle className="h-4 w-4 shrink-0 text-rose-400" />
            <span className="truncate">{browserError}</span>
          </div>
          <button
            onClick={() => setBrowserError(null)}
            className="shrink-0 text-[11px] text-rose-300 hover:text-white underline"
          >
            Dismiss
          </button>
        </div>
      )}

      {/* Embedded WebView2 Viewport Container */}
      <div ref={viewportRef} className="relative flex-1 overflow-hidden bg-[#09090B]">
        {!browserActive ? (
          <div className="flex h-full flex-col items-center justify-center p-6 text-center">
            <div className="mb-4 flex h-12 w-12 items-center justify-center rounded-xl border border-[#27272A] bg-[#111113]">
              <Globe className="h-6 w-6 text-[#A1A1AA]" />
            </div>
            <h3 className="text-sm font-semibold text-white">
              Embedded Browser
            </h3>
            <p className="mt-1.5 max-w-sm text-xs leading-relaxed text-[#71717A]">
              Opens the target website inside XStudio so you can pass logins or checks, pick page
              elements, and capture API requests.
            </p>
            <div className="mt-5 flex items-center gap-2">
              <button
                onClick={() => void handleLaunchOrNavigate(urlInput || baseUrl)}
                disabled={isOpening}
                className="flex items-center gap-2 rounded-md bg-white px-4 py-2 text-xs font-semibold text-[#09090B] hover:bg-[#E4E4E7] disabled:opacity-50 transition-colors"
              >
                {isOpening ? (
                  <Loader2 className="h-3.5 w-3.5 animate-spin" />
                ) : (
                  <Play className="h-3.5 w-3.5" />
                )}
                {isOpening ? 'Opening...' : 'Open Site in Browser'}
              </button>
            </div>
          </div>
        ) : (
          !isTauriEnv() && (
            <div className="flex h-full flex-col items-center justify-center gap-2 p-6 text-center">
              <span className="rounded border border-[#27272A] bg-[#141417] px-3 py-1 text-xs text-[#D4D4D8] studio-mono">
                WebView2 Slot ({urlInput})
              </span>
              <p className="max-w-md text-xs text-[#71717A]">
                Inside the Windows desktop app, Edge WebView2 docks directly into this viewport.
              </p>
            </div>
          )
        )}
      </div>
    </div>
  );
}
