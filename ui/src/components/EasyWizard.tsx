import { useState } from 'react';
import {
  AlertTriangle,
  CheckCircle2,
  ChevronRight,
  Crosshair,
  ExternalLink,
  Film,
  BookOpen,
  FileText,
  Hammer,
  Play,
  ShieldCheck,
  Smartphone,
  Sparkles,
  Wand2,
  XCircle,
  FolderOutput,
} from 'lucide-react';
import type {
  Blueprint,
  BuildResult,
  FieldSpec,
  HealthReport,
  MediaType,
  SiteDetectionReport,
  TargetFormat,
} from '../types/blueprint';

export type WizardStep = 1 | 2 | 3 | 4 | 5;

interface EasyWizardProps {
  blueprint: Blueprint;
  onChange: (bp: Blueprint) => void;
  step: WizardStep;
  onStepChange: (s: WizardStep) => void;
  pickerField: string | null;
  onStartPick: (fieldKey: string) => void;
  onOpenUrlInBrowser: (url: string) => void;
  onAutoDetect?: () => void;
  isDetecting?: boolean;
  detectionReport?: SiteDetectionReport | null;
  onApplyDetection?: (report: SiteDetectionReport) => void;
  onTestStage: (stage: 'popular' | 'latest' | 'search' | 'details' | 'entries' | 'content', target?: string) => void;
  onRunHealthCheck: () => void;
  healthReport: HealthReport | null;
  isTesting: boolean;
  onBuild: () => void;
  isBuilding: boolean;
  onExportSource?: () => void;
  isExporting?: boolean;
  buildResult: BuildResult | null;
  onAdbInstall: () => void;
}

const STEP_LABELS: Array<{ id: WizardStep; label: string; tip: string }> = [
  { id: 1, label: 'Site', tip: 'Paste any site URL, click Open to pass login/Cloudflare if needed, and use Auto-Detect to scan its layout.' },
  { id: 2, label: 'Feeds', tip: 'Click Pick and tap ONE card on the site. Studio learns the pattern for the whole Popular, Latest, and Search catalog.' },
  { id: 3, label: 'Details', tip: 'Open any single title page in the browser, then Pick its Title, Cover, and Synopsis.' },
  { id: 4, label: 'Ep / Ch', tip: 'Scroll to the episode or chapter list on that title page and click Pick on one episode/chapter link.' },
  { id: 5, label: 'Media & Build', tip: 'Run Full Check to verify everything end-to-end, then Build & Sign your APK or export its full source.' },
];

