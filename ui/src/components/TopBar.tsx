import {
  Activity,
  Bookmark,
  Cpu,
  Download,
  FileJson,
  FolderOpen,
  Hammer,
  Layers,
  Search,
  Wand2,
} from 'lucide-react';
import type { MediaType, ToolchainReport } from '../types/blueprint';

interface TopBarProps {
  name: string;
  mediaType: MediaType;
  mode: 'easy' | 'power';
  onModeChange: (m: 'easy' | 'power') => void;
  lowRamMode: boolean;
  onToggleLowRam: () => void;
  toolchain: ToolchainReport | null;
  onOpenDoctor: () => void;
  onOpenPalette: () => void;
  savedCount: number;
  onOpenLibrary: () => void;
  onImportBlueprint: () => void;
  onExportBlueprint: () => void;
  onBuild: () => void;
  isBuilding: boolean;
}

export function TopBar({
  name,
  mediaType,
  mode,
  onModeChange,
  lowRamMode,
  onToggleLowRam,
  toolchain,
  onOpenDoctor,
  onOpenPalette,
  savedCount,
  onOpenLibrary,
  onImportBlueprint,
  onExportBlueprint,
  onBuild,
  isBuilding,
}: TopBarProps) {
  return (
    <header className="flex h-12 shrink-0 items-center justify-between border-b border-[#27272A] bg-[#0C0C0E] px-3 select-none">
      {/* Left: Brand & Project */}
      <div className="flex items-center gap-2.5 min-w-0">
        <img
          src="/icon.png"
          alt="XStudio"
          className="h-6 w-6 shrink-0 rounded-md border border-[#27272A]"
        />
        <div className="flex items-center gap-2 min-w-0">
          <span className="text-xs font-semibold tracking-tight text-white">
            XStudio
          </span>
          <span className="text-[#3F3F46]">/</span>
          <button
            onClick={onOpenLibrary}
            title="Switch or manage saved site blueprints"
            className="flex items-center gap-1.5 rounded-md border border-[#27272A] bg-[#141417] px-2 py-0.5 text-xs text-[#E4E4E7] hover:border-[#52525B] transition-colors min-w-0"
          >
            <Bookmark className="h-3 w-3 text-[#A1A1AA] shrink-0" />
            <span className="truncate max-w-[140px] font-medium">
              {name || 'Untitled'}
            </span>
            <span className="text-[10px] text-[#71717A]">({savedCount})</span>
          </button>
          <span className="rounded border border-[#27272A] bg-[#18181B] px-1.5 py-0.5 text-[10px] uppercase tracking-wider text-[#A1A1AA]">
            {mediaType}
          </span>
        </div>
      </div>

      {/* Center: Mode Switch + Command Palette */}
      <div className="flex items-center gap-2">
        <div className="flex rounded-md border border-[#27272A] bg-[#09090B] p-0.5">
          <button
            onClick={() => onModeChange('easy')}
            className={`flex items-center gap-1.5 rounded px-2.5 py-1 text-xs font-medium transition-colors ${
              mode === 'easy'
                ? 'bg-[#27272A] text-white'
                : 'text-[#71717A] hover:text-[#D4D4D8]'
            }`}
          >
            <Wand2 className="h-3.5 w-3.5" />
            Wizard
          </button>
          <button
            onClick={() => onModeChange('power')}
            className={`flex items-center gap-1.5 rounded px-2.5 py-1 text-xs font-medium transition-colors ${
              mode === 'power'
                ? 'bg-[#27272A] text-white'
                : 'text-[#71717A] hover:text-[#D4D4D8]'
            }`}
          >
            <Layers className="h-3.5 w-3.5" />
            Pipeline
          </button>
        </div>

        <button
          onClick={onOpenPalette}
          title="Command Palette (Ctrl+K)"
          className="hidden md:flex items-center gap-2 rounded-md border border-[#27272A] bg-[#141417] px-2.5 py-1 text-xs text-[#A1A1AA] hover:border-[#52525B] hover:text-white transition-colors"
        >
          <Search className="h-3.5 w-3.5" />
          <span>Search</span>
          <kbd className="rounded bg-[#27272A] px-1 py-0.5 text-[10px] studio-mono text-[#D4D4D8]">
            Ctrl+K
          </kbd>
        </button>
      </div>

      {/* Right: 4GB RAM Mode, Import/Export, Doctor, Build */}
      <div className="flex items-center gap-1.5">
        <button
          onClick={onToggleLowRam}
          title="Low-RAM Mode (4GB PCs): unloads embedded WebView automatically when idle or building"
          className={`flex items-center gap-1.5 rounded-md border px-2 py-1 text-[11px] font-medium transition-colors ${
            lowRamMode
              ? 'border-[#3F3F46] bg-[#18181B] text-[#E4E4E7]'
              : 'border-[#27272A] bg-transparent text-[#71717A] hover:text-[#D4D4D8]'
          }`}
        >
          <Cpu className="h-3.5 w-3.5" />
          <span className="hidden lg:inline">{lowRamMode ? '4GB Eco' : 'Eco Off'}</span>
        </button>

        <button
          onClick={onImportBlueprint}
          title="Import Blueprint (.json)"
          className="flex items-center gap-1 rounded-md border border-[#27272A] bg-[#141417] px-2 py-1 text-xs text-[#D4D4D8] hover:border-[#52525B]"
        >
          <FolderOpen className="h-3.5 w-3.5" />
        </button>

        <button
          onClick={onExportBlueprint}
          title="Export Blueprint (.json)"
          className="flex items-center gap-1 rounded-md border border-[#27272A] bg-[#141417] px-2 py-1 text-xs text-[#D4D4D8] hover:border-[#52525B]"
        >
          <FileJson className="h-3.5 w-3.5" />
          <Download className="h-3 w-3 opacity-70" />
        </button>

        <button
          onClick={onOpenDoctor}
          className="flex items-center gap-1.5 rounded-md border border-[#27272A] bg-[#141417] px-2.5 py-1 text-xs font-medium text-[#E4E4E7] hover:border-[#52525B] transition-colors"
        >
          <span
            className={`h-2 w-2 rounded-full ${
              toolchain?.readyForApk ? 'bg-emerald-400' : 'bg-amber-400'
            }`}
          />
          <Activity className="h-3 w-3 text-[#71717A] hidden sm:inline" />
          <span>{toolchain?.readyForApk ? 'SDK Ready' : 'Doctor'}</span>
        </button>

        <button
          onClick={onBuild}
          disabled={isBuilding}
          className="flex items-center gap-1.5 rounded-md bg-white px-3 py-1 text-xs font-semibold text-[#09090B] hover:bg-[#E4E4E7] disabled:opacity-50 transition-colors"
        >
          <Hammer className="h-3.5 w-3.5" />
          {isBuilding ? 'Building...' : 'Build'}
        </button>
      </div>
    </header>
  );
}
