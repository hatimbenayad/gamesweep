import { AlertTriangle, ArchiveRestore, ShieldAlert, Trash2, X } from "lucide-react";
import type { CandidateItem, CleanMode } from "../types";
import { formatBytes } from "../lib/format";

interface ConfirmCleanModalProps {
  open: boolean;
  items: CandidateItem[];
  mode: CleanMode;
  unlockedShieldedIds: Set<string>;
  busy: boolean;
  onCancel: () => void;
  onConfirm: () => void;
}

export function ConfirmCleanModal({
  open,
  items,
  mode,
  unlockedShieldedIds,
  busy,
  onCancel,
  onConfirm,
}: ConfirmCleanModalProps) {
  if (!open) return null;

  const totalBytes = items.reduce((s, i) => s + i.sizeBytes, 0);
  const unlockedShielded = items.filter((i) => i.saveShield.locked && unlockedShieldedIds.has(i.id));
  const modeLabel =
    mode === "quarantine" ? "GameSweep Quarantine — 1-Click Restore" : "OS Recycle Bin / Trash";
  const ModeIcon = mode === "quarantine" ? ArchiveRestore : Trash2;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4" aria-modal="true" role="dialog">
      <div className="absolute inset-0 bg-black/60 backdrop-blur-[2px]" onClick={busy ? undefined : onCancel} />
      <div className="relative w-full max-w-[620px] rounded-xl border border-zinc-800/80 bg-[#111114] shadow-2xl overflow-hidden">
        <div className="px-5 py-4 border-b border-zinc-800/80 flex items-start justify-between gap-4">
          <div className="flex items-start gap-3">
            <div
              className={`mt-0.5 w-9 h-9 rounded-lg flex items-center justify-center border ${
                mode === "quarantine"
                  ? "bg-emerald-500/10 border-emerald-500/20 text-emerald-400"
                  : "bg-zinc-800/60 border-zinc-700/70 text-zinc-200"
              }`}
            >
              <ModeIcon size={16} />
            </div>
            <div>
              <h2 className="text-[15px] font-semibold text-zinc-100 tracking-tight">Confirm Cleanup</h2>
              <p className="text-[11px] text-zinc-500 mt-0.5">
                Review what will be cleaned. This action only affects the items listed below.
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={onCancel}
            disabled={busy}
            className="p-1.5 rounded-md text-zinc-500 hover:text-zinc-200 hover:bg-zinc-800/70 disabled:opacity-50 transition-colors"
            aria-label="Close"
          >
            <X size={16} />
          </button>
        </div>

        <div className="px-5 py-4 space-y-4">
          <div className="grid grid-cols-3 gap-3">
            <Metric label="Items to clean" value={String(items.length)} />
            <Metric label="Total size" value={formatBytes(totalBytes)} mono />
            <div className="rounded-lg border border-zinc-800/80 bg-[#0c0c0f] px-3 py-2.5">
              <p className="text-[10px] uppercase tracking-[0.06em] text-zinc-500">Mode</p>
              <p className="mt-1 text-[12px] text-zinc-100 leading-snug">{modeLabel}</p>
            </div>
          </div>

          {mode === "quarantine" ? (
            <div className="rounded-lg border border-emerald-500/20 bg-emerald-500/[0.06] px-3 py-2.5 text-[11px] text-emerald-100/90 flex items-start gap-2">
              <ArchiveRestore size={14} className="text-emerald-400 mt-0.5 flex-shrink-0" />
              <p>
                Items will be moved to the <span className="font-medium text-emerald-200">GameSweep Quarantine</span>. You can restore them
                with 1 click from the Quarantine panel.
              </p>
            </div>
          ) : (
            <div className="rounded-lg border border-zinc-700/70 bg-zinc-800/20 px-3 py-2.5 text-[11px] text-zinc-300 flex items-start gap-2">
              <Trash2 size={14} className="text-zinc-300 mt-0.5 flex-shrink-0" />
              <p>
                Items will be sent to the <span className="font-medium text-zinc-100">OS Recycle Bin / Trash</span>. Restore is handled by your OS,
                not by GameSweep.
              </p>
            </div>
          )}

          {unlockedShielded.length > 0 && (
            <div className="rounded-lg border border-amber-500/30 bg-amber-500/[0.07] px-3 py-3">
              <div className="flex items-start gap-2">
                <AlertTriangle size={15} className="text-amber-400 mt-0.5 flex-shrink-0" />
                <div className="min-w-0">
                  <p className="text-[12px] font-medium text-amber-200">
                    Warning: {unlockedShielded.length} save-shielded item{unlockedShielded.length === 1 ? "" : "s"} manually unlocked
                  </p>
                  <p className="text-[11px] text-amber-100/80 mt-1 leading-relaxed">
                    These items contained save indicators and were locked by default. You explicitly unlocked them for cleaning.
                    Make sure you have backups before proceeding.
                  </p>
                  <ul className="mt-2 space-y-1.5 max-h-28 overflow-auto pr-1">
                    {unlockedShielded.map((item) => (
                      <li key={item.id} className="text-[10px] text-amber-100/85 flex items-start gap-1.5 min-w-0">
                        <ShieldAlert size={10} className="mt-0.5 flex-shrink-0 text-amber-300" />
                        <span className="truncate">
                          <span className="text-amber-100">{item.name}</span>
                          <span className="text-amber-200/60"> — </span>
                          <span className="font-mono text-amber-200/70 truncate">{item.path}</span>
                        </span>
                      </li>
                    ))}
                  </ul>
                </div>
              </div>
            </div>
          )}

          <div className="rounded-lg border border-zinc-800/80 bg-[#0c0c0f]">
            <div className="px-3 py-2 border-b border-zinc-800/70 flex items-center justify-between">
              <p className="text-[10px] uppercase tracking-[0.06em] text-zinc-500">Selected items</p>
              <p className="text-[10px] text-zinc-500 mono-num">{items.length} items</p>
            </div>
            <div className="max-h-44 overflow-auto divide-y divide-zinc-800/50">
              {items.map((item) => (
                <div key={item.id} className="px-3 py-2 flex items-center justify-between gap-3">
                  <div className="min-w-0">
                    <p className="text-[11px] text-zinc-200 truncate">
                      {item.name}
                      {item.saveShield.locked && unlockedShieldedIds.has(item.id) && (
                        <span className="ml-2 text-[9px] text-amber-300/90">(save-shield override)</span>
                      )}
                    </p>
                    <p className="text-[10px] text-zinc-600 font-mono truncate" title={item.path}>
                      {item.path}
                    </p>
                  </div>
                  <span className="mono-num text-[11px] text-zinc-300 flex-shrink-0">{formatBytes(item.sizeBytes)}</span>
                </div>
              ))}
            </div>
          </div>
        </div>

        <div className="px-5 py-4 border-t border-zinc-800/80 bg-[#0c0c0f] flex items-center justify-between gap-3">
          <p className="text-[10px] text-zinc-500">
            {mode === "quarantine"
              ? "Quarantined items can be restored from the Quarantine panel."
              : "Recycle Bin / Trash retention depends on your OS settings."}
          </p>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onCancel}
              disabled={busy}
              className="px-3 py-2 rounded-md border border-zinc-700/80 bg-transparent text-zinc-300 text-[12px] hover:bg-zinc-800/60 disabled:opacity-50 transition-colors"
            >
              Cancel
            </button>
            <button
              type="button"
              onClick={onConfirm}
              disabled={busy || items.length === 0}
              className="inline-flex items-center gap-2 px-3.5 py-2 rounded-md border border-emerald-500/30 bg-emerald-500/15 text-emerald-200 text-[12px] font-medium hover:bg-emerald-500/20 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
            >
              {busy ? (
                <>
                  <span className="inline-block w-3.5 h-3.5 border-2 border-emerald-300/30 border-t-emerald-300 rounded-full animate-sweep-spin" />
                  Cleaning…
                </>
              ) : (
                <>
                  <ModeIcon size={14} />
                  {mode === "quarantine" ? "Move to Quarantine" : "Move to Recycle Bin"}
                </>
              )}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}

function Metric({ label, value, mono }: { label: string; value: string; mono?: boolean }) {
  return (
    <div className="rounded-lg border border-zinc-800/80 bg-[#0c0c0f] px-3 py-2.5">
      <p className="text-[10px] uppercase tracking-[0.06em] text-zinc-500">{label}</p>
      <p className={`mt-1 text-[16px] text-zinc-100 font-semibold tracking-tight ${mono ? "mono-num" : ""}`}>{value}</p>
    </div>
  );
}
