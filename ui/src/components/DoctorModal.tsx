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
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4">
      <div className="w-full max-w-lg rounded-xl border border-[#27272A] bg-[#111113] shadow-2xl">
        <div className="flex items-center justify-between border-b border-[#27272A] px-5 py-3.5">
          <div>
            <h2 className="text-sm font-semibold text-white">Windows Toolchain Doctor</h2>
            <p className="text-[11px] text-[#71717A]">
              Checks JDK 17+, Android SDK, apksigner, Gradle, and ADB
            </p>
          </div>
          <div className="flex items-center gap-1.5">
            <button
              onClick={onRefresh}
              className="rounded-md border border-[#27272A] bg-[#18181B] p-1.5 text-[#D4D4D8] hover:border-[#52525B]"
              title="Re-scan toolchain"
            >
              <RefreshCw className="h-3.5 w-3.5" />
            </button>
            <button
              onClick={onClose}
              className="rounded-md border border-[#27272A] bg-[#18181B] p-1.5 text-[#D4D4D8] hover:border-[#52525B]"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          </div>
        </div>

        <div className="space-y-2.5 p-5">
          {report && (
            <div className="rounded-md border border-[#27272A] bg-[#09090B] px-3 py-2 text-[11px] text-[#A1A1AA]">
              <span className="text-[#71717A]">Toolchain Folder: </span>
              <span className="studio-mono text-[#E4E4E7]">{report.defaultToolchainDir}</span>
            </div>
          )}

          {tools.map((t) => (
            <div
              key={t.name}
              className="flex items-start justify-between gap-3 rounded-lg border border-[#27272A] bg-[#09090B] px-3.5 py-2.5"
            >
              <div className="flex items-start gap-2.5 min-w-0">
                {t.found ? (
                  <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
                ) : (
                  <XCircle className="mt-0.5 h-4 w-4 shrink-0 text-amber-400" />
                )}
                <div className="min-w-0">
                  <div className="text-xs font-medium text-white">{t.name}</div>
                  <div className="truncate text-[11px] text-[#71717A] studio-mono">
                    {t.path || t.hint || 'Not detected'}
                  </div>
                </div>
              </div>
              {t.version && (
                <span className="shrink-0 rounded border border-[#27272A] bg-[#141417] px-2 py-0.5 text-[10px] studio-mono text-[#D4D4D8]">
                  {t.version}
                </span>
              )}
            </div>
          ))}

          <div className="rounded-lg border border-[#27272A] bg-[#141417] p-3 text-[11px] text-[#A1A1AA] leading-relaxed">
            <strong className="text-white">4 GB RAM Mode:</strong> Gradle builds run with{' '}
            <code className="studio-mono text-[#E4E4E7]">-Xmx1024m</code> and SerialGC, and{' '}
            <strong className="text-white">LNReader (.js)</strong> plugins export without the Android SDK.
          </div>
        </div>
      </div>
    </div>
  );
}
