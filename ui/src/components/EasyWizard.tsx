import { useState } from 'react';
import {
  AlertCircle,
  AlertTriangle,
  BookOpen,
  CheckCircle2,
  ChevronLeft,
  ChevronRight,
  Crosshair,
  ExternalLink,
  FileText,
  Film,
  FolderOutput,
  Hammer,
  Loader2,
  Play,
  ShieldCheck,
  Smartphone,
  Sparkles,
  Wand2,
  XCircle,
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
  detectError?: string | null;
  detectionReport?: SiteDetectionReport | null;
  onApplyDetection?: (report: SiteDetectionReport) => void;
  onAutoFillStage?: (stage: 'details' | 'entries' | 'content', targetUrl?: string) => void;
  autoFillingStage?: 'details' | 'entries' | 'content' | null;
  testTargetUrl?: string;
  onTestTargetUrlChange?: (url: string) => void;
  onTestStage: (
    stage: 'popular' | 'latest' | 'search' | 'details' | 'entries' | 'content',
    target?: string,
  ) => void;
  stageError?: string | null;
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
  {
    id: 1,
    label: '1. Site',
    tip: 'Paste a website URL, click Open to browse it on the right, or click Auto-Detect.',
  },
  {
    id: 2,
    label: '2. List',
    tip: 'Click Pick and tap one title card on the site. XStudio learns the pattern for the whole site.',
  },
  {
    id: 3,
    label: '3. Info',
    tip: 'Open a title page in the browser and click Auto-Fill from Page or Pick its Title, Cover, and Synopsis.',
  },
  {
    id: 4,
    label: '4. Ep/Ch',
    tip: 'On that title page, click Auto-Fill from Page or Pick one episode or chapter link.',
  },
  {
    id: 5,
    label: '5. Build',
    tip: 'Auto-Fill or Pick video/reader content, run Check, then Build & Sign or Export Source.',
  },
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
  detectError,
  detectionReport,
  onApplyDetection,
  onAutoFillStage,
  autoFillingStage,
  testTargetUrl: controlledTestUrl,
  onTestTargetUrlChange,
  onTestStage,
  stageError,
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
  const [localTestTargetUrl, setLocalTestTargetUrl] = useState('');
  const [testQuery, setTestQuery] = useState('one');
  const testTargetUrl = controlledTestUrl !== undefined ? controlledTestUrl : localTestTargetUrl;
  const setTestTargetUrl = (v: string) => {
    setLocalTestTargetUrl(v);
    onTestTargetUrlChange?.(v);
  };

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
        title="Click an element in the browser to auto-fill"
        className={`shrink-0 flex items-center gap-1 rounded-md border px-2 py-1 text-[10px] font-medium transition-colors ${
          active
            ? 'border-white bg-white text-[#09090B]'
            : 'border-[#27272A] bg-[#18181B] text-[#D4D4D8] hover:border-[#52525B] hover:text-white'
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
          <label className="text-[11px] font-medium text-[#D4D4D8]">{label}</label>
          {spec?.attr && (
            <span className="text-[10px] studio-mono text-[#71717A]">attr: {spec.attr}</span>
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
    <div className="flex h-full flex-col bg-[#0C0C0E]">
      {/* Stepper Header */}
      <div className="flex items-center gap-1 border-b border-[#27272A] bg-[#0C0C0E] px-2.5 py-2 overflow-x-auto">
        {STEP_LABELS.map((s, idx) => {
          const active = step === s.id;
          return (
            <div key={s.id} className="flex items-center gap-1 shrink-0">
              <button
                onClick={() => onStepChange(s.id)}
                className={`rounded-md px-2 py-1 text-[11px] font-medium transition-colors ${
                  active
                    ? 'bg-white text-[#09090B] font-semibold'
                    : 'text-[#A1A1AA] hover:bg-[#18181B] hover:text-white'
                }`}
              >
                {s.label}
              </button>
              {idx < STEP_LABELS.length - 1 && (
                <ChevronRight className="h-3 w-3 text-[#3F3F46]" />
              )}
            </div>
          );
        })}
      </div>

      {/* Scrollable Step Body */}
      <div className="flex-1 overflow-y-auto p-3.5 space-y-3.5">
        <div className="rounded-md border border-[#27272A] bg-[#141417] px-3 py-2 text-[11px] text-[#A1A1AA] leading-relaxed">
          {STEP_LABELS.find((s) => s.id === step)?.tip}
        </div>

        {stageError && (
          <div className="flex items-start gap-2 rounded-md border border-rose-500/30 bg-rose-950/30 px-3 py-2 text-[11px] text-rose-200">
            <AlertCircle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-rose-400" />
            <span className="whitespace-pre-wrap">{stageError}</span>
          </div>
        )}

        {step === 1 && (
          <div className="space-y-3.5">
            <div className="studio-card p-3.5 space-y-3">
              <div className="text-xs font-semibold text-white">Website URL</div>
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
                        defaultHeaders: {
                          ...blueprint.http.defaultHeaders,
                          Referer: `${baseUrl.replace(/\/$/, '')}/`,
                        },
                      },
                    });
                  }}
                  placeholder="https://example.com"
                  className="studio-input studio-mono"
                />
                <button
                  type="button"
                  onClick={() => onOpenUrlInBrowser(blueprint.meta.baseUrl)}
                  className="shrink-0 flex items-center gap-1 rounded-md border border-[#27272A] bg-[#18181B] px-2.5 py-1.5 text-xs font-medium text-white hover:border-[#52525B]"
                >
                  <ExternalLink className="h-3.5 w-3.5" />
                  Open
                </button>
              </div>

              {onAutoDetect && (
                <button
                  type="button"
                  onClick={onAutoDetect}
                  disabled={isDetecting}
                  className="w-full flex items-center justify-center gap-1.5 rounded-md bg-white py-1.5 text-xs font-semibold text-[#09090B] hover:bg-[#E4E4E7] disabled:opacity-50 transition-colors"
                >
                  {isDetecting ? (
                    <Loader2 className="h-3.5 w-3.5 animate-spin" />
                  ) : (
                    <Wand2 className="h-3.5 w-3.5" />
                  )}
                  {isDetecting ? 'Scanning Website...' : 'Auto-Detect Layout'}
                </button>
              )}

              {detectError && (
                <div className="flex items-start gap-2 rounded-md border border-rose-500/30 bg-rose-950/30 p-2.5 text-[11px] text-rose-200">
                  <AlertCircle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-rose-400" />
                  <span>{detectError}</span>
                </div>
              )}

              {detectionReport && (
                <div className="rounded-md border border-[#27272A] bg-[#09090B] p-2.5 space-y-2 text-[11px]">
                  <div className="flex items-center justify-between gap-2">
                    <span className="font-semibold text-white truncate">
                      {detectionReport.siteTitle}
                    </span>
                    <span className="shrink-0 rounded border border-[#27272A] bg-[#18181B] px-1.5 py-0.5 text-[10px] text-[#D4D4D8]">
                      {detectionReport.architecture}
                    </span>
                  </div>
                  <ul className="space-y-0.5 text-[#A1A1AA]">
                    {detectionReport.hints.map((h, i) => (
                      <li key={i}>• {h}</li>
                    ))}
                  </ul>
                  {onApplyDetection && !detectionReport.challengeDetected && (
                    <button
                      type="button"
                      onClick={() => onApplyDetection(detectionReport)}
                      className="w-full rounded-md bg-white py-1.5 text-[11px] font-semibold text-[#09090B] hover:bg-[#E4E4E7]"
                    >
                      {detectionReport.matchedCardsCount > 0
                        ? `Apply Layout (${detectionReport.matchedCardsCount} cards) & Continue`
                        : detectionReport.scriptItemsPath
                        ? 'Apply Embedded JSON Catalog & Continue'
                        : 'Set Base URL & Continue to Step 2'}
                    </button>
                  )}
                </div>
              )}
            </div>

            <div className="studio-card p-3.5 space-y-3">
              <div className="text-xs font-semibold text-white">Type & Format</div>
              <div className="grid grid-cols-3 gap-2">
                {(
                  [
                    { id: 'anime', label: 'Anime', icon: Film },
                    { id: 'manga', label: 'Manga', icon: BookOpen },
                    { id: 'novel', label: 'Novel', icon: FileText },
                  ] as const
                ).map((m) => {
                  const Icon = m.icon;
                  const active = blueprint.meta.mediaType === m.id;
                  return (
                    <button
                      key={m.id}
                      type="button"
                      onClick={() => switchMediaType(m.id)}
                      className={`flex flex-col items-center gap-1.5 rounded-md border p-2.5 text-xs font-medium transition-colors ${
                        active
                          ? 'border-white bg-[#18181B] text-white'
                          : 'border-[#27272A] bg-[#09090B] text-[#71717A] hover:text-[#D4D4D8]'
                      }`}
                    >
                      <Icon className="h-4 w-4" />
                      {m.label}
                    </button>
                  );
                })}
              </div>

              <div className="flex flex-wrap gap-1.5">
                {blueprint.meta.mediaType === 'anime' && (
                  <button
                    type="button"
                    onClick={() => toggleTargetFormat('aniyomi_apk')}
                    className={`rounded border px-2.5 py-1 text-[11px] ${
                      blueprint.meta.targetFormats.includes('aniyomi_apk')
                        ? 'border-white bg-[#18181B] text-white'
                        : 'border-[#27272A] text-[#71717A]'
                    }`}
                  >
                    Aniyomi / Kuukiyomi APK
                  </button>
                )}
                {blueprint.meta.mediaType === 'manga' && (
                  <button
                    type="button"
                    onClick={() => toggleTargetFormat('mihon_apk')}
                    className={`rounded border px-2.5 py-1 text-[11px] ${
                      blueprint.meta.targetFormats.includes('mihon_apk')
                        ? 'border-white bg-[#18181B] text-white'
                        : 'border-[#27272A] text-[#71717A]'
                    }`}
                  >
                    Mihon / Aniyomi APK
                  </button>
                )}
                {blueprint.meta.mediaType === 'novel' && (
                  <>
                    <button
                      type="button"
                      onClick={() => toggleTargetFormat('ln_reader_js')}
                      className={`rounded border px-2.5 py-1 text-[11px] ${
                        blueprint.meta.targetFormats.includes('ln_reader_js')
                          ? 'border-white bg-[#18181B] text-white'
                          : 'border-[#27272A] text-[#71717A]'
                      }`}
                    >
                      LNReader .js
                    </button>
                    <button
                      type="button"
                      onClick={() => toggleTargetFormat('tsundoku_novel_apk')}
                      className={`rounded border px-2.5 py-1 text-[11px] ${
                        blueprint.meta.targetFormats.includes('tsundoku_novel_apk')
                          ? 'border-white bg-[#18181B] text-white'
                          : 'border-[#27272A] text-[#71717A]'
                      }`}
                    >
                      Tsundoku Novel APK
                    </button>
                  </>
                )}
              </div>
            </div>

            <div className="studio-card p-3.5 space-y-2.5">
              <div className="text-xs font-semibold text-white">Extension Info</div>
              <div className="grid grid-cols-2 gap-2">
                <div>
                  <label className="text-[11px] text-[#71717A]">Name</label>
                  <input
                    value={blueprint.meta.name}
                    onChange={(e) => updateMeta({ name: e.target.value })}
                    className="studio-input mt-1"
                  />
                </div>
                <div>
                  <label className="text-[11px] text-[#71717A]">Language</label>
                  <input
                    value={blueprint.meta.lang}
                    onChange={(e) => updateMeta({ lang: e.target.value })}
                    className="studio-input mt-1 studio-mono"
                  />
                </div>
              </div>
              <div>
                <label className="text-[11px] text-[#71717A]">Package ID</label>
                <input
                  value={blueprint.meta.id}
                  onChange={(e) => updateMeta({ id: e.target.value })}
                  className="studio-input mt-1 studio-mono"
                />
              </div>
              <div className="flex items-center justify-between pt-1">
                <label className="flex items-center gap-2 text-xs text-[#D4D4D8] cursor-pointer">
                  <input
                    type="checkbox"
                    checked={blueprint.meta.nsfw}
                    onChange={(e) => updateMeta({ nsfw: e.target.checked })}
                    className="rounded border-[#27272A] bg-[#09090B] accent-white"
                  />
                  NSFW (18+)
                </label>
                <div className="flex items-center gap-1.5 text-[11px] text-[#71717A]">
                  <span>Ver:</span>
                  <input
                    type="number"
                    min={1}
                    value={blueprint.meta.versionCode}
                    onChange={(e) =>
                      updateMeta({ versionCode: Math.max(1, Number(e.target.value) || 1) })
                    }
                    className="w-16 rounded border border-[#27272A] bg-[#09090B] px-2 py-0.5 text-xs text-white"
                  />
                </div>
              </div>
            </div>
          </div>
        )}

        {step === 2 && blueprint.feeds.popular && (
          <div className="space-y-3.5">
            <div className="studio-card p-3.5 space-y-3">
              <div className="flex items-center justify-between">
                <div className="text-xs font-semibold text-white">Popular Feed</div>
                <button
                  type="button"
                  onClick={() => onTestStage('popular')}
                  disabled={isTesting}
                  className="flex items-center gap-1 rounded-md bg-white px-2.5 py-1 text-[11px] font-semibold text-[#09090B] hover:bg-[#E4E4E7] disabled:opacity-50"
                >
                  {isTesting ? <Loader2 className="h-3 w-3 animate-spin" /> : <Play className="h-3 w-3" />}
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
                      <div className="grid grid-cols-[80px_1fr] gap-1.5">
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
                        <label className="text-[11px] font-medium text-[#D4D4D8]">
                          Card Container
                        </label>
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
                    {renderFieldInput('Title', 'feeds.popular.title', pop.fields.title, (f) =>
                      onChange({
                        ...blueprint,
                        feeds: { ...blueprint.feeds, popular: { ...pop, fields: { ...pop.fields, title: f } } },
                      }),
                    )}
                    {renderFieldInput('Link URL', 'feeds.popular.url', pop.fields.url, (f) =>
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
                  <div className="text-xs font-semibold text-white">Search Feed</div>
                  <div className="flex items-center gap-1.5">
                    <input
                      value={testQuery}
                      onChange={(e) => setTestQuery(e.target.value)}
                      className="w-24 rounded border border-[#27272A] bg-[#09090B] px-2 py-0.5 text-[11px] text-white"
                    />
                    <button
                      type="button"
                      onClick={() => onTestStage('search', testQuery)}
                      disabled={isTesting}
                      className="flex items-center gap-1 rounded-md border border-[#27272A] bg-[#18181B] px-2.5 py-1 text-[11px] font-medium text-white hover:border-[#52525B]"
                    >
                      <Play className="h-3 w-3" />
                      Test Search
                    </button>
                  </div>
                </div>
                {(() => {
                  const s = blueprint.feeds.search!;
                  const req = s.pipeline.find((p) => p.type === 'http_request');
                  return (
                    req &&
                    req.type === 'http_request' && (
                      <input
                        value={req.url}
                        onChange={(e) => {
                          const nextPipe = s.pipeline.map((p) =>
                            p === req ? { ...req, url: e.target.value } : p,
                          );
                          onChange({
                            ...blueprint,
                            feeds: { ...blueprint.feeds, search: { ...s, pipeline: nextPipe } },
                          });
                        }}
                        placeholder="{{baseUrl}}/search?q={{urlEncodedQuery}}"
                        className="studio-input studio-mono"
                      />
                    )
                  );
                })()}
              </div>
            )}
          </div>
        )}

        {step === 3 && (
          <div className="studio-card p-3.5 space-y-3">
            <div className="flex items-center justify-between gap-2">
              <div className="text-xs font-semibold text-white">Details & Synopsis</div>
              <div className="flex items-center gap-1.5">
                {onAutoFillStage && (
                  <button
                    type="button"
                    onClick={() => onAutoFillStage('details', testTargetUrl || undefined)}
                    disabled={autoFillingStage !== null && autoFillingStage !== undefined}
                    title="Auto-detect title, cover, synopsis, and genres from the current series page"
                    className="flex items-center gap-1 rounded-md border border-[#27272A] bg-[#18181B] px-2 py-1 text-[11px] font-medium text-white hover:border-[#52525B] disabled:opacity-50"
                  >
                    {autoFillingStage === 'details' ? (
                      <Loader2 className="h-3 w-3 animate-spin" />
                    ) : (
                      <Wand2 className="h-3 w-3" />
                    )}
                    Auto-Fill
                  </button>
                )}
                <button
                  type="button"
                  onClick={() => onTestStage('details', testTargetUrl || undefined)}
                  disabled={isTesting}
                  className="flex items-center gap-1 rounded-md bg-white px-2.5 py-1 text-[11px] font-semibold text-[#09090B] hover:bg-[#E4E4E7] disabled:opacity-50"
                >
                  <Play className="h-3 w-3" />
                  Test Details
                </button>
              </div>
            </div>
            <input
              value={testTargetUrl}
              onChange={(e) => setTestTargetUrl(e.target.value)}
              placeholder="Sample title URL (auto-fills when browsing a title)"
              className="studio-input studio-mono"
            />
            {renderFieldInput('Title', 'details.title', blueprint.details.fields.title, (f) =>
              onChange({ ...blueprint, details: { ...blueprint.details, fields: { ...blueprint.details.fields, title: f } } }),
            )}
            {renderFieldInput('Cover Image', 'details.cover', blueprint.details.fields.cover, (f) =>
              onChange({ ...blueprint, details: { ...blueprint.details, fields: { ...blueprint.details.fields, cover: f } } }),
            )}
            {renderFieldInput('Synopsis', 'details.synopsis', blueprint.details.fields.synopsis, (f) =>
              onChange({ ...blueprint, details: { ...blueprint.details, fields: { ...blueprint.details.fields, synopsis: f } } }),
            )}
            {renderFieldInput('Genres', 'details.genres', blueprint.details.fields.genres, (f) =>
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
            <div className="flex items-center justify-between gap-2">
              <div className="text-xs font-semibold text-white">
                {blueprint.meta.mediaType === 'anime' ? 'Episodes' : 'Chapters'}
              </div>
              <div className="flex items-center gap-1.5">
                {onAutoFillStage && (
                  <button
                    type="button"
                    onClick={() => onAutoFillStage('entries', testTargetUrl || undefined)}
                    disabled={autoFillingStage !== null && autoFillingStage !== undefined}
                    title="Auto-detect episode/chapter list rows from the current series page"
                    className="flex items-center gap-1 rounded-md border border-[#27272A] bg-[#18181B] px-2 py-1 text-[11px] font-medium text-white hover:border-[#52525B] disabled:opacity-50"
                  >
                    {autoFillingStage === 'entries' ? (
                      <Loader2 className="h-3 w-3 animate-spin" />
                    ) : (
                      <Wand2 className="h-3 w-3" />
                    )}
                    Auto-Fill
                  </button>
                )}
                <button
                  type="button"
                  onClick={() => onTestStage('entries', testTargetUrl || undefined)}
                  disabled={isTesting}
                  className="flex items-center gap-1 rounded-md bg-white px-2.5 py-1 text-[11px] font-semibold text-[#09090B] hover:bg-[#E4E4E7] disabled:opacity-50"
                >
                  <Play className="h-3 w-3" />
                  Test List
                </button>
              </div>
            </div>

            {(() => {
              const htmlExt = blueprint.entries.pipeline.find((p) => p.type === 'extract_html');
              if (!htmlExt || htmlExt.type !== 'extract_html') return null;
              return (
                <div className="space-y-1">
                  <label className="text-[11px] font-medium text-[#D4D4D8]">List Item Row</label>
                  <div className="flex gap-1.5">
                    <input
                      value={htmlExt.itemSelector || ''}
                      onChange={(e) => {
                        const next = blueprint.entries.pipeline.map((p) =>
                          p === htmlExt ? { ...htmlExt, itemSelector: e.target.value } : p,
                        );
                        onChange({ ...blueprint, entries: { ...blueprint.entries, pipeline: next } });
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
            {renderFieldInput('Link URL', 'entries.url', blueprint.entries.fields.url, (f) =>
              onChange({ ...blueprint, entries: { ...blueprint.entries, fields: { ...blueprint.entries.fields, url: f } } }),
            )}
            <div className="grid grid-cols-2 gap-2">
              {renderFieldInput('Number', 'entries.number', blueprint.entries.fields.number, (f) =>
                onChange({ ...blueprint, entries: { ...blueprint.entries, fields: { ...blueprint.entries.fields, number: f } } }),
              )}
              {renderFieldInput('Date', 'entries.date', blueprint.entries.fields.date, (f) =>
                onChange({ ...blueprint, entries: { ...blueprint.entries, fields: { ...blueprint.entries.fields, date: f } } }),
              )}
            </div>
            <label className="flex items-center gap-2 text-xs text-[#D4D4D8] cursor-pointer pt-1">
              <input
                type="checkbox"
                checked={blueprint.entries.reverseOrder}
                onChange={(e) => onChange({ ...blueprint, entries: { ...blueprint.entries, reverseOrder: e.target.checked } })}
                className="rounded border-[#27272A] bg-[#09090B] accent-white"
              />
              Reverse order (newest first sites)
            </label>
          </div>
        )}

        {step === 5 && (
          <div className="space-y-3.5">
            {blueprint.meta.mediaType === 'anime' && blueprint.content.anime && (
              <div className="studio-card p-3.5 space-y-3">
                <div className="flex items-center justify-between gap-2">
                  <div className="text-xs font-semibold text-white">Video & Servers</div>
                  <div className="flex items-center gap-1.5">
                    {onAutoFillStage && (
                      <button
                        type="button"
                        onClick={() => onAutoFillStage('content', testTargetUrl || undefined)}
                        disabled={autoFillingStage !== null && autoFillingStage !== undefined}
                        title="Auto-detect server buttons from the current episode page"
                        className="flex items-center gap-1 rounded-md border border-[#27272A] bg-[#18181B] px-2 py-1 text-[11px] font-medium text-white hover:border-[#52525B] disabled:opacity-50"
                      >
                        {autoFillingStage === 'content' ? (
                          <Loader2 className="h-3 w-3 animate-spin" />
                        ) : (
                          <Wand2 className="h-3 w-3" />
                        )}
                        Auto-Fill
                      </button>
                    )}
                    <button
                      type="button"
                      onClick={() => onTestStage('content', testTargetUrl || undefined)}
                      disabled={isTesting}
                      className="flex items-center gap-1 rounded-md border border-[#27272A] bg-[#18181B] px-2.5 py-1 text-[11px] font-medium text-white hover:border-[#52525B]"
                    >
                      <Play className="h-3 w-3" />
                      Test Video
                    </button>
                  </div>
                </div>

                {(() => {
                  const a = blueprint.content.anime!;
                  const srvHtml = a.serverPipeline.find((p) => p.type === 'extract_html');
                  return (
                    <div className="space-y-2.5">
                      {srvHtml && srvHtml.type === 'extract_html' && (
                        <div className="space-y-1">
                          <label className="text-[11px] font-medium text-[#D4D4D8]">
                            Server Button Selector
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
                              content: { ...blueprint.content, anime: { ...a, serverFields: { ...a.serverFields!, name: f } } },
                            }),
                          )}
                          {renderFieldInput('Server / Embed URL', 'anime.serverUrl', a.serverFields.url, (f) =>
                            onChange({
                              ...blueprint,
                              content: { ...blueprint.content, anime: { ...a, serverFields: { ...a.serverFields!, url: f } } },
                            }),
                          )}
                        </>
                      )}
                      <label className="flex items-center gap-2 text-xs text-[#D4D4D8] cursor-pointer">
                        <input
                          type="checkbox"
                          checked={a.useHostPresets}
                          onChange={(e) =>
                            onChange({
                              ...blueprint,
                              content: { ...blueprint.content, anime: { ...a, useHostPresets: e.target.checked } },
                            })
                          }
                          className="accent-white"
                        />
                        Auto-resolve external player embeds (.m3u8 / .mp4)
                      </label>
                    </div>
                  );
                })()}
              </div>
            )}

            {blueprint.meta.mediaType === 'manga' && blueprint.content.manga && (
              <div className="studio-card p-3.5 space-y-2.5">
                <div className="flex items-center justify-between gap-2">
                  <div className="text-xs font-semibold text-white">Reader Pages</div>
                  <div className="flex items-center gap-1.5">
                    {onAutoFillStage && (
                      <button
                        type="button"
                        onClick={() => onAutoFillStage('content', testTargetUrl || undefined)}
                        disabled={autoFillingStage !== null && autoFillingStage !== undefined}
                        title="Auto-detect manga page images from the current chapter"
                        className="flex items-center gap-1 rounded-md border border-[#27272A] bg-[#18181B] px-2 py-1 text-[11px] font-medium text-white hover:border-[#52525B] disabled:opacity-50"
                      >
                        {autoFillingStage === 'content' ? (
                          <Loader2 className="h-3 w-3 animate-spin" />
                        ) : (
                          <Wand2 className="h-3 w-3" />
                        )}
                        Auto-Fill
                      </button>
                    )}
                    <button
                      type="button"
                      onClick={() => onTestStage('content', testTargetUrl || undefined)}
                      disabled={isTesting}
                      className="flex items-center gap-1 rounded-md border border-[#27272A] bg-[#18181B] px-2.5 py-1 text-[11px] font-medium text-white hover:border-[#52525B]"
                    >
                      <Play className="h-3 w-3" />
                      Test Pages
                    </button>
                  </div>
                </div>
                {renderFieldInput('Page Image', 'manga.page', blueprint.content.manga.imageUrl, (f) =>
                  onChange({
                    ...blueprint,
                    content: { ...blueprint.content, manga: { ...blueprint.content.manga!, imageUrl: f } },
                  }),
                )}
              </div>
            )}

            {blueprint.meta.mediaType === 'novel' && blueprint.content.novel && (
              <div className="studio-card p-3.5 space-y-2.5">
                <div className="flex items-center justify-between gap-2">
                  <div className="text-xs font-semibold text-white">Novel Chapter Text</div>
                  <div className="flex items-center gap-1.5">
                    {onAutoFillStage && (
                      <button
                        type="button"
                        onClick={() => onAutoFillStage('content', testTargetUrl || undefined)}
                        disabled={autoFillingStage !== null && autoFillingStage !== undefined}
                        title="Auto-detect novel reader body from the current chapter"
                        className="flex items-center gap-1 rounded-md border border-[#27272A] bg-[#18181B] px-2 py-1 text-[11px] font-medium text-white hover:border-[#52525B] disabled:opacity-50"
                      >
                        {autoFillingStage === 'content' ? (
                          <Loader2 className="h-3 w-3 animate-spin" />
                        ) : (
                          <Wand2 className="h-3 w-3" />
                        )}
                        Auto-Fill
                      </button>
                    )}
                    <button
                      type="button"
                      onClick={() => onTestStage('content', testTargetUrl || undefined)}
                      disabled={isTesting}
                      className="flex items-center gap-1 rounded-md border border-[#27272A] bg-[#18181B] px-2.5 py-1 text-[11px] font-medium text-white hover:border-[#52525B]"
                    >
                      <Play className="h-3 w-3" />
                      Test Chapter
                    </button>
                  </div>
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
                  <label className="text-[11px] text-[#71717A]">Strip Selectors</label>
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

            {/* Health Check & Build */}
            <div className="studio-card p-3.5 space-y-3">
              <div className="flex items-center justify-between">
                <div className="flex items-center gap-1.5 text-xs font-semibold text-white">
                  <ShieldCheck className="h-4 w-4 text-emerald-400" />
                  Verify & Build
                </div>
                <button
                  type="button"
                  onClick={onRunHealthCheck}
                  disabled={isTesting}
                  className="flex items-center gap-1 rounded-md border border-[#27272A] bg-[#18181B] px-2.5 py-1 text-[11px] font-medium text-white hover:border-[#52525B]"
                >
                  <Sparkles className="h-3 w-3" />
                  {isTesting ? 'Checking...' : 'Run Check'}
                </button>
              </div>

              {healthReport && (
                <div className="space-y-1.5 rounded-md border border-[#27272A] bg-[#09090B] p-2.5">
                  {healthReport.steps.map((st) => (
                    <div key={st.step} className="flex items-start justify-between gap-2 text-[11px]">
                      <div className="flex items-start gap-1.5 min-w-0">
                        {st.ok ? (
                          <CheckCircle2 className="mt-0.5 h-3.5 w-3.5 shrink-0 text-emerald-400" />
                        ) : (
                          <XCircle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-rose-400" />
                        )}
                        <div className="min-w-0">
                          <span className="font-medium text-white studio-mono">{st.step}</span>
                          <span className="ml-2 text-[#A1A1AA]">{st.error || st.summary}</span>
                          {st.warnings.map((w, i) => (
                            <div key={i} className="flex items-center gap-1 text-amber-300">
                              <AlertTriangle className="h-3 w-3" />
                              {w}
                            </div>
                          ))}
                        </div>
                      </div>
                      <span className="shrink-0 text-[10px] text-[#71717A] studio-mono">
                        {st.durationMs}ms
                      </span>
                    </div>
                  ))}
                </div>
              )}

              <div className="flex flex-wrap gap-2">
                <button
                  type="button"
                  onClick={onBuild}
                  disabled={isBuilding}
                  className="flex-1 min-w-[150px] flex items-center justify-center gap-1.5 rounded-md bg-white py-2 text-xs font-semibold text-[#09090B] hover:bg-[#E4E4E7] disabled:opacity-50"
                >
                  <Hammer className="h-3.5 w-3.5" />
                  {isBuilding ? 'Building...' : 'Build & Sign'}
                </button>
                {onExportSource && (
                  <button
                    type="button"
                    onClick={onExportSource}
                    disabled={isExporting}
                    title="Export generated Kotlin/Gradle Android project or LNReader JS plugin folder"
                    className="flex items-center gap-1.5 rounded-md border border-[#27272A] bg-[#18181B] px-3 py-2 text-xs font-medium text-white hover:border-[#52525B] disabled:opacity-50"
                  >
                    <FolderOutput className="h-3.5 w-3.5" />
                    {isExporting ? 'Exporting...' : 'Export Source'}
                  </button>
                )}
                {buildResult && buildResult.artifactPath.endsWith('.apk') && (
                  <button
                    type="button"
                    onClick={onAdbInstall}
                    title="Install onto connected Android device via ADB"
                    className="flex items-center gap-1.5 rounded-md border border-emerald-500/40 bg-emerald-950/30 px-3 py-2 text-xs font-medium text-emerald-300 hover:bg-emerald-950/50"
                  >
                    <Smartphone className="h-3.5 w-3.5" />
                    ADB
                  </button>
                )}
              </div>
            </div>
          </div>
        )}
      </div>

      {/* Stepper Footer */}
      <div className="flex items-center justify-between border-t border-[#27272A] bg-[#111113] px-3.5 py-2.5">
        <button
          type="button"
          onClick={() => onStepChange((Math.max(1, step - 1) as WizardStep))}
          disabled={step === 1}
          className="flex items-center gap-1 rounded-md border border-[#27272A] bg-[#18181B] px-2.5 py-1 text-xs font-medium text-[#D4D4D8] hover:border-[#52525B] hover:text-white disabled:opacity-40"
        >
          <ChevronLeft className="h-3.5 w-3.5" />
          Back
        </button>
        <span className="text-[11px] font-medium text-[#71717A] studio-mono">
          Step {step} / 5
        </span>
        {step < 5 ? (
          <button
            type="button"
            onClick={() => onStepChange((Math.min(5, step + 1) as WizardStep))}
            className="flex items-center gap-1 rounded-md bg-white px-3 py-1 text-xs font-semibold text-[#09090B] hover:bg-[#E4E4E7]"
          >
            Next
            <ChevronRight className="h-3.5 w-3.5" />
          </button>
        ) : (
          <button
            type="button"
            onClick={onBuild}
            disabled={isBuilding}
            className="flex items-center gap-1 rounded-md bg-white px-3 py-1 text-xs font-semibold text-[#09090B] hover:bg-[#E4E4E7] disabled:opacity-50"
          >
            <Hammer className="h-3.5 w-3.5" />
            {isBuilding ? 'Building...' : 'Build & Sign'}
          </button>
        )}
      </div>
    </div>
  );
}
