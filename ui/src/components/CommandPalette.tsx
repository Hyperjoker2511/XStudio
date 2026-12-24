import { useEffect, useState } from 'react';
import { Command, Search } from 'lucide-react';

export interface PaletteAction {
  id: string;
  label: string;
  hint?: string;
  run: () => void;
}

interface CommandPaletteProps {
  open: boolean;
  onClose: () => void;
  actions: PaletteAction[];
}

export function CommandPalette({ open, onClose, actions }: CommandPaletteProps) {
  const [query, setQuery] = useState('');

  useEffect(() => {
    if (open) setQuery('');
  }, [open]);

  if (!open) return null;

  const filtered = actions.filter(
    (a) =>
      a.label.toLowerCase().includes(query.toLowerCase()) ||
      (a.hint || '').toLowerCase().includes(query.toLowerCase()),
  );

  return (
    <div
      className="fixed inset-0 z-50 flex items-start justify-center bg-black/75 pt-24 p-4"
      onClick={onClose}
    >
      <div
        className="w-full max-w-md overflow-hidden rounded-xl border border-[#27272A] bg-[#111113] shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center gap-2 border-b border-[#27272A] px-3.5 py-2.5">
          <Search className="h-4 w-4 text-[#71717A]" />
          <input
            autoFocus
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Type a command..."
            className="w-full bg-transparent text-xs text-white placeholder:text-[#52525B] focus:outline-none"
          />
          <kbd className="rounded border border-[#27272A] bg-[#18181B] px-1.5 py-0.5 text-[10px] text-[#A1A1AA]">
            Esc
          </kbd>
        </div>
        <div className="max-h-72 overflow-y-auto p-1.5">
          {filtered.map((a) => (
            <button
              key={a.id}
              onClick={() => {
                a.run();
                onClose();
              }}
              className="flex w-full items-center justify-between rounded-md px-3 py-2 text-left text-xs text-[#E4E4E7] hover:bg-[#1E1E22] hover:text-white transition-colors"
            >
              <span className="flex items-center gap-2">
                <Command className="h-3.5 w-3.5 text-[#71717A]" />
                {a.label}
              </span>
              {a.hint && <span className="text-[10px] text-[#71717A]">{a.hint}</span>}
            </button>
          ))}
          {filtered.length === 0 && (
            <div className="py-6 text-center text-xs text-[#71717A]">No matching commands</div>
          )}
        </div>
      </div>
    </div>
  );
}