export function EasyWizard({
  blueprint,
  onChange,
  step,
  onStepChange,
  pickerField,
  onStartPick,
  onOpenUrlInBrowser,
  onAutoDetect,
  isDetecting,
  detectionReport,
  onApplyDetection,
  onTestStage,
  onRunHealthCheck,
  healthReport,
  isTesting,
  onBuild,
  isBuilding,
  onExportSource,
  isExporting,
  buildResult,
  onAdbInstall,
}: EasyWizardProps) {
  const [testTargetUrl, setTestTargetUrl] = useState('');
  const [testQuery, setTestQuery] = useState('one');

  const updateMeta = (patch: Partial<Blueprint['meta']>) =>
    onChange({ ...blueprint, meta: { ...blueprint.meta, ...patch } });

  const switchMediaType = (mediaType: MediaType) => {
    const defaultFormats: TargetFormat[] =
      mediaType === 'anime'
        ? ['aniyomi_apk']
        : mediaType === 'manga'
        ? ['mihon_apk', 'aniyomi_apk']
        : ['ln_reader_js', 'tsundoku_novel_apk'];
    const kind = mediaType === 'anime' ? 'episodes' : 'chapters';
    onChange({
      ...blueprint,
      meta: { ...blueprint.meta, mediaType, targetFormats: defaultFormats },
      entries: { ...blueprint.entries, kind },
    });
  };

  const toggleTargetFormat = (fmt: TargetFormat) => {
    const cur = blueprint.meta.targetFormats;
    const next = cur.includes(fmt) ? cur.filter((f) => f !== fmt) : [...cur, fmt];
    if (next.length > 0) updateMeta({ targetFormats: next });
  };

  const renderPickBtn = (fieldKey: string) => {
    const active = pickerField === fieldKey;
    return (
      <button
        type="button"
        onClick={() => onStartPick(fieldKey)}
        title="Click an element in the right-hand WebView2 browser to auto-fill"
        className={`shrink-0 flex items-center gap-1 rounded-md border px-2 py-1 text-[10px] font-medium transition-colors ${
          active
            ? 'border-cyan-400 bg-cyan-500/20 text-cyan-200 animate-pulse'
            : 'border-white/10 bg-white/[0.04] text-slate-300 hover:border-indigo-400/50 hover:text-indigo-200'
        }`}
      >
        <Crosshair className="h-3 w-3" />
        Pick
      </button>
    );
  };

  const renderFieldInput = (
    label: string,
    fieldKey: string,
    spec: FieldSpec | undefined,
    onUpdate: (next: FieldSpec) => void,
    placeholder = 'CSS selector or $.jsonPath',
  ) => {
    const value = spec?.jsonPath ?? spec?.selector ?? '';
    const isJson = Boolean(spec?.jsonPath && !spec?.selector);
    return (
      <div className="space-y-1">
        <div className="flex items-center justify-between">
          <label className="text-[11px] font-medium text-slate-300">{label}</label>
          {spec?.attr && (
            <span className="text-[10px] studio-mono text-slate-500">attr: {spec.attr}</span>
          )}
        </div>
        <div className="flex items-center gap-1.5">
          <input
            value={value}
            onChange={(e) => {
              const v = e.target.value;
              if (v.trim().startsWith('$') || isJson) {
                onUpdate({ ...(spec || {}), jsonPath: v, selector: undefined });
              } else {
                onUpdate({ ...(spec || {}), selector: v, jsonPath: undefined });
              }
            }}
            placeholder={placeholder}
            className="studio-input studio-mono"
          />
          {renderPickBtn(fieldKey)}
        </div>
      </div>
    );
  };

  return (
    <div className="flex h-full flex-col">
      {/* Stepper Header */}
      <div className="flex items-center gap-1 border-b border-white/10 bg-[#0C0F16] px-3 py-2 overflow-x-auto">
        {STEP_LABELS.map((s, idx) => {
          const active = step === s.id;
          const done = step > s.id;
          return (
            <div key={s.id} className="flex items-center gap-1 shrink-0">
              <button
                onClick={() => onStepChange(s.id)}
                className={`flex items-center gap-1.5 rounded-lg px-2 py-1 text-[11px] font-medium transition-all ${
                  active
                    ? 'bg-indigo-500/20 text-indigo-200 border border-indigo-400/30'
                    : done
                    ? 'text-emerald-300 hover:bg-white/5'
                    : 'text-slate-400 hover:bg-white/5 hover:text-slate-200'
                }`}
              >
                <span
                  className={`flex h-4 w-4 items-center justify-center rounded-full text-[10px] ${
                    active
                      ? 'bg-indigo-500 text-white'
                      : done
                      ? 'bg-emerald-500/20 text-emerald-300'
                      : 'bg-white/10 text-slate-400'
                  }`}
                >
                  {s.id}
                </span>
                {s.label}
              </button>
              {idx < STEP_LABELS.length - 1 && (
                <ChevronRight className="h-3 w-3 text-slate-600" />
              )}
            </div>
          );
        })}
      </div>

      {/* Scrollable Step Body */}
      <div className="flex-1 overflow-y-auto p-4 space-y-4">
        <div className="rounded-xl border border-indigo-400/20 bg-indigo-500/[0.06] px-3 py-2 text-[11px] text-indigo-100/90 leading-relaxed">
          {STEP_LABELS.find((s) => s.id === step)?.tip}
        </div>

        {step === 1 && (
          <div className="space-y-4">
            <div className="studio-card p-3.5 space-y-3">
              <div className="flex items-center justify-between">
                <div className="text-xs font-semibold text-slate-100">1. Target Website</div>
                {onAutoDetect && (
                  <button
                    onClick={onAutoDetect}
                    disabled={isDetecting}
                    title="Scan this site for HTML card grids, search forms, pagination, or Next.js/WordPress structure"
                    className="flex items-center gap-1 rounded-md border border-cyan-400/30 bg-cyan-500/15 px-2 py-0.5 text-[11px] font-medium text-cyan-200 hover:bg-cyan-500/25 disabled:opacity-50"
                  >
                    <Wand2 className="h-3 w-3" />
                    {isDetecting ? 'Scanning...' : 'Auto-Detect'}
                  </button>
                )}
              </div>
              <div className="flex gap-1.5">
                <input
                  value={blueprint.meta.baseUrl}
                  onChange={(e) => {
                    const baseUrl = e.target.value;
                    onChange({
                      ...blueprint,
                      meta: { ...blueprint.meta, baseUrl },
                      http: {
                        ...blueprint.http,
                        defaultHeaders: { ...blueprint.http.defaultHeaders, Referer: `${baseUrl.replace(/\/$/, '')}/` },
                      },
                    });
                  }}
                  placeholder="https://example.com"
                  className="studio-input studio-mono"
                />
                <button
                  onClick={() => onOpenUrlInBrowser(blueprint.meta.baseUrl)}
                  className="shrink-0 flex items-center gap-1 rounded-lg bg-indigo-500/20 border border-indigo-400/30 px-2.5 py-1.5 text-xs font-medium text-indigo-200 hover:bg-indigo-500/30"
                >
                  <ExternalLink className="h-3.5 w-3.5" />
                  Open
                </button>
              </div>
              <p className="text-[11px] text-slate-400 leading-relaxed">
                If the site shows a Cloudflare check or login screen, complete it directly inside
                the WebView2 browser on the right, then click <strong>Sync</strong>.
              </p>

              {detectionReport && (
                <div className="rounded-lg border border-cyan-500/25 bg-[#090B10] p-2.5 space-y-2 text-[11px]">
                  <div className="flex items-center justify-between gap-2">
                    <span className="font-semibold text-cyan-200 truncate">
                      {detectionReport.siteTitle}
                    </span>
                    <span className="shrink-0 rounded bg-cyan-500/15 px-1.5 py-0.5 text-[10px] text-cyan-300">
                      {detectionReport.architecture}
                    </span>
                  </div>
                  <ul className="space-y-0.5 text-slate-400">
                    {detectionReport.hints.map((h, i) => (
                      <li key={i}>• {h}</li>
                    ))}
                  </ul>
                  {onApplyDetection && !detectionReport.challengeDetected && (
                    <button
                      onClick={() => onApplyDetection(detectionReport)}
                      className="w-full rounded-md bg-cyan-500/20 border border-cyan-400/30 py-1 text-[11px] font-medium text-cyan-100 hover:bg-cyan-500/30"
                    >
                      Apply Detected Layout ({detectionReport.matchedCardsCount} cards)
                    </button>
                  )}
                </div>
              )}
            </div>

            <div className="studio-card p-3.5 space-y-3">
              <div className="text-xs font-semibold text-slate-100">2. Content Type & Output</div>
              <div className="grid grid-cols-3 gap-2">
                {(
                  [
                    { id: 'anime', label: 'Anime', icon: Film, activeCls: 'border-indigo-400/60 bg-indigo-500/15 text-indigo-200' },
                    { id: 'manga', label: 'Manga', icon: BookOpen, activeCls: 'border-emerald-400/60 bg-emerald-500/15 text-emerald-200' },
                    { id: 'novel', label: 'Novel', icon: FileText, activeCls: 'border-amber-400/60 bg-amber-500/15 text-amber-200' },
                  ] as const
                ).map((m) => {
                  const Icon = m.icon;
                  const active = blueprint.meta.mediaType === m.id;
                  return (
                    <button
                      key={m.id}
                      onClick={() => switchMediaType(m.id)}
                      className={`flex flex-col items-center gap-1.5 rounded-xl border p-2.5 text-xs font-medium transition-all ${
                        active
                          ? m.activeCls
                          : 'border-white/10 bg-white/[0.02] text-slate-400 hover:bg-white/[0.05]'
                      }`}
                    >
                      <Icon className="h-4 w-4" />
                      {m.label}
                    </button>
                  );
                })}
              </div>

              <div className="flex flex-wrap gap-1.5 pt-1">
                {blueprint.meta.mediaType === 'anime' && (
                  <button
                    onClick={() => toggleTargetFormat('aniyomi_apk')}
                    className={`rounded-md border px-2.5 py-1 text-[11px] ${
                      blueprint.meta.targetFormats.includes('aniyomi_apk')
                        ? 'border-indigo-400/50 bg-indigo-500/20 text-indigo-200'
                        : 'border-white/10 text-slate-400'
                    }`}
                  >
                    Aniyomi APK
                  </button>
                )}
                {blueprint.meta.mediaType === 'manga' && (
                  <>
                    <button
                      onClick={() => toggleTargetFormat('mihon_apk')}
                      className={`rounded-md border px-2.5 py-1 text-[11px] ${
                        blueprint.meta.targetFormats.includes('mihon_apk')
                          ? 'border-emerald-400/50 bg-emerald-500/20 text-emerald-200'
                          : 'border-white/10 text-slate-400'
                      }`}
                    >
                      Mihon / Aniyomi APK
                    </button>
                  </>
                )}
                {blueprint.meta.mediaType === 'novel' && (
                  <>
                    <button
                      onClick={() => toggleTargetFormat('ln_reader_js')}
                      className={`rounded-md border px-2.5 py-1 text-[11px] ${
                        blueprint.meta.targetFormats.includes('ln_reader_js')
                          ? 'border-amber-400/50 bg-amber-500/20 text-amber-200'
                          : 'border-white/10 text-slate-400'
                      }`}
                    >
                      LNReader / Tadami .js
                    </button>
                    <button
                      onClick={() => toggleTargetFormat('tsundoku_novel_apk')}
                      className={`rounded-md border px-2.5 py-1 text-[11px] ${
                        blueprint.meta.targetFormats.includes('tsundoku_novel_apk')
                          ? 'border-amber-400/50 bg-amber-500/20 text-amber-200'
                          : 'border-white/10 text-slate-400'
                      }`}
                    >
                      Tsundoku Novel APK
                    </button>
                  </>
                )}
              </div>
            </div>

            <div className="studio-card p-3.5 space-y-2.5">
              <div className="text-xs font-semibold text-slate-100">3. Extension Metadata</div>
              <div className="grid grid-cols-2 gap-2">
                <div>
                  <label className="text-[11px] text-slate-400">Name</label>
                  <input
                    value={blueprint.meta.name}
                    onChange={(e) => updateMeta({ name: e.target.value })}
                    className="studio-input mt-1"
                  />
                </div>
                <div>
                  <label className="text-[11px] text-slate-400">Language</label>
                  <input
                    value={blueprint.meta.lang}
                    onChange={(e) => updateMeta({ lang: e.target.value })}
                    className="studio-input mt-1 studio-mono"
                  />
                </div>
              </div>
              <div>
                <label className="text-[11px] text-slate-400">Package ID</label>
                <input
                  value={blueprint.meta.id}
                  onChange={(e) => updateMeta({ id: e.target.value })}
                  className="studio-input mt-1 studio-mono"
                />
              </div>
              <div className="flex items-center justify-between pt-1">
                <label className="flex items-center gap-2 text-xs text-slate-300 cursor-pointer">
                  <input
                    type="checkbox"
                    checked={blueprint.meta.nsfw}
                    onChange={(e) => updateMeta({ nsfw: e.target.checked })}
                    className="rounded border-white/20 bg-black/40 accent-indigo-500"
                  />
                  NSFW (18+) Source
                </label>
                <div className="flex items-center gap-1.5 text-[11px] text-slate-400">
                  <span>Ver:</span>
                  <input
                    type="number"
                    min={1}
                    value={blueprint.meta.versionCode}
                    onChange={(e) => updateMeta({ versionCode: Math.max(1, Number(e.target.value) || 1) })}
                    className="w-16 rounded border border-white/10 bg-[#0B0E15] px-2 py-0.5 text-xs text-slate-200"
                  />
                </div>
              </div>
            </div>
          </div>
        )}

        {step === 2 && blueprint.feeds.popular && (
          <div className="space-y-4">
            <div className="studio-card p-3.5 space-y-3">
              <div className="flex items-center justify-between">
                <div className="text-xs font-semibold text-slate-100">Popular Feed</div>
                <button
                  onClick={() => onTestStage('popular')}
                  disabled={isTesting}
                  className="flex items-center gap-1 rounded-md bg-indigo-500/20 px-2.5 py-1 text-[11px] font-medium text-indigo-200 hover:bg-indigo-500/30"
                >
                  <Play className="h-3 w-3" />
                  Test Popular
                </button>
              </div>
              {(() => {
                const pop = blueprint.feeds.popular!;
                const req = pop.pipeline.find((p) => p.type === 'http_request');
                const htmlExt = pop.pipeline.find((p) => p.type === 'extract_html');
                return (
                  <div className="space-y-2.5">
                    {req && req.type === 'http_request' && (
                      <div className="grid grid-cols-[84px_1fr] gap-1.5">
                        <select
                          value={req.method}
                          onChange={(e) => {
                            const nextPipe = pop.pipeline.map((p) =>
                              p === req ? { ...req, method: e.target.value as 'GET' | 'POST' } : p,
                            );
                            onChange({
                              ...blueprint,
                              feeds: { ...blueprint.feeds, popular: { ...pop, pipeline: nextPipe } },
                            });
                          }}
                          className="studio-input studio-mono"
                        >
                          <option value="GET">GET</option>
                          <option value="POST">POST</option>
                        </select>
                        <input
                          value={req.url}
                          onChange={(e) => {
                            const nextPipe = pop.pipeline.map((p) =>
                              p === req ? { ...req, url: e.target.value } : p,
                            );
                            onChange({
                              ...blueprint,
                              feeds: { ...blueprint.feeds, popular: { ...pop, pipeline: nextPipe } },
                            });
                          }}
                          className="studio-input studio-mono"
                        />
                      </div>
                    )}
                    {htmlExt && htmlExt.type === 'extract_html' && (
                      <div className="space-y-1">
                        <label className="text-[11px] font-medium text-slate-300">Card Container Selector</label>
                        <div className="flex gap-1.5">
                          <input
                            value={htmlExt.itemSelector || ''}
                            onChange={(e) => {
                              const nextPipe = pop.pipeline.map((p) =>
                                p === htmlExt ? { ...htmlExt, itemSelector: e.target.value } : p,
                              );
                              onChange({
                                ...blueprint,
                                feeds: { ...blueprint.feeds, popular: { ...pop, pipeline: nextPipe } },
                              });
                            }}
                            className="studio-input studio-mono"
                          />
                          {renderPickBtn('feeds.popular.card')}
                        </div>
                      </div>
                    )}
                    {renderFieldInput('Card Title', 'feeds.popular.title', pop.fields.title, (f) =>
                      onChange({
                        ...blueprint,
                        feeds: { ...blueprint.feeds, popular: { ...pop, fields: { ...pop.fields, title: f } } },
                      }),
                    )}
                    {renderFieldInput('Card Link URL', 'feeds.popular.url', pop.fields.url, (f) =>
                      onChange({
                        ...blueprint,
                        feeds: { ...blueprint.feeds, popular: { ...pop, fields: { ...pop.fields, url: f } } },
                      }),
                    )}
                    {renderFieldInput('Cover Image', 'feeds.popular.cover', pop.fields.cover, (f) =>
                      onChange({
                        ...blueprint,
                        feeds: { ...blueprint.feeds, popular: { ...pop, fields: { ...pop.fields, cover: f } } },
                      }),
                    )}
                  </div>
                );
              })()}
            </div>

            {blueprint.feeds.search && (
              <div className="studio-card p-3.5 space-y-2.5">
                <div className="flex items-center justify-between">
                  <div className="text-xs font-semibold text-slate-100">Search Feed</div>
                  <div className="flex items-center gap-1.5">
                    <input
                      value={testQuery}
                      onChange={(e) => setTestQuery(e.target.value)}
                      className="w-24 rounded border border-white/10 bg-[#090B10] px-2 py-0.5 text-[11px] text-slate-200"
                    />
                    <button
                      onClick={() => onTestStage('search', testQuery)}
                      disabled={isTesting}
                      className="flex items-center gap-1 rounded-md bg-indigo-500/20 px-2.5 py-1 text-[11px] font-medium text-indigo-200 hover:bg-indigo-500/30"
                    >
                      <Play className="h-3 w-3" />
                      Test Search
                    </button>
                  </div>
                </div>
                <p className="text-[11px] text-slate-400">
                  Uses <code className="studio-mono text-slate-300">{'{{query}}'}</code> /{' '}
                  <code className="studio-mono text-slate-300">{'{{urlEncodedQuery}}'}</code>. Switch
                  to <strong>Power Pipeline</strong> for POST JSON or GraphQL search bodies.
                </p>
              </div>
            )}
          </div>
        )}

        {step === 3 && (
          <div className="studio-card p-3.5 space-y-3">
            <div className="flex items-center justify-between">
              <div className="text-xs font-semibold text-slate-100">Details & Synopsis</div>
              <button
                onClick={() => onTestStage('details', testTargetUrl || undefined)}
                disabled={isTesting}
                className="flex items-center gap-1 rounded-md bg-indigo-500/20 px-2.5 py-1 text-[11px] font-medium text-indigo-200 hover:bg-indigo-500/30"
              >
                <Play className="h-3 w-3" />
                Test Details
              </button>
            </div>
            <input
              value={testTargetUrl}
              onChange={(e) => setTestTargetUrl(e.target.value)}
              placeholder="Sample series URL (or click any card in Live Preview)"
              className="studio-input studio-mono"
            />
            {renderFieldInput('Title', 'details.title', blueprint.details.fields.title, (f) =>
              onChange({ ...blueprint, details: { ...blueprint.details, fields: { ...blueprint.details.fields, title: f } } }),
            )}
            {renderFieldInput('Cover Image', 'details.cover', blueprint.details.fields.cover, (f) =>
              onChange({ ...blueprint, details: { ...blueprint.details, fields: { ...blueprint.details.fields, cover: f } } }),
            )}
            {renderFieldInput('Synopsis / Description', 'details.synopsis', blueprint.details.fields.synopsis, (f) =>
              onChange({ ...blueprint, details: { ...blueprint.details, fields: { ...blueprint.details.fields, synopsis: f } } }),
            )}
            {renderFieldInput('Genres (multi-match)', 'details.genres', blueprint.details.fields.genres, (f) =>
              onChange({
                ...blueprint,
                details: { ...blueprint.details, fields: { ...blueprint.details.fields, genres: { ...f, all: true } } },
              }),
            )}
            <div className="grid grid-cols-2 gap-2">
              {renderFieldInput('Status', 'details.status', blueprint.details.fields.status, (f) =>
                onChange({ ...blueprint, details: { ...blueprint.details, fields: { ...blueprint.details.fields, status: f } } }),
              )}
              {renderFieldInput('Author / Studio', 'details.author', blueprint.details.fields.author, (f) =>
                onChange({ ...blueprint, details: { ...blueprint.details, fields: { ...blueprint.details.fields, author: f } } }),
              )}
            </div>
          </div>
        )}

        {step === 4 && (
          <div className="studio-card p-3.5 space-y-3">
            <div className="flex items-center justify-between">
              <div className="text-xs font-semibold text-slate-100">
                {blueprint.entries.kind === 'episodes' ? 'Episodes List' : 'Chapters List'}
              </div>
              <button
                onClick={() => onTestStage('entries', testTargetUrl || undefined)}
                disabled={isTesting}
                className="flex items-center gap-1 rounded-md bg-indigo-500/20 px-2.5 py-1 text-[11px] font-medium text-indigo-200 hover:bg-indigo-500/30"
              >
                <Play className="h-3 w-3" />
                Test List
              </button>
            </div>

            {(() => {
              const htmlExt = blueprint.entries.pipeline.find((p) => p.type === 'extract_html');
              if (!htmlExt || htmlExt.type !== 'extract_html') return null;
              return (
                <div className="space-y-1">
                  <label className="text-[11px] font-medium text-slate-300">Row Container Selector</label>
                  <div className="flex gap-1.5">
                    <input
                      value={htmlExt.itemSelector || ''}
                      onChange={(e) => {
                        const nextPipe = blueprint.entries.pipeline.map((p) =>
                          p === htmlExt ? { ...htmlExt, itemSelector: e.target.value } : p,
                        );
                        onChange({ ...blueprint, entries: { ...blueprint.entries, pipeline: nextPipe } });
                      }}
                      className="studio-input studio-mono"
                    />
                    {renderPickBtn('entries.item')}
                  </div>
                </div>
              );
            })()}

            {renderFieldInput('Name', 'entries.name', blueprint.entries.fields.name, (f) =>
              onChange({ ...blueprint, entries: { ...blueprint.entries, fields: { ...blueprint.entries.fields, name: f } } }),
            )}
            {renderFieldInput('Link URL (same or external site)', 'entries.url', blueprint.entries.fields.url, (f) =>
              onChange({ ...blueprint, entries: { ...blueprint.entries, fields: { ...blueprint.entries.fields, url: f } } }),
            )}
            <div className="grid grid-cols-2 gap-2">
              {renderFieldInput('Number', 'entries.number', blueprint.entries.fields.number, (f) =>
                onChange({ ...blueprint, entries: { ...blueprint.entries, fields: { ...blueprint.entries.fields, number: f } } }),
              )}
              {renderFieldInput('Date / Scanlator', 'entries.date', blueprint.entries.fields.date, (f) =>
                onChange({ ...blueprint, entries: { ...blueprint.entries, fields: { ...blueprint.entries.fields, date: f } } }),
              )}
            </div>
            <label className="flex items-center gap-2 text-xs text-slate-300 cursor-pointer pt-1">
              <input
                type="checkbox"
                checked={blueprint.entries.reverseOrder}
                onChange={(e) => onChange({ ...blueprint, entries: { ...blueprint.entries, reverseOrder: e.target.checked } })}
                className="rounded border-white/20 bg-black/40 accent-indigo-500"
              />
              Reverse list order (if site lists newest episode/chapter first)
            </label>
          </div>
        )}

        {step === 5 && (
          <div className="space-y-4">
            {/* Media-specific config */}
            {blueprint.meta.mediaType === 'anime' && blueprint.content.anime && (
              <div className="studio-card p-3.5 space-y-3">
                <div className="flex items-center justify-between">
                  <div className="text-xs font-semibold text-slate-100">
                    Servers, External Embeds & Subtitles
                  </div>
                  <button
                    onClick={() => onTestStage('content', testTargetUrl || undefined)}
                    disabled={isTesting}
                    className="flex items-center gap-1 rounded-md bg-indigo-500/20 px-2.5 py-1 text-[11px] font-medium text-indigo-200 hover:bg-indigo-500/30"
                  >
                    <Play className="h-3 w-3" />
                    Test Video
                  </button>
                </div>

                {(() => {
                  const a = blueprint.content.anime!;
                  const srvHtml = a.serverPipeline.find((p) => p.type === 'extract_html');
                  return (
                    <div className="space-y-2.5">
                      {srvHtml && srvHtml.type === 'extract_html' && (
                        <div className="space-y-1">
                          <label className="text-[11px] font-medium text-slate-300">
                            Server Button Selector (can link to external player sites)
                          </label>
                          <div className="flex gap-1.5">
                            <input
                              value={srvHtml.itemSelector || ''}
                              onChange={(e) => {
                                const next = a.serverPipeline.map((p) =>
                                  p === srvHtml ? { ...srvHtml, itemSelector: e.target.value } : p,
                                );
                                onChange({
                                  ...blueprint,
                                  content: { ...blueprint.content, anime: { ...a, serverPipeline: next } },
                                });
                              }}
                              className="studio-input studio-mono"
                            />
                            {renderPickBtn('anime.server')}
                          </div>
                        </div>
                      )}
                      {a.serverFields && (
                        <>
                          {renderFieldInput('Server Name', 'anime.serverName', a.serverFields.name, (f) =>
                            onChange({
                              ...blueprint,
                              content: {
                                ...blueprint.content,
                                anime: { ...a, serverFields: { ...a.serverFields!, name: f } },
                              },
                            }),
                          )}
                          {renderFieldInput('Server / Embed URL attr', 'anime.serverUrl', a.serverFields.url, (f) =>
                            onChange({
                              ...blueprint,
                              content: {
                                ...blueprint.content,
                                anime: { ...a, serverFields: { ...a.serverFields!, url: f } },
                              },
                            }),
                          )}
                        </>
                      )}
                      <label className="flex items-center gap-2 text-xs text-slate-300 cursor-pointer">
                        <input
                          type="checkbox"
                          checked={a.useHostPresets}
                          onChange={(e) =>
                            onChange({
                              ...blueprint,
                              content: { ...blueprint.content, anime: { ...a, useHostPresets: e.target.checked } },
                            })
                          }
                          className="accent-indigo-500"
                        />
                        Auto-resolve external embeds (.m3u8 / .mp4 / .mpd) via Host Resolver
                      </label>
                    </div>
                  );
                })()}
              </div>
            )}

            {blueprint.meta.mediaType === 'manga' && blueprint.content.manga && (
              <div className="studio-card p-3.5 space-y-2.5">
                <div className="flex items-center justify-between">
                  <div className="text-xs font-semibold text-slate-100">Reader Pages</div>
                  <button
                    onClick={() => onTestStage('content', testTargetUrl || undefined)}
                    disabled={isTesting}
                    className="flex items-center gap-1 rounded-md bg-emerald-500/20 px-2.5 py-1 text-[11px] font-medium text-emerald-200"
                  >
                    <Play className="h-3 w-3" />
                    Test Pages
                  </button>
                </div>
                {renderFieldInput('Page Image Selector', 'manga.page', blueprint.content.manga.imageUrl, (f) =>
                  onChange({
                    ...blueprint,
                    content: { ...blueprint.content, manga: { ...blueprint.content.manga!, imageUrl: f } },
                  }),
                )}
              </div>
            )}

            {blueprint.meta.mediaType === 'novel' && blueprint.content.novel && (
              <div className="studio-card p-3.5 space-y-2.5">
                <div className="flex items-center justify-between">
                  <div className="text-xs font-semibold text-slate-100">
                    Novel Chapter Content (Same or External Reader Site)
                  </div>
                  <button
                    onClick={() => onTestStage('content', testTargetUrl || undefined)}
                    disabled={isTesting}
                    className="flex items-center gap-1 rounded-md bg-amber-500/20 px-2.5 py-1 text-[11px] font-medium text-amber-200"
                  >
                    <Play className="h-3 w-3" />
                    Test Chapter
                  </button>
                </div>
                <div className="flex gap-1.5">
                  <input
                    value={blueprint.content.novel.contentSelector}
                    onChange={(e) =>
                      onChange({
                        ...blueprint,
                        content: {
                          ...blueprint.content,
                          novel: { ...blueprint.content.novel!, contentSelector: e.target.value },
                        },
                      })
                    }
                    placeholder="#chapter-content"
                    className="studio-input studio-mono"
                  />
                  {renderPickBtn('novel.content')}
                </div>
                <div>
                  <label className="text-[11px] text-slate-400">Strip Unwanted Selectors (comma separated)</label>
                  <input
                    value={blueprint.content.novel.removeSelectors.join(', ')}
                    onChange={(e) =>
                      onChange({
                        ...blueprint,
                        content: {
                          ...blueprint.content,
                          novel: {
                            ...blueprint.content.novel!,
                            removeSelectors: e.target.value.split(',').map((s) => s.trim()).filter(Boolean),
                          },
                        },
                      })
                    }
                    className="studio-input studio-mono mt-1"
                  />
                </div>
              </div>
            )}

            {/* Full Health Check & Build */}
            <div className="studio-card p-3.5 space-y-3">
              <div className="flex items-center justify-between">
                <div className="flex items-center gap-1.5 text-xs font-semibold text-slate-100">
                  <ShieldCheck className="h-4 w-4 text-emerald-400" />
                  Verification & Build
                </div>
                <button
                  onClick={onRunHealthCheck}
                  disabled={isTesting}
                  className="flex items-center gap-1 rounded-lg border border-white/10 bg-white/5 px-2.5 py-1 text-[11px] font-medium text-slate-200 hover:bg-white/10"
                >
                  <Sparkles className="h-3 w-3 text-cyan-300" />
                  {isTesting ? 'Testing...' : 'Run Full Check'}
                </button>
              </div>

              {healthReport && (
                <div className="space-y-1.5 rounded-xl border border-white/10 bg-[#090B10] p-2.5">
                  {healthReport.steps.map((st) => (
                    <div key={st.step} className="flex items-start justify-between gap-2 text-[11px]">
                      <div className="flex items-start gap-1.5 min-w-0">
                        {st.ok ? (
                          <CheckCircle2 className="mt-0.5 h-3.5 w-3.5 shrink-0 text-emerald-400" />
                        ) : (
                          <XCircle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-rose-400" />
                        )}
                        <div className="min-w-0">
                          <span className="font-medium text-slate-200 studio-mono">{st.step}</span>
                          <span className="ml-2 text-slate-400">{st.error || st.summary}</span>
                          {st.warnings.map((w, i) => (
                            <div key={i} className="flex items-center gap-1 text-amber-300">
                              <AlertTriangle className="h-3 w-3" />
                              {w}
                            </div>
                          ))}
                        </div>
                      </div>
                      <span className="shrink-0 text-[10px] text-slate-500 studio-mono">
                        {st.durationMs}ms
                      </span>
                    </div>
                  ))}
                </div>
              )}

              <div className="flex flex-wrap gap-2">
                <button
                  onClick={onBuild}
                  disabled={isBuilding}
                  className="flex-1 min-w-[160px] flex items-center justify-center gap-1.5 rounded-xl bg-gradient-to-r from-indigo-500 to-cyan-500 py-2 text-xs font-semibold text-slate-950 hover:brightness-110 disabled:opacity-50"
                >
                  <Hammer className="h-3.5 w-3.5" />
                  {isBuilding ? 'Building Extension...' : 'Build & Sign Extension'}
                </button>
                {onExportSource && (
                  <button
                    onClick={onExportSource}
                    disabled={isExporting}
                    title="Export generated Kotlin/Gradle Android project or LNReader JS plugin folder"
                    className="flex items-center gap-1.5 rounded-xl border border-indigo-400/35 bg-indigo-500/15 px-3 py-2 text-xs font-medium text-indigo-200 hover:bg-indigo-500/25 disabled:opacity-50"
                  >
                    <FolderOutput className="h-3.5 w-3.5" />
                    {isExporting ? 'Exporting...' : 'Export Source'}
                  </button>
                )}
                {buildResult && buildResult.artifactPath.endsWith('.apk') && (
                  <button
                    onClick={onAdbInstall}
                    title="Install directly onto connected Android phone over ADB"
                    className="flex items-center gap-1.5 rounded-xl border border-emerald-500/40 bg-emerald-500/15 px-3 py-2 text-xs font-medium text-emerald-200 hover:bg-emerald-500/25"
                  >
                    <Smartphone className="h-3.5 w-3.5" />
                    Push ADB
                  </button>
                )}
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
