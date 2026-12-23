import { BookOpen, Film, FileText, Plus, Trash2, X } from 'lucide-react';
import type { Blueprint, MediaType } from '../types/blueprint';

export interface SavedSiteEntry {
  id: string;
  updatedAt: string;
  blueprint: Blueprint;
}

interface SavedSitesModalProps {
  open: boolean;
  sites: SavedSiteEntry[];
  activeId: string;
  onSelect: (bp: Blueprint) => void;
  onNew: (mediaType: MediaType) => void;
  onDelete: (id: string) => void;
  onClose: () => void;
}

export function SavedSitesModal({
  open,
  sites,
  activeId,
  onSelect,
  onNew,
  onDelete,
  onClose,
}: SavedSitesModalProps) {
  if (!open) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-sm p-4">
      <div className="w-full max-w-xl rounded-2xl border border-white/15 bg-[#101420] shadow-2xl overflow-hidden">
        <div className="flex items-center justify-between border-b border-white/10 px-4 py-3">
          <div>
            <h2 className="text-sm font-semibold text-slate-100">Saved Site Blueprints</h2>
            <p className="text-[11px] text-slate-400">
              Your extensions are auto-saved locally so you can update or rebuild your repo anytime.
            </p>
          </div>
          <button
            onClick={onClose}
            className="rounded-md p-1 text-slate-400 hover:bg-white/10 hover:text-slate-100"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="p-4 space-y-3">
          <div className="flex flex-wrap gap-2">
            {(
              [
                { type: 'anime', label: 'New Anime Site', icon: Film },
                { type: 'manga', label: 'New Manga Site', icon: BookOpen },
                { type: 'novel', label: 'New Novel Site', icon: FileText },
              ] as const
            ).map((btn) => {
              const Icon = btn.icon;
              return (
                <button
                  key={btn.type}
                  onClick={() => {
                    onNew(btn.type);
                    onClose();
                  }}
                  className="flex items-center gap-1.5 rounded-lg border border-white/10 bg-white/[0.04] px-2.5 py-1.5 text-xs font-medium text-slate-200 hover:border-indigo-400/50 hover:bg-indigo-500/15"
                >
                  <Plus className="h-3.5 w-3.5 text-indigo-300" />
                  <Icon className="h-3.5 w-3.5 opacity-80" />
                  {btn.label}
                </button>
              );
            })}
          </div>

          <div className="max-h-72 overflow-y-auto space-y-1.5">
            {sites.length === 0 ? (
              <div className="py-6 text-center text-xs text-slate-500">
                No saved sites yet. Edit a blueprint or create one above.
              </div>
            ) : (
              sites.map((s) => {
                const isActive = s.id === activeId;
                return (
                  <div
                    key={s.id}
                    className={`flex items-center justify-between gap-2 rounded-xl border px-3 py-2 transition-colors ${
                      isActive
                        ? 'border-indigo-400/50 bg-indigo-500/15'
                        : 'border-white/10 bg-[#090B10] hover:border-white/20'
                    }`}
                  >
                    <button
                      onClick={() => {
                        onSelect(s.blueprint);
                        onClose();
                      }}
                      className="flex-1 min-w-0 text-left"
                    >
                      <div className="flex items-center gap-2">
                        <span className="text-xs font-semibold text-slate-100 truncate">
                          {s.blueprint.meta.name}
                        </span>
                        <span className="rounded bg-white/10 px-1.5 py-0.5 text-[9px] uppercase text-slate-300">
                          {s.blueprint.meta.mediaType}
                        </span>
                      </div>
                      <div className="text-[10px] studio-mono text-slate-400 truncate">
                        {s.blueprint.meta.baseUrl} • {s.id}
                      </div>
                    </button>
                    <button
                      onClick={() => onDelete(s.id)}
                      title="Delete saved blueprint"
                      className="shrink-0 rounded p-1.5 text-slate-500 hover:bg-rose-500/20 hover:text-rose-300"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                );
              })
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
