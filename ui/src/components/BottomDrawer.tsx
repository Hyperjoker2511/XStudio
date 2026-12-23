import { useState } from 'react';
import {
  ChevronDown,
  ChevronUp,
  Copy,
  Eye,
  FolderOpen,
  Network,
  Package,
  RefreshCw,
  Terminal,
  Trash2,
  Wand2,
  Wifi,
} from 'lucide-react';
import type {
  BuildResult,
  CapturedRequest,
  FeedPage,
  MediaDetails,
  MediaEntry,
  RepoServerStatus,
  RepoStatus,
  VideoSource,
} from '../types/blueprint';

export type DrawerTab = 'network' | 'preview' | 'logs';

interface BottomDrawerProps {
  open: boolean;
  onToggleOpen: () => void;
  tab: DrawerTab;
  onTabChange: (t: DrawerTab) => void;
  capturedRequests: CapturedRequest[];
  onClearRequests: () => void;
  onImportRequest: (req: CapturedRequest) => void;
  previewFeed: FeedPage | null;
  previewDetails: MediaDetails | null;
  previewEntries: MediaEntry[] | null;
  previewVideos: { servers: Array<{ name: string; url: string }>; videos: VideoSource[] } | null;
  previewPages: Array<{ index: number; imageUrl: string }> | null;
  previewNovel: { html: string; text: string } | null;
  onPreviewSeries: (url: string) => void;
  onPreviewEntry: (url: string) => void;
  buildLogs: string[];
  buildResult: BuildResult | null;
  repoStatus: RepoStatus | null;
  onRefreshRepo: () => void;
  onRemoveRepoEntry: (pkgOrId: string) => void;
  onCopyRepoIndex: (kind: 'apk' | 'plugins') => void;
  repoServerStatus: RepoServerStatus | null;
  onToggleRepoServer: () => void;
  onOpenRepoFolder: () => void;
}

