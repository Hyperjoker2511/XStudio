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
  const [copiedLan, setCopiedLan] = useState(false);

  return (
    <div
      className={`flex flex-col border-t border-[#27272A] bg-[#0C0C0E] transition-all ${
        open ? 'h-60' : 'h-9'
      } shrink-0`}
    >
      {/* Drawer Header */}
      <div className="flex h-9 shrink-0 items-center justify-between px-3 select-none">
        <div className="flex items-center gap-1">
          {(
            [
              { id: 'network', label: `Network (${capturedRequests.length})`, icon: Network },
              { id: 'preview', label: 'Preview', icon: Eye },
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
                className={`flex items-center gap-1.5 rounded px-2.5 py-1 text-[11px] font-medium transition-colors ${
                  active && open
                    ? 'bg-[#27272A] text-white'
                    : 'text-[#71717A] hover:bg-[#18181B] hover:text-[#D4D4D8]'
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
              className="flex items-center gap-1 rounded px-2 py-0.5 text-[10px] text-[#71717A] hover:bg-[#18181B] hover:text-[#D4D4D8]"
            >
              <Trash2 className="h-3 w-3" />
              Clear
            </button>
          )}
          <button
            onClick={onToggleOpen}
            className="rounded p-1 text-[#71717A] hover:bg-[#18181B] hover:text-white"
            title={open ? 'Collapse Drawer' : 'Expand Drawer'}
          >
            {open ? <ChevronDown className="h-4 w-4" /> : <ChevronUp className="h-4 w-4" />}
          </button>
        </div>
      </div>

      {/* Drawer Content */}
      {open && (
        <div className="flex-1 overflow-y-auto border-t border-[#27272A] p-3">
          {tab === 'network' && (
            <div className="space-y-1.5">
              {capturedRequests.length === 0 ? (
                <div className="py-6 text-center text-xs text-[#71717A]">
                  Open a site in the browser to capture <code className="studio-mono">GET</code> /{' '}
                  <code className="studio-mono">POST</code> APIs,{' '}
                  <code className="studio-mono">.m3u8</code> streams, and{' '}
                  <code className="studio-mono">.vtt</code> subtitles.
                </div>
              ) : (
                capturedRequests.map((req) => (
                  <div
                    key={req.id}
                    className="flex items-center justify-between gap-2 rounded-md border border-[#27272A] bg-[#09090B] px-2.5 py-1.5 text-[11px]"
                  >
                    <div className="flex items-center gap-2 min-w-0">
                      <span className="shrink-0 rounded border border-[#27272A] bg-[#18181B] px-1.5 py-0.5 text-[10px] font-semibold studio-mono text-[#E4E4E7]">
                        {req.method}
                      </span>
                      {req.isCrossDomain && (
                        <span className="shrink-0 rounded border border-[#27272A] bg-[#141417] px-1.5 py-0.5 text-[10px] text-[#A1A1AA]">
                          External
                        </span>
                      )}
                      {(req.kind === 'media' || req.kind === 'subtitle') && (
                        <span className="shrink-0 rounded bg-emerald-500/15 px-1.5 py-0.5 text-[10px] text-emerald-300">
                          {req.kind}
                        </span>
                      )}
                      <span className="truncate studio-mono text-[#D4D4D8]" title={req.url}>
                        {req.url}
                      </span>
                    </div>
                    <button
                      onClick={() => onImportRequest(req)}
                      className="shrink-0 flex items-center gap-1 rounded bg-white px-2 py-0.5 text-[10px] font-semibold text-[#09090B] hover:bg-[#E4E4E7]"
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
              {!previewFeed &&
                !previewDetails &&
                !previewEntries &&
                !previewVideos &&
                !previewPages &&
                !previewNovel && (
                  <div className="py-6 text-center text-xs text-[#71717A]">
                    Click any <strong>Test</strong> button in the left panel to preview parsed items,
                    synopsis, episodes, or streams.
                  </div>
                )}

              {previewFeed && (
                <div>
                  <div className="mb-2 text-[11px] font-medium text-[#A1A1AA]">
                    Results ({previewFeed.items.length} items, next={String(previewFeed.hasNextPage)})
                  </div>
                  <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 gap-2">
                    {previewFeed.items.slice(0, 12).map((item, i) => (
                      <button
                        key={i}
                        onClick={() => onPreviewSeries(item.url)}
                        className="group flex flex-col overflow-hidden rounded-md border border-[#27272A] bg-[#09090B] text-left hover:border-[#71717A] transition-colors"
                      >
                        <div className="h-24 w-full bg-[#141417] overflow-hidden">
                          {item.cover && (
                            <img
                              src={item.cover}
                              alt={item.title}
                              className="h-full w-full object-cover"
                            />
                          )}
                        </div>
                        <div className="p-1.5 text-[11px] font-medium text-[#E4E4E7] line-clamp-2">
                          {item.title}
                        </div>
                      </button>
                    ))}
                  </div>
                </div>
              )}

              {previewDetails && (
                <div className="rounded-lg border border-[#27272A] bg-[#09090B] p-3 flex gap-3">
                  {previewDetails.cover && (
                    <img
                      src={previewDetails.cover}
                      alt={previewDetails.title}
                      className="h-28 w-20 rounded-md object-cover shrink-0"
                    />
                  )}
                  <div className="space-y-1 min-w-0">
                    <div className="text-xs font-semibold text-white">{previewDetails.title}</div>
                    <div className="text-[10px] text-[#A1A1AA]">
                      {previewDetails.status} • {previewDetails.genres.join(', ') || 'No genres'}
                    </div>
                    {previewDetails.synopsis && (
                      <p className="text-[11px] text-[#D4D4D8] line-clamp-3 leading-relaxed">
                        {previewDetails.synopsis}
                      </p>
                    )}
                  </div>
                </div>
              )}

              {previewEntries && (
                <div className="space-y-1">
                  <div className="text-[11px] font-medium text-[#A1A1AA]">
                    Entries ({previewEntries.length}) — click one to test content
                  </div>
                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-1 max-h-40 overflow-y-auto">
                    {previewEntries.slice(0, 30).map((ep, i) => (
                      <button
                        key={i}
                        onClick={() => onPreviewEntry(ep.url)}
                        className="flex items-center justify-between rounded border border-[#27272A] bg-[#09090B] px-2.5 py-1 text-left text-[11px] text-[#E4E4E7] hover:border-[#71717A]"
                      >
                        <span className="truncate">{ep.name}</span>
                        {ep.number != null && (
                          <span className="text-[10px] text-[#71717A]">#{ep.number}</span>
                        )}
                      </button>
                    ))}
                  </div>
                </div>
              )}

              {previewVideos && (
                <div className="space-y-2 text-[11px]">
                  <div className="text-[#A1A1AA]">
                    Servers: {previewVideos.servers.map((s) => s.name).join(', ')}
                  </div>
                  {previewVideos.videos.map((v, i) => (
                    <div
                      key={i}
                      className="rounded-md border border-[#27272A] bg-[#09090B] p-2 space-y-1"
                    >
                      <div className="font-semibold text-white">{v.quality}</div>
                      <div className="truncate studio-mono text-[#D4D4D8]">{v.url}</div>
                      {v.subtitles.length > 0 && (
                        <div className="text-emerald-400">
                          Subtitles: {v.subtitles.map((s) => s.label || s.lang).join(', ')}
                        </div>
                      )}
                    </div>
                  ))}
                </div>
              )}

              {previewPages && (
                <div className="text-[11px] text-emerald-400">
                  Extracted {previewPages.length} manga pages. First: {previewPages[0]?.imageUrl}
                </div>
              )}

              {previewNovel && (
                <div className="rounded-md border border-[#27272A] bg-[#09090B] p-3 text-xs text-[#D4D4D8] whitespace-pre-wrap max-h-44 overflow-y-auto leading-relaxed">
                  {previewNovel.text.slice(0, 1200)}
                </div>
              )}
            </div>
          )}

          {tab === 'logs' && (
            <div className="space-y-3">
              <div className="rounded-lg border border-[#27272A] bg-[#09090B] p-2.5 space-y-2">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex items-center gap-1.5 text-[11px] font-semibold text-white">
                    <Package className="h-3.5 w-3.5 text-[#A1A1AA]" />
                    Repository ({(repoStatus?.apkEntries.length ?? 0) + (repoStatus?.lnreaderEntries.length ?? 0)})
                  </div>
                  <div className="flex flex-wrap items-center gap-1.5">
                    <button
                      onClick={onToggleRepoServer}
                      className={`flex items-center gap-1 rounded px-2 py-0.5 text-[10px] font-medium transition-colors ${
                        repoServerStatus?.running
                          ? 'bg-emerald-500/20 text-emerald-300 border border-emerald-500/30'
                          : 'border border-[#27272A] bg-[#141417] text-[#E4E4E7] hover:border-[#52525B]'
                      }`}
                    >
                      <Wifi className="h-3 w-3" />
                      {repoServerStatus?.running ? `Wi-Fi :${repoServerStatus.port}` : 'Serve Wi-Fi'}
                    </button>
                    <button
                      onClick={onOpenRepoFolder}
                      className="flex items-center gap-1 rounded border border-[#27272A] bg-[#141417] px-2 py-0.5 text-[10px] text-[#D4D4D8] hover:border-[#52525B]"
                    >
                      <FolderOpen className="h-3 w-3" />
                      Folder
                    </button>
                    <button
                      onClick={onRefreshRepo}
                      className="flex items-center gap-1 rounded border border-[#27272A] bg-[#141417] px-2 py-0.5 text-[10px] text-[#D4D4D8] hover:border-[#52525B]"
                    >
                      <RefreshCw className="h-3 w-3" />
                    </button>
                    <button
                      onClick={() => onCopyRepoIndex('apk')}
                      className="flex items-center gap-1 rounded border border-[#27272A] bg-[#18181B] px-2 py-0.5 text-[10px] text-[#E4E4E7] hover:border-[#52525B]"
                    >
                      <Copy className="h-3 w-3" />
                      index.min.json
                    </button>
                    <button
                      onClick={() => onCopyRepoIndex('plugins')}
                      className="flex items-center gap-1 rounded border border-[#27272A] bg-[#18181B] px-2 py-0.5 text-[10px] text-[#E4E4E7] hover:border-[#52525B]"
                    >
                      <Copy className="h-3 w-3" />
                      plugins.min.json
                    </button>
                  </div>
                </div>
                {repoServerStatus?.running && (
                  <div className="flex flex-wrap items-center justify-between gap-2 rounded border border-emerald-500/30 bg-emerald-950/30 px-2.5 py-1.5 text-[10px] text-emerald-200">
                    <span className="studio-mono truncate">
                      Repo URL: <strong>{repoServerStatus.aniyomiRepoUrl}</strong>
                    </span>
                    <button
                      onClick={() => {
                        navigator.clipboard.writeText(repoServerStatus.aniyomiRepoUrl);
                        setCopiedLan(true);
                        setTimeout(() => setCopiedLan(false), 1500);
                      }}
                      className="rounded bg-white px-2 py-0.5 text-[10px] font-semibold text-[#09090B]"
                    >
                      {copiedLan ? 'Copied!' : 'Copy URL'}
                    </button>
                  </div>
                )}
                {repoStatus && (
                  <div className="text-[10px] text-[#71717A] studio-mono truncate">
                    {repoStatus.repoDir}
                  </div>
                )}
                {repoStatus && (repoStatus.apkEntries.length > 0 || repoStatus.lnreaderEntries.length > 0) && (
                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-1.5 max-h-28 overflow-y-auto">
                    {repoStatus.apkEntries.map((item) => (
                      <div
                        key={item.pkg}
                        className="flex items-center justify-between gap-2 rounded border border-[#27272A] bg-[#111113] px-2 py-1 text-[10px]"
                      >
                        <div className="min-w-0">
                          <div className="font-medium text-white truncate">{item.name}</div>
                          <div className="studio-mono text-[#71717A] truncate">
                            {item.lang} • v{item.version} • {item.apk}
                          </div>
                        </div>
                        <button
                          onClick={() => onRemoveRepoEntry(item.pkg)}
                          title="Remove from repo"
                          className="shrink-0 rounded p-1 text-[#71717A] hover:bg-rose-500/20 hover:text-rose-300"
                        >
                          <Trash2 className="h-3 w-3" />
                        </button>
                      </div>
                    ))}
                    {repoStatus.lnreaderEntries.map((plg) => (
                      <div
                        key={plg.id}
                        className="flex items-center justify-between gap-2 rounded border border-[#27272A] bg-[#111113] px-2 py-1 text-[10px]"
                      >
                        <div className="min-w-0">
                          <div className="font-medium text-white truncate">{plg.name} (JS)</div>
                          <div className="studio-mono text-[#71717A] truncate">
                            {plg.lang} • v{plg.version} • {plg.url}
                          </div>
                        </div>
                        <button
                          onClick={() => onRemoveRepoEntry(plg.id)}
                          title="Remove from repo"
                          className="shrink-0 rounded p-1 text-[#71717A] hover:bg-rose-500/20 hover:text-rose-300"
                        >
                          <Trash2 className="h-3 w-3" />
                        </button>
                      </div>
                    ))}
                  </div>
                )}
              </div>

              {buildLogs.length === 0 ? (
                <div className="py-3 text-center text-xs text-[#71717A]">
                  Build logs will appear here.
                </div>
              ) : (
                <pre className="rounded-md border border-[#27272A] bg-[#09090B] p-2.5 text-[11px] text-[#D4D4D8] studio-mono whitespace-pre-wrap">
                  {buildLogs.join('\n')}
                </pre>
              )}

              {buildResult && (
                <div className="rounded-md border border-[#27272A] bg-[#09090B] p-2.5 space-y-1.5">
                  <div className="flex items-center justify-between">
                    <span className="text-[11px] font-semibold text-emerald-400">
                      Repo Index Entry
                    </span>
                    <button
                      onClick={() => {
                        navigator.clipboard.writeText(buildResult.repoEntryJson);
                        setCopiedRepo(true);
                        setTimeout(() => setCopiedRepo(false), 1500);
                      }}
                      className="flex items-center gap-1 rounded border border-[#27272A] bg-[#18181B] px-2 py-0.5 text-[10px] text-[#E4E4E7]"
                    >
                      <Copy className="h-3 w-3" />
                      {copiedRepo ? 'Copied!' : 'Copy'}
                    </button>
                  </div>
                  <pre className="text-[10px] text-[#A1A1AA] studio-mono overflow-x-auto">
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
