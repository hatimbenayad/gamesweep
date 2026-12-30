import { useState } from "react";
import { ArchiveRestore, FolderArchive, Trash2, X, AlertTriangle, Clock, RotateCcw } from "lucide-react";
import type { QuarantineEntry, QuarantineStatus } from "../types";
import { CATEGORY_META, categoryLabel, formatBytes, formatIsoTimestamp, launcherLabel } from "../lib/format";

interface QuarantinePanelProps {
  open: boolean;
  status: QuarantineStatus | null;
  loading: boolean;
  busyId: string | null;
  onClose: () => void;
  onRestore: (id: string) => Promise<void> | void;
  onPurge: (id: string) => Promise<void> | void;
  onRefresh: () => Promise<void> | void;
}

export function QuarantinePanel({
  open,
  status,
  loading,
  busyId,
  onClose,
  onRestore,
  onPurge,
  onRefresh,
}: QuarantinePanelProps) {
  const [confirmPurgeId, setConfirmPurgeId] = useState<string | null>(null);

  if (!open) return null;

  const entries = status?.entries ?? [];
  const totalBytes = status?.totalBytes ?? 0;

  const handlePurgeClick = async (id: string) => {
    if (confirmPurgeId !== id) {
      setConfirmPurgeId(id);
      return;
    }
    setConfirmPurgeId(null);
    await onPurge(id);
  };

  return (
    <div className="fixed inset-0 z-40" aria-modal="true" role="dialog" aria-label="Quarantine & Restore">
      <div className="absolute inset-0 bg-black/50 backdrop-blur-[2px]" onClick={onClose} />
      <div className="absolute top-0 right-0 h-full w-full max-w-[720px] bg-[#0f0f12] border-l border-zinc-800/80 shadow-2xl flex flex-col">
        {/* Header */}
        <div className="px-5 py-4 border-b border-zinc-800/80 flex items-start justify-between gap-4">
          <div className="min-w-0">
            <div className="flex items-center gap-2">
              <div className="w-8 h-8 rounded-lg bg-emerald-500/10 border border-emerald-500/20 flex items-center justify-center text-emerald-400">
                <FolderArchive size={16} />
              </div>
              <div>
                <h2 className="text-[15px] font-semibold text-zinc-100 tracking-tight">Quarantine &amp; Restore</h2>
                <p className="text-[11px] text-zinc-500">
                  Items moved by GameSweep stay here until you restore or permanently purge them.
                </p>
              </div>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="p-1.5 rounded-md text-zinc-500 hover:text-zinc-200 hover:bg-zinc-800/70 transition-colors"
            aria-label="Close quarantine panel"
          >
            <X size={16} />
          </button>
        </div>

        {/* Summary */}
        <div className="px-5 py-3 border-b border-zinc-800/60 bg-[#111114] flex flex-wrap items-center gap-4">
          <div>
            <p className="text-[10px] uppercase tracking-[0.06em] text-zinc-500">Quarantine Folder</p>
            <p className="text-[11px] text-zinc-300 font-mono mt-0.5 truncate max-w-[440px]" title={status?.quarantineDir ?? ""}>
              {status?.quarantineDir || "—"}
            </p>
          </div>
          <div className="ml-auto flex items-center gap-4">
            <div className="text-right">
              <p className="text-[10px] uppercase tracking-[0.06em] text-zinc-500">Quarantined</p>
              <p className="text-[13px] text-zinc-100 font-medium mono-num mt-0.5">
                {formatBytes(totalBytes)} <span className="text-zinc-500 font-normal">({entries.length})</span>
              </p>
            </div>
            <button
              type="button"
              onClick={() => void onRefresh()}
              className="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-md border border-zinc-700/80 bg-zinc-800/30 text-zinc-300 text-[11px] hover:bg-zinc-800/60 transition-colors"
            >
              <RotateCcw size={12} className={loading ? "animate-sweep-spin" : ""} />
              Refresh
            </button>
          </div>
        </div>

        {/* List */}
        <div className="flex-1 overflow-auto">
          {loading && entries.length === 0 ? (
            <div className="px-6 py-16 text-center text-sm text-zinc-500">Loading quarantine…</div>
          ) : entries.length === 0 ? (
            <div className="px-6 py-16 text-center">
              <div className="mx-auto w-12 h-12 rounded-xl bg-zinc-800/40 border border-zinc-800 flex items-center justify-center text-zinc-600 mb-4">
                <FolderArchive size={20} />
              </div>
              <p className="text-sm text-zinc-300 font-medium">Quarantine is empty</p>
              <p className="text-[11px] text-zinc-500 mt-1 max-w-[320px] mx-auto leading-relaxed">
                When you clean items in Quarantine mode, they’ll appear here so you can restore them with one click.
              </p>
            </div>
          ) : (
            <ul className="divide-y divide-zinc-800/60">
              {entries.map((entry) => (
                <QuarantineRow
                  key={entry.id}
                  entry={entry}
                  busy={busyId === entry.id}
                  confirmPurge={confirmPurgeId === entry.id}
                  onRestore={() => void onRestore(entry.id)}
                  onPurge={() => void handlePurgeClick(entry.id)}
                  onCancelPurge={() => setConfirmPurgeId(null)}
                />
              ))}
            </ul>
          )}
        </div>

        <div className="px-5 py-3 border-t border-zinc-800/70 bg-[#0c0c0f] text-[10px] text-zinc-500 flex items-center gap-2">
          <AlertTriangle size={11} className="text-amber-400/80" />
          <span>
            <span className="text-zinc-400">Restore</span> puts files back at their original path.{" "}
            <span className="text-zinc-400">Purge</span> permanently deletes the quarantined copy.
          </span>
        </div>
      </div>
    </div>
  );
}

