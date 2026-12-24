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
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4">
      <div className="w-full max-w-xl rounded-xl border border-[#27272A] bg-[#111113] shadow-2xl overflow-hidden">
        <div className="flex items-center justify-between border-b border-[#27272A] px-4 py-3">
          <div>
            <h2 className="text-sm font-semibold text-white">Saved Sites</h2>
            <p className="text-[11px] text-[#71717A]">
              Switch between your saved extensions or start a new one.
            </p>
          </div>
          <button
            onClick={onClose}
            className="rounded-md p-1 text-[#A1A1AA] hover:bg-[#18181B] hover:text-white"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="p-4 space-y-3">
          <div className="flex flex-wrap gap-2">
            {(
              [
                { type: 'anime', label: 'New Anime', icon: Film },
                { type: 'manga', label: 'New Manga', icon: BookOpen },
                { type: 'novel', label: 'New Novel', icon: FileText },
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
                  className="flex items-center gap-1.5 rounded-md border border-[#27272A] bg-[#18181B] px-2.5 py-1.5 text-xs font-medium text-[#E4E4E7] hover:border-[#52525B] hover:text-white"
                >
                  <Plus className="h-3.5 w-3.5" />
                  <Icon className="h-3.5 w-3.5 opacity-80" />
                  {btn.label}
                </button>
              );
            })}
          </div>

          <div className="max-h-72 overflow-y-auto space-y-1.5">
            {sites.length === 0 ? (
              <div className="py-6 text-center text-xs text-[#71717A]">
                No saved sites yet. Edit a site or create one above.
              </div>
            ) : (
              sites.map((s) => {
                const isActive = s.id === activeId;
                return (
                  <div
                    key={s.id}
                    className={`flex items-center justify-between gap-2 rounded-lg border px-3 py-2 transition-colors ${
                      isActive
                        ? 'border-white/50 bg-[#18181B]'
                        : 'border-[#27272A] bg-[#09090B] hover:border-[#3F3F46]'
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
                        <span className="text-xs font-semibold text-white truncate">
                          {s.blueprint.meta.name}
                        </span>
                        <span className="rounded border border-[#27272A] bg-[#141417] px-1.5 py-0.5 text-[9px] uppercase text-[#A1A1AA]">
                          {s.blueprint.meta.mediaType}
                        </span>
                      </div>
                      <div className="text-[10px] studio-mono text-[#71717A] truncate">
                        {s.blueprint.meta.baseUrl} • {s.id}
                      </div>
                    </button>
                    <button
                      onClick={() => onDelete(s.id)}
                      title="Delete saved site"
                      className="shrink-0 rounded p-1.5 text-[#71717A] hover:bg-rose-500/20 hover:text-rose-300"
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
