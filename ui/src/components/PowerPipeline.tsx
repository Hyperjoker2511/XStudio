import { useState } from 'react';
import { Code2, Plus, Trash2 } from 'lucide-react';
import type { Blueprint, PipelineStep, TargetFormat } from '../types/blueprint';
import { isTauriEnv, studioApi } from '../lib/tauri';

interface PowerPipelineProps {
  blueprint: Blueprint;
  onChange: (bp: Blueprint) => void;
}

type PipelineStageKey =
  | 'popular'
  | 'latest'
  | 'search'
  | 'details'
  | 'entries'
  | 'servers'
  | 'videos'
  | 'manga'
  | 'novel';

export function PowerPipeline({ blueprint, onChange }: PowerPipelineProps) {
  const [stage, setStage] = useState<PipelineStageKey>('popular');
  const [viewMode, setViewMode] = useState<'steps' | 'json' | 'code'>('steps');
  const [generatedFiles, setGeneratedFiles] = useState<Record<string, string> | null>(null);

  const getSteps = (): PipelineStep[] => {
    switch (stage) {
      case 'popular': return blueprint.feeds.popular?.pipeline ?? [];
      case 'latest': return blueprint.feeds.latest?.pipeline ?? [];
      case 'search': return blueprint.feeds.search?.pipeline ?? [];
      case 'details': return blueprint.details.pipeline;
      case 'entries': return blueprint.entries.pipeline;
      case 'servers': return blueprint.content.anime?.serverPipeline ?? [];
      case 'videos': return blueprint.content.anime?.videoPipeline ?? [];
      case 'manga': return blueprint.content.manga?.pagePipeline ?? [];
      case 'novel': return blueprint.content.novel?.chapterPipeline ?? [];
    }
  };

  const setSteps = (next: PipelineStep[]) => {
    const bp = structuredClone(blueprint);
    if (stage === 'popular' && bp.feeds.popular) bp.feeds.popular.pipeline = next;
    else if (stage === 'latest' && bp.feeds.latest) bp.feeds.latest.pipeline = next;
    else if (stage === 'search' && bp.feeds.search) bp.feeds.search.pipeline = next;
    else if (stage === 'details') bp.details.pipeline = next;
    else if (stage === 'entries') bp.entries.pipeline = next;
    else if (stage === 'servers' && bp.content.anime) bp.content.anime.serverPipeline = next;
    else if (stage === 'videos' && bp.content.anime) bp.content.anime.videoPipeline = next;
    else if (stage === 'manga' && bp.content.manga) bp.content.manga.pagePipeline = next;
    else if (stage === 'novel' && bp.content.novel) bp.content.novel.chapterPipeline = next;
    onChange(bp);
  };

  const addStep = (type: PipelineStep['type']) => {
    const steps = getSteps();
    const blank: PipelineStep =
      type === 'http_request'
        ? { type: 'http_request', method: 'GET', url: '{{baseUrl}}/api', saveAs: `step${steps.length + 1}` }
        : type === 'webview_load'
        ? { type: 'webview_load', url: '{{url}}', waitMs: 1200, extractCookies: true, saveAs: `wv${steps.length + 1}` }
        : type === 'extract_html'
        ? { type: 'extract_html', sourceVar: 'html', itemSelector: 'div.item', saveAs: 'items' }
        : type === 'extract_json'
        ? { type: 'extract_json', sourceVar: 'json', itemsPath: '$.data[*]', saveAs: 'items' }
        : type === 'extract_script_json'
        ? { type: 'extract_script_json', sourceVar: 'html', scriptSelector: 'script#__NEXT_DATA__', saveAs: 'page' }
        : type === 'transform'
        ? { type: 'transform', sourceVar: 'url', ops: [{ op: 'regex_capture', pattern: 'id=(\\d+)', group: 1 }], saveAs: 'id' }
        : { type: 'host_resolve', urlVar: 'serverUrl', saveAs: 'videos' };
    setSteps([...steps, blank]);
  };

  const handleLoadGeneratedCode = async () => {
    setViewMode('code');
    if (!isTauriEnv()) {
      setGeneratedFiles({
        'Notice.txt': 'Launch the Tauri v2 desktop app to preview live generated Kotlin / LNReader JS files.',
      });
      return;
    }
    const target: TargetFormat = blueprint.meta.targetFormats[0] || 'aniyomi_apk';
    try {
      const res = await studioApi.generateCodePreview(blueprint, target);
      setGeneratedFiles(res.files);
    } catch (err) {
      setGeneratedFiles({ 'Error.txt': String(err) });
    }
  };

  const steps = getSteps();

  return (
    <div className="flex h-full flex-col">
      <div className="flex items-center justify-between border-b border-white/10 bg-[#0C0F16] px-3 py-2 gap-2">
        <select
          value={stage}
          onChange={(e) => setStage(e.target.value as PipelineStageKey)}
          className="rounded-lg border border-white/10 bg-[#090B10] px-2.5 py-1 text-xs text-slate-200 focus:outline-none"
        >
          <option value="popular">Feed: Popular</option>
          <option value="latest">Feed: Latest</option>
          <option value="search">Feed: Search</option>
          <option value="details">Details & Synopsis</option>
          <option value="entries">Episodes / Chapters</option>
          {blueprint.meta.mediaType === 'anime' && (
            <>
              <option value="servers">Anime: Servers</option>
              <option value="videos">Anime: Video & Subs</option>
            </>
          )}
          {blueprint.meta.mediaType === 'manga' && <option value="manga">Manga: Pages</option>}
          {blueprint.meta.mediaType === 'novel' && <option value="novel">Novel: Chapter</option>}
        </select>

        <div className="flex rounded-lg border border-white/10 bg-[#090B10] p-0.5 text-[11px]">
          <button
            onClick={() => setViewMode('steps')}
            className={`rounded-md px-2 py-0.5 ${viewMode === 'steps' ? 'bg-indigo-500/20 text-indigo-200' : 'text-slate-400'}`}
          >
            Steps
          </button>
          <button
            onClick={() => setViewMode('json')}
            className={`rounded-md px-2 py-0.5 ${viewMode === 'json' ? 'bg-indigo-500/20 text-indigo-200' : 'text-slate-400'}`}
          >
            JSON
          </button>
          <button
            onClick={handleLoadGeneratedCode}
            className={`flex items-center gap-1 rounded-md px-2 py-0.5 ${viewMode === 'code' ? 'bg-indigo-500/20 text-indigo-200' : 'text-slate-400'}`}
          >
            <Code2 className="h-3 w-3" />
            Code
          </button>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto p-3.5 space-y-3">
        {viewMode === 'steps' && (
          <>
            {steps.map((st, idx) => (
              <div key={idx} className="studio-card p-3 space-y-2">
                <div className="flex items-center justify-between">
                  <span className="rounded bg-indigo-500/15 px-2 py-0.5 text-[10px] font-semibold uppercase tracking-wider text-indigo-300 studio-mono">
                    #{idx + 1} {st.type}
                  </span>
                  <div className="flex items-center gap-2">
                    <span className="text-[10px] text-slate-400 studio-mono">→ {st.saveAs}</span>
                    <button
                      onClick={() => setSteps(steps.filter((_, i) => i !== idx))}
                      className="text-slate-500 hover:text-rose-400"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                </div>

                {st.type === 'http_request' && (
                  <div className="space-y-1.5">
                    <div className="grid grid-cols-[80px_1fr] gap-1.5">
                      <select
                        value={st.method}
                        onChange={(e) => {
                          const next = [...steps];
                          next[idx] = { ...st, method: e.target.value as 'GET' | 'POST' | 'PUT' | 'DELETE' };
                          setSteps(next);
                        }}
                        className="studio-input studio-mono"
                      >
                        <option value="GET">GET</option>
                        <option value="POST">POST</option>
                        <option value="PUT">PUT</option>
                        <option value="DELETE">DELETE</option>
                      </select>
                      <input
                        value={st.url}
                        onChange={(e) => {
                          const next = [...steps];
                          next[idx] = { ...st, url: e.target.value };
                          setSteps(next);
                        }}
                        className="studio-input studio-mono"
                      />
                    </div>
                    {st.method !== 'GET' && (
                      <textarea
                        rows={3}
                        value={JSON.stringify(st.body ?? { type: 'none' }, null, 2)}
                        onChange={(e) => {
                          try {
                            const parsed = JSON.parse(e.target.value);
                            const next = [...steps];
                            next[idx] = { ...st, body: parsed };
                            setSteps(next);
                          } catch {
                            // wait until valid JSON
                          }
                        }}
                        className="studio-input studio-mono text-[11px]"
                      />
                    )}
                  </div>
                )}

                {st.type === 'extract_html' && (
                  <div className="grid grid-cols-2 gap-1.5">
                    <input
                      value={st.sourceVar}
                      onChange={(e) => {
                        const next = [...steps];
                        next[idx] = { ...st, sourceVar: e.target.value };
                        setSteps(next);
                      }}
                      placeholder="sourceVar"
                      className="studio-input studio-mono"
                    />
                    <input
                      value={st.itemSelector || ''}
                      onChange={(e) => {
                        const next = [...steps];
                        next[idx] = { ...st, itemSelector: e.target.value };
                        setSteps(next);
                      }}
                      placeholder="CSS selector"
                      className="studio-input studio-mono"
                    />
                  </div>
                )}

                {st.type === 'extract_json' && (
                  <div className="grid grid-cols-2 gap-1.5">
                    <input
                      value={st.sourceVar}
                      onChange={(e) => {
                        const next = [...steps];
                        next[idx] = { ...st, sourceVar: e.target.value };
                        setSteps(next);
                      }}
                      placeholder="sourceVar"
                      className="studio-input studio-mono"
                    />
                    <input
                      value={st.itemsPath ?? st.singlePath ?? ''}
                      onChange={(e) => {
                        const next = [...steps];
                        next[idx] = { ...st, itemsPath: e.target.value };
                        setSteps(next);
                      }}
                      placeholder="$.data.items[*]"
                      className="studio-input studio-mono"
                    />
                  </div>
                )}

                {st.type === 'host_resolve' && (
                  <input
                    value={st.urlVar}
                    onChange={(e) => {
                      const next = [...steps];
                      next[idx] = { ...st, urlVar: e.target.value };
                      setSteps(next);
                    }}
                    placeholder="serverUrl"
                    className="studio-input studio-mono"
                  />
                )}

                <div className="flex items-center gap-1.5">
                  <span className="text-[10px] text-slate-500">saveAs:</span>
                  <input
                    value={st.saveAs}
                    onChange={(e) => {
                      const next = [...steps];
                      next[idx] = { ...st, saveAs: e.target.value };
                      setSteps(next);
                    }}
                    className="w-32 rounded border border-white/10 bg-[#090B10] px-2 py-0.5 text-[11px] studio-mono text-slate-300"
                  />
                </div>
              </div>
            ))}

            <div className="flex flex-wrap gap-1.5 pt-1">
              {(
                [
                  ['http_request', '+ HTTP (GET/POST)'],
                  ['extract_html', '+ HTML Selector'],
                  ['extract_json', '+ JSONPath'],
                  ['extract_script_json', '+ Script JSON'],
                  ['transform', '+ Transform'],
                  ['host_resolve', '+ Host Resolve'],
                  ['webview_load', '+ WebView Load'],
                ] as const
              ).map(([t, label]) => (
                <button
                  key={t}
                  onClick={() => addStep(t)}
                  className="flex items-center gap-1 rounded-lg border border-white/10 bg-white/[0.03] px-2 py-1 text-[11px] text-slate-300 hover:bg-white/[0.08]"
                >
                  <Plus className="h-3 w-3" />
                  {label.slice(2)}
                </button>
              ))}
            </div>
          </>
        )}

        {viewMode === 'json' && (
          <textarea
            rows={26}
            value={JSON.stringify(blueprint, null, 2)}
            onChange={(e) => {
              try {
                onChange(JSON.parse(e.target.value));
              } catch {
                // ignore invalid intermediate JSON edits
              }
            }}
            className="studio-input studio-mono text-[11px] leading-relaxed"
          />
        )}

        {viewMode === 'code' && generatedFiles && (
          <div className="space-y-3">
            {Object.entries(generatedFiles).map(([fname, content]) => (
              <div key={fname} className="studio-card overflow-hidden">
                <div className="border-b border-white/10 bg-white/[0.03] px-3 py-1.5 text-[11px] font-medium text-indigo-300 studio-mono">
                  {fname}
                </div>
                <pre className="max-h-80 overflow-auto p-3 text-[11px] text-slate-300 studio-mono leading-relaxed">
                  {content}
                </pre>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