function QuarantineRow({
  entry,
  busy,
  confirmPurge,
  onRestore,
  onPurge,
  onCancelPurge,
}: {
  entry: QuarantineEntry;
  busy: boolean;
  confirmPurge: boolean;
  onRestore: () => void;
  onPurge: () => void;
  onCancelPurge: () => void;
}) {
  const meta = CATEGORY_META[entry.category];
  return (
    <li className="px-5 py-4 hover:bg-zinc-900/30 transition-colors">
      <div className="flex items-start justify-between gap-4">
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2 min-w-0">
            <p className="text-[13px] text-zinc-100 font-medium truncate">{entry.name}</p>
            {entry.saveShieldLocked && (
              <span className="inline-flex items-center px-1.5 py-0.5 rounded text-[9px] border border-amber-500/35 bg-amber-500/10 text-amber-300 whitespace-nowrap">
                Save-shielded
              </span>
            )}
          </div>
          <div className="mt-1 flex flex-wrap items-center gap-1.5">
            <span className="inline-flex items-center px-1.5 py-0.5 rounded text-[10px] border border-zinc-700/80 bg-zinc-800/50 text-zinc-300">
              {launcherLabel(entry.launcher)}
            </span>
            <span
              className="inline-flex items-center px-1.5 py-0.5 rounded text-[10px] border"
              style={{ color: meta.color, borderColor: `${meta.color}55`, backgroundColor: `${meta.color}10` }}
            >
              {categoryLabel(entry.category)}
            </span>
            <span className="inline-flex items-center gap-1 text-[10px] text-zinc-500">
              <Clock size={10} />
              {formatIsoTimestamp(entry.quarantinedAt)}
            </span>
          </div>
          <p className="mt-1.5 text-[10px] text-zinc-500 font-mono truncate" title={entry.originalPath}>
            <span className="text-zinc-600">Original:</span> {entry.originalPath}
          </p>
          <p className="mt-0.5 text-[10px] text-zinc-600 font-mono truncate" title={entry.quarantinePath}>
            <span className="text-zinc-700">Quarantine:</span> {entry.quarantinePath}
          </p>
        </div>

        <div className="flex flex-col items-end gap-2 flex-shrink-0">
          <span className="mono-num text-[13px] text-zinc-100">{formatBytes(entry.sizeBytes)}</span>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onRestore}
              disabled={busy}
              className="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-md border border-emerald-500/30 bg-emerald-500/10 text-emerald-300 text-[11px] font-medium hover:bg-emerald-500/15 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
              title="Restore this item to its original location"
            >
              <ArchiveRestore size={12} />
              {busy ? "Working…" : "1-Click Restore"}
            </button>

            {confirmPurge ? (
              <div className="inline-flex items-center gap-1">
                <button
                  type="button"
                  onClick={onPurge}
                  disabled={busy}
                  className="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-md border border-rose-500/40 bg-rose-500/15 text-rose-200 text-[11px] font-medium hover:bg-rose-500/20 disabled:opacity-50 transition-colors"
                  title="Permanently delete this quarantined item"
                >
                  <Trash2 size={12} />
                  Confirm Purge
                </button>
                <button
                  type="button"
                  onClick={onCancelPurge}
                  disabled={busy}
                  className="px-2 py-1.5 rounded-md border border-zinc-700/80 bg-transparent text-zinc-400 text-[11px] hover:text-zinc-200 hover:bg-zinc-800/50 transition-colors"
                >
                  Cancel
                </button>
              </div>
            ) : (
              <button
                type="button"
                onClick={onPurge}
                disabled={busy}
                className="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-md border border-zinc-700/80 bg-zinc-800/20 text-zinc-300 text-[11px] hover:bg-rose-500/10 hover:border-rose-500/30 hover:text-rose-200 disabled:opacity-50 transition-colors"
                title="Permanently delete this quarantined item (two-step)"
              >
                <Trash2 size={12} />
                Purge
              </button>
            )}
          </div>
          {confirmPurge && (
            <p className="text-[10px] text-rose-300/90">This permanently deletes the quarantined copy.</p>
          )}
        </div>
      </div>
    </li>
  );
}