export function BottomDrawer({
  open,
  onToggleOpen,
  tab,
  onTabChange,
  capturedRequests,
  onClearRequests,
  onImportRequest,
  previewFeed,
  previewDetails,
  previewEntries,
  previewVideos,
  previewPages,
  previewNovel,
  onPreviewSeries,
  onPreviewEntry,
  buildLogs,
  buildResult,
  repoStatus,
  onRefreshRepo,
  onRemoveRepoEntry,
  onCopyRepoIndex,
  repoServerStatus,
  onToggleRepoServer,
  onOpenRepoFolder,
}: BottomDrawerProps) {
  const [copiedRepo, setCopiedRepo] = useState(false);

  return (
    <div
      className={`flex flex-col border-t border-white/10 bg-[#0C0F17] transition-all ${
        open ? 'h-64' : 'h-9'
      } shrink-0`}
    >
      {/* Drawer Header */}
      <div className="flex h-9 shrink-0 items-center justify-between px-3 select-none">
        <div className="flex items-center gap-1">
          {(
            [
              { id: 'network', label: `Network (${capturedRequests.length})`, icon: Network },
              { id: 'preview', label: 'Live Preview', icon: Eye },
              { id: 'logs', label: 'Build & Repo', icon: Terminal },
            ] as const
          ).map((t) => {
            const Icon = t.icon;
            const active = tab === t.id;
            return (
              <button
                key={t.id}
                onClick={() => {
                  onTabChange(t.id);
                  if (!open) onToggleOpen();
                }}
                className={`flex items-center gap-1.5 rounded-md px-2.5 py-1 text-[11px] font-medium transition-colors ${
                  active && open
                    ? 'bg-indigo-500/20 text-indigo-200'
                    : 'text-slate-400 hover:bg-white/5 hover:text-slate-200'
                }`}
              >
                <Icon className="h-3.5 w-3.5" />
                {t.label}
              </button>
            );
          })}
        </div>

        <div className="flex items-center gap-1.5">
          {open && tab === 'network' && capturedRequests.length > 0 && (
            <button
              onClick={onClearRequests}
              className="flex items-center gap-1 rounded px-2 py-0.5 text-[10px] text-slate-400 hover:bg-white/5 hover:text-slate-200"
            >
              <Trash2 className="h-3 w-3" />
              Clear
            </button>
          )}
          <button
            onClick={onToggleOpen}
            className="rounded p-1 text-slate-400 hover:bg-white/5 hover:text-slate-200"
            title={open ? 'Collapse Drawer' : 'Expand Drawer'}
          >
            {open ? <ChevronDown className="h-4 w-4" /> : <ChevronUp className="h-4 w-4" />}
          </button>
        </div>
      </div>

      {/* Drawer Content */}
      {open && (
        <div className="flex-1 overflow-y-auto border-t border-white/10 p-3">
          {tab === 'network' && (
            <div className="space-y-1.5">
              {capturedRequests.length === 0 ? (
                <div className="py-6 text-center text-xs text-slate-500">
                  Browse the target site in WebView2 to capture <code className="studio-mono">GET</code> /{' '}
                  <code className="studio-mono">POST</code> APIs, <code className="studio-mono">.m3u8</code>{' '}
                  streams, <code className="studio-mono">.vtt</code> subtitles, and external embed requests.
                </div>
              ) : (
                capturedRequests.map((req) => (
                  <div
                    key={req.id}
                    className="flex items-center justify-between gap-2 rounded-lg border border-white/10 bg-white/[0.02] px-2.5 py-1.5 text-[11px]"
                  >
                    <div className="flex items-center gap-2 min-w-0">
                      <span
                        className={`shrink-0 rounded px-1.5 py-0.5 text-[10px] font-semibold studio-mono ${
                          req.method === 'POST'
                            ? 'bg-amber-500/20 text-amber-300'
                            : 'bg-cyan-500/20 text-cyan-300'
                        }`}
                      >
                        {req.method}
                      </span>
                      {req.isCrossDomain && (
                        <span className="shrink-0 rounded bg-purple-500/20 px-1.5 py-0.5 text-[10px] text-purple-200">
                          External
                        </span>
                      )}
                      {(req.kind === 'media' || req.kind === 'subtitle') && (
                        <span className="shrink-0 rounded bg-emerald-500/20 px-1.5 py-0.5 text-[10px] text-emerald-200">
                          {req.kind}
                        </span>
                      )}
                      <span className="truncate studio-mono text-slate-300" title={req.url}>
                        {req.url}
                      </span>
                    </div>
                    <button
                      onClick={() => onImportRequest(req)}
                      className="shrink-0 flex items-center gap-1 rounded bg-indigo-500/20 px-2 py-0.5 text-[10px] font-medium text-indigo-200 hover:bg-indigo-500/30"
                    >
                      <Wand2 className="h-3 w-3" />
                      Use
                    </button>
                  </div>
                ))
              )}
            </div>
          )}

          {tab === 'preview' && (
            <div className="space-y-3">
              {!previewFeed && !previewDetails && !previewEntries && !previewVideos && !previewPages && !previewNovel && (
                <div className="py-6 text-center text-xs text-slate-500">
                  Click any <strong>Test</strong> button in the left panel to preview parsed cards,
                  synopsis, episodes/chapters, videos/subtitles, or novel text.
                </div>
              )}

              {previewFeed && (
                <div>
                  <div className="mb-2 text-[11px] font-medium text-slate-400">
                    Feed Results ({previewFeed.items.length} items, hasNext={String(previewFeed.hasNextPage)})
                  </div>
                  <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 gap-2">
                    {previewFeed.items.slice(0, 12).map((item, i) => (
                      <button
                        key={i}
                        onClick={() => onPreviewSeries(item.url)}
                        className="group flex flex-col overflow-hidden rounded-lg border border-white/10 bg-[#090B10] text-left hover:border-indigo-400/50 transition-colors"
                      >
                        <div className="h-24 w-full bg-white/5 overflow-hidden">
                          {item.cover && (
                            <img src={item.cover} alt={item.title} className="h-full w-full object-cover group-hover:scale-105 transition-transform" />
                          )}
                        </div>
                        <div className="p-1.5 text-[11px] font-medium text-slate-200 line-clamp-2">
                          {item.title}
                        </div>
                      </button>
                    ))}
                  </div>
                </div>
              )}

              {previewDetails && (
                <div className="rounded-xl border border-white/10 bg-[#090B10] p-3 flex gap-3">
                  {previewDetails.cover && (
                    <img src={previewDetails.cover} alt={previewDetails.title} className="h-28 w-20 rounded-lg object-cover shrink-0" />
                  )}
                  <div className="min-w-0 space-y-1">
                    <div className="text-xs font-semibold text-slate-100">{previewDetails.title}</div>
                    <div className="text-[10px] text-slate-400">
                      Status: <span className="text-slate-200">{previewDetails.status}</span>
                      {previewDetails.author && ` · ${previewDetails.author}`}
                    </div>
                    {previewDetails.genres.length > 0 && (
                      <div className="flex flex-wrap gap-1 pt-0.5">
                        {previewDetails.genres.slice(0, 8).map((g) => (
                          <span key={g} className="rounded bg-white/5 px-1.5 py-0.5 text-[10px] text-slate-300">
                            {g}
                          </span>
                        ))}
                      </div>
                    )}
                    {previewDetails.synopsis && (
                      <p className="text-[11px] text-slate-300 line-clamp-3 leading-relaxed">
                        {previewDetails.synopsis}
                      </p>
                    )}
                  </div>
                </div>
              )}

              {previewEntries && (
                <div className="space-y-1">
                  <div className="text-[11px] font-medium text-slate-400">
                    Entries ({previewEntries.length}) — click one to test content
                  </div>
                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-1 max-h-40 overflow-y-auto">
                    {previewEntries.slice(0, 30).map((ep, i) => (
                      <button
                        key={i}
                        onClick={() => onPreviewEntry(ep.url)}
                        className="flex items-center justify-between rounded-md border border-white/10 bg-[#090B10] px-2.5 py-1 text-left text-[11px] text-slate-200 hover:border-indigo-400/50"
                      >
                        <span className="truncate">{ep.name}</span>
                        {ep.number != null && <span className="text-[10px] text-slate-500">#{ep.number}</span>}
                      </button>
                    ))}
                  </div>
                </div>
              )}

              {previewVideos && (
                <div className="space-y-2 text-[11px]">
                  <div className="text-slate-400">
                    Servers: {previewVideos.servers.map((s) => s.name).join(', ')}
                  </div>
                  {previewVideos.videos.map((v, i) => (
                    <div key={i} className="rounded-lg border border-white/10 bg-[#090B10] p-2 space-y-1">
                      <div className="font-semibold text-indigo-300">{v.quality}</div>
                      <div className="truncate studio-mono text-slate-300">{v.url}</div>
                      {v.subtitles.length > 0 && (
                        <div className="text-emerald-300">
                          Subtitles: {v.subtitles.map((s) => s.label || s.lang).join(', ')}
                        </div>
                      )}
                    </div>
                  ))}
                </div>
              )}

              {previewPages && (
                <div className="text-[11px] text-emerald-300">
                  Extracted {previewPages.length} manga pages. First: {previewPages[0]?.imageUrl}
                </div>
              )}

              {previewNovel && (
                <div className="rounded-lg border border-white/10 bg-[#090B10] p-3 text-xs text-slate-300 whitespace-pre-wrap max-h-44 overflow-y-auto leading-relaxed">
                  {previewNovel.text.slice(0, 1200)}
                </div>
              )}
            </div>
          )}

          {tab === 'logs' && (
            <div className="space-y-3">
              {/* Multi-Extension Repository Card */}
              <div className="rounded-lg border border-indigo-400/20 bg-[#090B10] p-2.5 space-y-2">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex items-center gap-1.5 text-[11px] font-semibold text-indigo-200">
                    <Package className="h-3.5 w-3.5 text-indigo-400" />
                    Multi-Extension Repository ({(repoStatus?.apkEntries.length ?? 0) + (repoStatus?.lnreaderEntries.length ?? 0)} sources)
                  </div>
                  <div className="flex flex-wrap items-center gap-1.5">
                    <button
                      onClick={onToggleRepoServer}
                      title="Serve your local repo over Wi-Fi so your Android phone can install directly in Aniyomi / Kuukiyomi / Mihon"
                      className={`flex items-center gap-1 rounded px-2 py-0.5 text-[10px] font-medium transition-colors ${
                        repoServerStatus?.running
                          ? 'bg-emerald-500/20 text-emerald-200 border border-emerald-400/30'
                          : 'bg-cyan-500/15 text-cyan-200 hover:bg-cyan-500/25'
                      }`}
                    >
                      <Wifi className="h-3 w-3" />
                      {repoServerStatus?.running ? `Wi-Fi Live :${repoServerStatus.port}` : 'Serve Wi-Fi Repo'}
                    </button>
                    <button
                      onClick={onOpenRepoFolder}
                      className="flex items-center gap-1 rounded bg-white/5 px-2 py-0.5 text-[10px] text-slate-300 hover:bg-white/10"
                    >
                      <FolderOpen className="h-3 w-3" />
                      Open Folder
                    </button>
                    <button
                      onClick={onRefreshRepo}
                      className="flex items-center gap-1 rounded bg-white/5 px-2 py-0.5 text-[10px] text-slate-300 hover:bg-white/10"
                    >
                      <RefreshCw className="h-3 w-3" />
                      Refresh
                    </button>
                    <button
                      onClick={() => onCopyRepoIndex('apk')}
                      className="flex items-center gap-1 rounded bg-indigo-500/20 px-2 py-0.5 text-[10px] text-indigo-200 hover:bg-indigo-500/30"
                    >
                      <Copy className="h-3 w-3" />
                      Copy index.min.json
                    </button>
                    <button
                      onClick={() => onCopyRepoIndex('plugins')}
                      className="flex items-center gap-1 rounded bg-amber-500/20 px-2 py-0.5 text-[10px] text-amber-200 hover:bg-amber-500/30"
                    >
                      <Copy className="h-3 w-3" />
                      Copy plugins.min.json
                    </button>
                  </div>
                </div>
                {repoServerStatus?.running && (
                  <div className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-emerald-500/25 bg-emerald-500/10 px-2.5 py-1.5 text-[10px] text-emerald-200">
                    <span className="studio-mono truncate">
                      Aniyomi/Kuukiyomi/Mihon URL: <strong>{repoServerStatus.aniyomiRepoUrl}</strong>
                    </span>
                    <button
                      onClick={() => navigator.clipboard.writeText(repoServerStatus.aniyomiRepoUrl)}
                      className="rounded bg-emerald-400/20 px-2 py-0.5 text-[10px] font-medium hover:bg-emerald-400/30"
                    >
                      Copy LAN URL
                    </button>
                  </div>
                )}
                {repoStatus && (
                  <div className="text-[10px] text-slate-500 studio-mono truncate">
                    Folder: {repoStatus.repoDir} — Host this folder on GitHub Pages or use Wi-Fi Repo above.
                  </div>
                )}
                {repoStatus && (repoStatus.apkEntries.length > 0 || repoStatus.lnreaderEntries.length > 0) && (
                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-1.5 max-h-28 overflow-y-auto">
                    {repoStatus.apkEntries.map((item) => (
                      <div
                        key={item.pkg}
                        className="flex items-center justify-between gap-2 rounded border border-white/10 bg-white/[0.02] px-2 py-1 text-[10px]"
                      >
                        <div className="min-w-0">
                          <div className="font-medium text-slate-200 truncate">{item.name}</div>
                          <div className="studio-mono text-slate-500 truncate">
                            {item.lang} • v{item.version} • {item.apk}
                          </div>
                        </div>
                        <button
                          onClick={() => onRemoveRepoEntry(item.pkg)}
                          title="Remove from repo"
                          className="shrink-0 rounded p-1 text-slate-500 hover:bg-rose-500/20 hover:text-rose-300"
                        >
                          <Trash2 className="h-3 w-3" />
                        </button>
                      </div>
                    ))}
                    {repoStatus.lnreaderEntries.map((plg) => (
                      <div
                        key={plg.id}
                        className="flex items-center justify-between gap-2 rounded border border-amber-500/20 bg-amber-500/[0.04] px-2 py-1 text-[10px]"
                      >
                        <div className="min-w-0">
                          <div className="font-medium text-amber-200 truncate">{plg.name} (LNReader)</div>
                          <div className="studio-mono text-slate-500 truncate">
                            {plg.lang} • v{plg.version} • {plg.url}
                          </div>
                        </div>
                        <button
                          onClick={() => onRemoveRepoEntry(plg.id)}
                          title="Remove from repo"
                          className="shrink-0 rounded p-1 text-slate-500 hover:bg-rose-500/20 hover:text-rose-300"
                        >
                          <Trash2 className="h-3 w-3" />
                        </button>
                      </div>
                    ))}
                  </div>
                )}
              </div>

              {buildLogs.length === 0 ? (
                <div className="py-3 text-center text-xs text-slate-500">
                  No build logs yet. Click <strong>Build</strong> to compile your extension APK / JS and auto-add it to the repo above.
                </div>
              ) : (
                <pre className="rounded-lg border border-white/10 bg-[#090B10] p-2.5 text-[11px] text-slate-300 studio-mono whitespace-pre-wrap">
                  {buildLogs.join('\n')}
                </pre>
              )}

              {buildResult && (
                <div className="rounded-lg border border-emerald-500/30 bg-emerald-500/5 p-2.5 space-y-1.5">
                  <div className="flex items-center justify-between">
                    <span className="text-[11px] font-semibold text-emerald-300">
                      Latest Repo Entry (auto-added to index)
                    </span>
                    <button
                      onClick={() => {
                        navigator.clipboard.writeText(buildResult.repoEntryJson);
                        setCopiedRepo(true);
                        setTimeout(() => setCopiedRepo(false), 1500);
                      }}
                      className="flex items-center gap-1 rounded bg-white/10 px-2 py-0.5 text-[10px] text-slate-200"
                    >
                      <Copy className="h-3 w-3" />
                      {copiedRepo ? 'Copied!' : 'Copy'}
                    </button>
                  </div>
                  <pre className="text-[10px] text-slate-300 studio-mono overflow-x-auto">
                    {buildResult.repoEntryJson}
                  </pre>
                </div>
              )}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
