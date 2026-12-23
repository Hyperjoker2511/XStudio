import { CheckCircle2, RefreshCw, X, XCircle } from 'lucide-react';
import type { ToolchainReport } from '../types/blueprint';

interface DoctorModalProps {
  open: boolean;
  report: ToolchainReport | null;
  onRefresh: () => void;
  onClose: () => void;
}

export function DoctorModal({ open, report, onRefresh, onClose }: DoctorModalProps) {
  if (!open) return null;

  const tools = report
    ? [
        report.java,
        report.keytool,
        report.androidSdk,
        report.apksigner,
        report.gradle,
        report.adb,
      ]
    : [];

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-sm p-4">
      <div className="w-full max-w-lg rounded-2xl border border-white/10 bg-[#10141E] shadow-2xl">
        <div className="flex items-center justify-between border-b border-white/10 px-5 py-3.5">
          <div>
            <h2 className="text-sm font-semibold text-slate-100">Windows Toolchain Doctor</h2>
            <p className="text-[11px] text-slate-400">
              Checks JDK 17+, Android SDK, apksigner, Gradle, and ADB
            </p>
          </div>
          <div className="flex items-center gap-1.5">
            <button
              onClick={onRefresh}
              className="rounded-lg border border-white/10 bg-white/5 p-1.5 text-slate-300 hover:bg-white/10"
              title="Re-scan toolchain"
            >
              <RefreshCw className="h-3.5 w-3.5" />
            </button>
            <button
              onClick={onClose}
              className="rounded-lg border border-white/10 bg-white/5 p-1.5 text-slate-300 hover:bg-white/10"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          </div>
        </div>

        <div className="space-y-2.5 p-5">
          {report && (
            <div className="rounded-lg border border-white/10 bg-[#0A0D14] px-3 py-2 text-[11px] text-slate-400">
              <span className="text-slate-500">Local Toolchain Folder: </span>
              <span className="studio-mono text-slate-200">{report.defaultToolchainDir}</span>
            </div>
          )}

          {tools.map((t) => (
            <div
              key={t.name}
              className="flex items-start justify-between gap-3 rounded-xl border border-white/10 bg-white/[0.02] px-3.5 py-2.5"
            >
              <div className="flex items-start gap-2.5 min-w-0">
                {t.found ? (
                  <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
                ) : (
                  <XCircle className="mt-0.5 h-4 w-4 shrink-0 text-amber-400" />
                )}
                <div className="min-w-0">
                  <div className="text-xs font-medium text-slate-100">{t.name}</div>
                  <div className="truncate text-[11px] text-slate-400 studio-mono">
                    {t.path || t.hint || 'Not detected'}
                  </div>
                </div>
              </div>
              {t.version && (
                <span className="shrink-0 rounded-md bg-white/5 px-2 py-0.5 text-[10px] studio-mono text-slate-300">
                  {t.version}
                </span>
              )}
            </div>
          ))}

          <div className="rounded-xl border border-indigo-500/20 bg-indigo-500/5 p-3 text-[11px] text-indigo-200/90 leading-relaxed">
            <strong>Low-RAM Note (4 GB PCs):</strong> Gradle builds automatically run with{' '}
            <code className="studio-mono">-Xmx1024m</code> and SerialGC, and you can export{' '}
            <strong>LNReader (.js)</strong> Novel plugins instantaneously without needing the Android
            SDK.
          </div>
        </div>
      </div>
    </div>
  );
}
