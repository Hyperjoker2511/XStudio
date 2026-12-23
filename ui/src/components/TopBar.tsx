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
  Sparkles,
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

const ACCENT: Record<MediaType, string> = {
  anime: 'from-indigo-500 to-cyan-400',
  manga: 'from-emerald-500 to-teal-400',
  novel: 'from-amber-500 to-orange-400',
};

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
    <header className="flex h-12 shrink-0 items-center justify-between border-b border-white/10 bg-[#0D1017] px-3 select-none">
      {/* Left: Brand & Project */}
      <div className="flex items-center gap-2.5 min-w-0">
        <div
          className={`flex h-7 w-7 shrink-0 items-center justify-center rounded-lg bg-gradient-to-br ${ACCENT[mediaType]} shadow-sm`}
        >
          <Sparkles className="h-4 w-4 text-slate-950" />
        </div>
        <div className="flex items-center gap-2 min-w-0">
          <span className="text-xs font-semibold tracking-tight text-slate-100">
            XStudio
          </span>
          <span className="text-slate-600">/</span>
          <button
            onClick={onOpenLibrary}
            title="Switch or manage saved site blueprints"
            className="flex items-center gap-1.5 rounded-md border border-white/10 bg-white/[0.03] px-2 py-0.5 text-xs text-slate-200 hover:border-indigo-400/40 hover:bg-indigo-500/10 transition-colors min-w-0"
          >
            <Bookmark className="h-3 w-3 text-indigo-300 shrink-0" />
            <span className="truncate max-w-[140px] font-medium">
              {name || 'Untitled'}
            </span>
            <span className="text-[10px] text-slate-400">({savedCount})</span>
          </button>
          <span className="rounded-md border border-white/10 bg-white/5 px-1.5 py-0.5 text-[10px] uppercase tracking-wider text-slate-300">
            {mediaType}
          </span>
        </div>
      </div>

      {/* Center: Mode Switch + Command Palette */}
      <div className="flex items-center gap-2">
        <div className="flex rounded-lg border border-white/10 bg-[#090B10] p-0.5">
          <button
            onClick={() => onModeChange('easy')}
            className={`flex items-center gap-1.5 rounded-md px-2.5 py-1 text-xs font-medium transition-all ${
              mode === 'easy'
                ? 'bg-indigo-500/20 text-indigo-300 shadow-inner'
                : 'text-slate-400 hover:text-slate-200'
            }`}
          >
            <Wand2 className="h-3.5 w-3.5" />
            Easy Wizard
          </button>
          <button
            onClick={() => onModeChange('power')}
            className={`flex items-center gap-1.5 rounded-md px-2.5 py-1 text-xs font-medium transition-all ${
              mode === 'power'
                ? 'bg-indigo-500/20 text-indigo-300 shadow-inner'
                : 'text-slate-400 hover:text-slate-200'
            }`}
          >
            <Layers className="h-3.5 w-3.5" />
            Power Pipeline
          </button>
        </div>

        <button
          onClick={onOpenPalette}
          title="Command Palette (Ctrl+K)"
          className="hidden md:flex items-center gap-2 rounded-lg border border-white/10 bg-white/[0.03] px-2.5 py-1 text-xs text-slate-400 hover:border-white/20 hover:text-slate-200 transition-colors"
        >
          <Search className="h-3.5 w-3.5" />
          <span>Commands</span>
          <kbd className="rounded bg-white/10 px-1 py-0.5 text-[10px] studio-mono text-slate-300">
            Ctrl+K
          </kbd>
        </button>
      </div>

      {/* Right: 4GB RAM Mode, Import/Export, Doctor, Build */}
      <div className="flex items-center gap-1.5">
        <button
          onClick={onToggleLowRam}
          title="Low-RAM Mode (4GB PCs): unloads embedded WebView automatically when idle or building"
          className={`flex items-center gap-1.5 rounded-lg border px-2 py-1 text-[11px] font-medium transition-colors ${
            lowRamMode
              ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-300'
              : 'border-white/10 bg-white/[0.03] text-slate-400 hover:text-slate-200'
          }`}
        >
          <Cpu className="h-3.5 w-3.5" />
          <span className="hidden lg:inline">{lowRamMode ? '4GB Eco On' : 'Eco Off'}</span>
        </button>

        <button
          onClick={onImportBlueprint}
          title="Import Blueprint (.json)"
          className="flex items-center gap-1 rounded-lg border border-white/10 bg-white/[0.03] px-2 py-1 text-xs text-slate-300 hover:bg-white/[0.07]"
        >
          <FolderOpen className="h-3.5 w-3.5" />
        </button>

        <button
          onClick={onExportBlueprint}
          title="Export Blueprint (.json)"
          className="flex items-center gap-1 rounded-lg border border-white/10 bg-white/[0.03] px-2 py-1 text-xs text-slate-300 hover:bg-white/[0.07]"
        >
          <FileJson className="h-3.5 w-3.5" />
          <Download className="h-3 w-3 opacity-70" />
        </button>

        <button
          onClick={onOpenDoctor}
          className={`flex items-center gap-1.5 rounded-lg border px-2.5 py-1 text-xs font-medium transition-colors ${
            toolchain?.readyForApk
              ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-300 hover:bg-emerald-500/20'
              : 'border-amber-500/30 bg-amber-500/10 text-amber-300 hover:bg-amber-500/20'
          }`}
        >
          <Activity className="h-3.5 w-3.5" />
          <span>{toolchain?.readyForApk ? 'SDK Ready' : 'Doctor'}</span>
        </button>

        <button
          onClick={onBuild}
          disabled={isBuilding}
          className="flex items-center gap-1.5 rounded-lg bg-gradient-to-r from-indigo-500 to-cyan-500 px-3 py-1 text-xs font-semibold text-slate-950 shadow-sm hover:brightness-110 disabled:opacity-50 transition-all"
        >
          <Hammer className="h-3.5 w-3.5" />
          {isBuilding ? 'Building...' : 'Build'}
        </button>
      </div>
    </header>
  );
}
