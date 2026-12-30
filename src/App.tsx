import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  FolderOpen,
  FolderPlus,
  HardDrive,
  Loader2,
  RefreshCw,
  Shield,
  ShieldAlert,
  Sparkles,
  Trash2,
  X,
} from "lucide-react";
import { Treemap } from "./components/Treemap";
import { CandidateList } from "./components/CandidateList";
import { QuarantinePanel } from "./components/QuarantinePanel";
import { ConfirmCleanModal } from "./components/ConfirmCleanModal";
import type {
  CleanCategory,
  CleanMode,
  CleanResult,
  DetectedLauncher,
  QuarantineStatus,
  ScanSummary,
} from "./types";
import {
  cleanItems,
  detectLaunchers,
  isTauriRuntime,
  listQuarantine,
  pickCustomDirectory,
  purgeQuarantineItem,
  restoreQuarantineItem,
  scanStorage,
  toCleanTarget,
} from "./lib/tauri";
import { CATEGORY_META, formatBytes, formatGb, launcherLabel, sumBytes } from "./lib/format";

type Notice = { kind: "success" | "error" | "info"; message: string };

const CATEGORY_ORDER: CleanCategory[] = [
  "orphanedGameFolder",
  "leftoverMod",
  "deadShaderCache",
  "orphanedCompatdata",
];

export default function App() {
  const tauri = isTauriRuntime();

  // Scan / data
  const [launchers, setLaunchers] = useState<DetectedLauncher[]>([]);
  const [scan, setScan] = useState<ScanSummary | null>(null);
  const [scanning, setScanning] = useState(false);
  const [scanError, setScanError] = useState<string | null>(null);
  const [lastScanMs, setLastScanMs] = useState<number | null>(null);

  // Custom folders
  const [customFolders, setCustomFolders] = useState<string[]>([]);
  const [customFolderInput, setCustomFolderInput] = useState("");

  // Selection / UI state
  const [selectedIds, setSelectedIds] = useState<Set<string>>(new Set());
  const [unlockedShieldIds, setUnlockedShieldIds] = useState<Set<string>>(new Set());
  const [activeCategory, setActiveCategory] = useState<CleanCategory | "all">("all");
  const [focusedId, setFocusedId] = useState<string | null>(null);
  const [cleanMode, setCleanMode] = useState<CleanMode>("quarantine");

  // Quarantine
  const [quarantineOpen, setQuarantineOpen] = useState(false);
  const [quarantineStatus, setQuarantineStatus] = useState<QuarantineStatus | null>(null);
  const [quarantineLoading, setQuarantineLoading] = useState(false);
  const [quarantineBusyId, setQuarantineBusyId] = useState<string | null>(null);

  // Clean
  const [confirmOpen, setConfirmOpen] = useState(false);
  const [cleaning, setCleaning] = useState(false);
  const [lastCleanResult, setLastCleanResult] = useState<CleanResult | null>(null);

  // Reclaimed counter (animated)
  const [reclaimedBytes, setReclaimedBytes] = useState(0);
  const [displayReclaimedBytes, setDisplayReclaimedBytes] = useState(0);
  const displayRef = useRef(0);
  const rafRef = useRef<number | null>(null);

  // Notice
  const [notice, setNotice] = useState<Notice | null>(null);
  const noticeTimerRef = useRef<number | null>(null);

  const showNotice = useCallback((next: Notice) => {
    setNotice(next);
    if (noticeTimerRef.current) window.clearTimeout(noticeTimerRef.current);
    noticeTimerRef.current = window.setTimeout(() => setNotice(null), 4200);
  }, []);

  useEffect(() => {
    return () => {
      if (noticeTimerRef.current) window.clearTimeout(noticeTimerRef.current);
      if (rafRef.current) cancelAnimationFrame(rafRef.current);
    };
  }, []);

  // Animated reclaimed counter
  useEffect(() => {
    const target = reclaimedBytes;
    const start = displayRef.current;
    if (start === target) return;
    if (rafRef.current) cancelAnimationFrame(rafRef.current);
    const duration = Math.min(1400, Math.max(450, Math.abs(target - start) / (1024 * 1024 * 20)));
    const t0 = performance.now();
    const tick = (now: number) => {
      const p = Math.min(1, (now - t0) / duration);
      // easeOutCubic
      const eased = 1 - Math.pow(1 - p, 3);
      const value = Math.round(start + (target - start) * eased);
      displayRef.current = value;
      setDisplayReclaimedBytes(value);
      if (p < 1) {
        rafRef.current = requestAnimationFrame(tick);
      } else {
        displayRef.current = target;
        setDisplayReclaimedBytes(target);
        rafRef.current = null;
      }
    };
    rafRef.current = requestAnimationFrame(tick);
  }, [reclaimedBytes]);

  // Derived data
  const items = scan?.items ?? [];

  const categories = useMemo(() => {
    // Always show all 4 categories in stable order, merging scan data.
    const byCat = new Map(scan?.categories?.map((c) => [c.category, c]) ?? []);
    return CATEGORY_ORDER.map((cat) => {
      const found = byCat.get(cat);
      return (
        found ?? {
          category: cat,
          label: CATEGORY_META[cat].label,
          totalBytes: 0,
          itemCount: 0,
        }
      );
    });
  }, [scan]);

  const selectedItems = useMemo(
    () => items.filter((i) => selectedIds.has(i.id)),
    [items, selectedIds],
  );
  const selectedBytes = useMemo(() => sumBytes(selectedItems), [selectedItems]);
  const safeToCleanBytes = useMemo(
    () => items.filter((i) => !i.saveShield.locked).reduce((s, i) => s + i.sizeBytes, 0),
    [items],
  );
  const shieldedItems = useMemo(() => items.filter((i) => i.saveShield.locked), [items]);
  const shieldedBytes = useMemo(() => sumBytes(shieldedItems), [shieldedItems]);

  const unlockedShieldedSelected = useMemo(
    () => selectedItems.filter((i) => i.saveShield.locked && unlockedShieldIds.has(i.id)),
    [selectedItems, unlockedShieldIds],
  );

  // Keep selection/unlocks valid when items change.
  useEffect(() => {
    const valid = new Set(items.map((i) => i.id));
    setSelectedIds((prev) => {
      const next = new Set<string>();
      for (const id of prev) if (valid.has(id)) next.add(id);
      return next.size === prev.size ? prev : next;
    });
    setUnlockedShieldIds((prev) => {
      const next = new Set<string>();
      for (const id of prev) if (valid.has(id)) next.add(id);
      return next.size === prev.size ? prev : next;
    });
    if (focusedId && !valid.has(focusedId)) setFocusedId(null);
  }, [items, focusedId]);

  const refreshQuarantine = useCallback(async () => {
    setQuarantineLoading(true);
    try {
      const status = await listQuarantine();
      setQuarantineStatus(status);
    } catch (err) {
      console.error(err);
      showNotice({ kind: "error", message: `Failed to load quarantine: ${toMessage(err)}` });
    } finally {
      setQuarantineLoading(false);
    }
  }, [showNotice]);

  // Initial load: detect launchers + quarantine status, then auto-scan so the UI populates on launch.
  useEffect(() => {
    void (async () => {
      try {
        const [l, q] = await Promise.all([detectLaunchers(), listQuarantine()]);
        setLaunchers(l);
        setQuarantineStatus(q);
      } catch (err) {
        console.error(err);
        // Non-fatal; user can still scan.
        showNotice({ kind: "error", message: `Startup check failed: ${toMessage(err)}` });
      }
      // Auto-scan on startup (silent) so treemap and candidate list populate right away.
      void runScan({ silent: true });
    })();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const runScan = useCallback(
    async (opts?: { silent?: boolean }) => {
      setScanning(true);
      setScanError(null);
      const started = performance.now();
      try {
        const result = await scanStorage({
          customFolders,
          includeSteam: true,
          includeEpic: true,
          includeGog: true,
        });
        setScan(result);
        setLastScanMs(Math.round(performance.now() - started));
        // Also refresh launcher list in case scan enriched it.
        if (result.launchers?.length) {
          // Merge: keep detected flags from scan result; preserve any custom pills already known.
          setLaunchers((prev) => {
            const byKindRoot = new Map<string, DetectedLauncher>();
            for (const l of prev) byKindRoot.set(`${l.kind}:${l.rootPath}`, l);
            for (const l of result.launchers) byKindRoot.set(`${l.kind}:${l.rootPath}`, l);
            // keep stable ordering: steam/epic/gog/custom
            const order: Record<string, number> = { steam: 0, epic: 1, gog: 2, custom: 3 };
            return Array.from(byKindRoot.values()).sort((a, b) => (order[a.kind] ?? 9) - (order[b.kind] ?? 9));
          });
        }

        // Default selection: select safe items that are selectedByDefault, preserve manual choices when possible.
        setSelectedIds((prev) => {
          const valid = new Set(result.items.map((i) => i.id));
          const kept = new Set<string>();
          for (const id of prev) if (valid.has(id)) kept.add(id);
          // If nothing kept (fresh scan), apply defaults.
          if (kept.size === 0) {
            for (const item of result.items) {
              if (item.selectedByDefault && !item.saveShield.locked) kept.add(item.id);
            }
          }
          // Never keep locked-un-unlocked selections.
          for (const item of result.items) {
            if (item.saveShield.locked && !unlockedShieldIds.has(item.id)) kept.delete(item.id);
          }
          return kept;
        });

        if (!opts?.silent) {
          showNotice({
            kind: "success",
            message: `Scan complete — ${result.items.length} item${result.items.length === 1 ? "" : "s"} found (${formatBytes(result.totalReclaimableBytes)} reclaimable).`,
          });
        }
      } catch (err) {
        console.error(err);
        const msg = toMessage(err);
        setScanError(msg);
        showNotice({ kind: "error", message: `Scan failed: ${msg}` });
      } finally {
        setScanning(false);
      }
    },
    [customFolders, showNotice, unlockedShieldIds],
  );

  const handlePickFolder = async () => {
    try {
      const picked = await pickCustomDirectory();
      if (!picked) return;
      addCustomFolder(picked);
    } catch (err) {
      console.error(err);
      showNotice({ kind: "error", message: `Could not open folder picker: ${toMessage(err)}` });
    }
  };

  const addCustomFolder = (raw: string) => {
    const value = raw.trim();
    if (!value) return;
    setCustomFolders((prev) => {
      const exists = prev.some((p) => p.toLowerCase() === value.toLowerCase());
      if (exists) return prev;
      return [...prev, value];
    });
    setCustomFolderInput("");
  };

  const removeCustomFolder = (folder: string) => {
    setCustomFolders((prev) => prev.filter((f) => f !== folder));
  };

  const handleToggleSelect = (id: string) => {
    const item = items.find((i) => i.id === id);
    if (!item) return;
    if (item.saveShield.locked && !unlockedShieldIds.has(id)) return; // enforced
    setSelectedIds((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const handleSelectAllSafe = () => {
    setSelectedIds((prev) => {
      const next = new Set(prev);
      for (const item of items) {
        if (activeCategory !== "all" && item.category !== activeCategory) continue;
        if (!item.saveShield.locked) next.add(item.id);
      }
      return next;
    });
  };

  const handleDeselectAll = () => {
    if (activeCategory === "all") {
      setSelectedIds(new Set());
      return;
    }
    setSelectedIds((prev) => {
      const next = new Set(prev);
      for (const item of items) {
        if (item.category === activeCategory) next.delete(item.id);
      }
      return next;
    });
  };

  const handleUnlockShield = (id: string) => {
    const item = items.find((i) => i.id === id);
    if (!item || !item.saveShield.locked) return;
    // Explicit unlock action. We mark it unlocked but do NOT auto-select; user must opt in.
    setUnlockedShieldIds((prev) => {
      const next = new Set(prev);
      next.add(id);
      return next;
    });
    showNotice({
      kind: "info",
      message: `"${item.name}" unlocked for manual cleaning. Review carefully before selecting.`,
    });
  };

  const handleFocusItem = (id: string) => {
    setFocusedId(id);
  };

  const openConfirmClean = () => {
    if (selectedItems.length === 0) {
      showNotice({ kind: "info", message: "Select at least one safe item to clean." });
      return;
    }
    // Safety: ensure no locked-un-unlocked items are selected.
    const illegal = selectedItems.find((i) => i.saveShield.locked && !unlockedShieldIds.has(i.id));
    if (illegal) {
      showNotice({ kind: "error", message: `"${illegal.name}" is save-shielded and must be unlocked before cleaning.` });
      return;
    }
    setConfirmOpen(true);
  };

  const executeClean = async () => {
    if (selectedItems.length === 0) return;
    setCleaning(true);
    try {
      const targets = selectedItems.map((item) =>
        toCleanTarget(item, item.saveShield.locked && unlockedShieldIds.has(item.id)),
      );
      const result = await cleanItems({ items: targets, mode: cleanMode });
      setLastCleanResult(result);
      setConfirmOpen(false);

      // Update reclaimed counter by actual reclaimed bytes.
      if (result.reclaimedBytes > 0) {
        setReclaimedBytes((prev) => prev + result.reclaimedBytes);
      }

      // Refresh quarantine status and scan to reflect reality.
      await Promise.all([refreshQuarantine(), runScan({ silent: true })]);

      // Clear selections that were cleaned.
      setSelectedIds(new Set());
      // Keep unlocks only for items that still exist (runScan will resync via effect too).

      const failureNote = result.failures.length > 0 ? ` ${result.failures.length} item(s) failed.` : "";
      showNotice({
        kind: result.failures.length > 0 ? "info" : "success",
        message: `Cleaned ${result.cleanedCount} item${result.cleanedCount === 1 ? "" : "s"} and reclaimed ${formatBytes(result.reclaimedBytes)}.${failureNote}`,
      });
    } catch (err) {
      console.error(err);
      showNotice({ kind: "error", message: `Clean failed: ${toMessage(err)}` });
    } finally {
      setCleaning(false);
    }
  };

  const handleRestore = async (id: string) => {
    setQuarantineBusyId(id);
    try {
      const restored = await restoreQuarantineItem(id);
      // Decrement reclaimed total appropriately (clamped) since the bytes are back.
      setReclaimedBytes((prev) => Math.max(0, prev - restored.sizeBytes));
      await Promise.all([refreshQuarantine(), runScan({ silent: true })]);
      showNotice({ kind: "success", message: `Restored "${restored.name}" to its original location.` });
    } catch (err) {
      console.error(err);
      showNotice({ kind: "error", message: `Restore failed: ${toMessage(err)}` });
    } finally {
      setQuarantineBusyId(null);
    }
  };

  const handlePurge = async (id: string) => {
    setQuarantineBusyId(id);
    const entryName = quarantineStatus?.entries.find((e) => e.id === id)?.name ?? "item";
    try {
      const purgedBytes = await purgeQuarantineItem(id);
      await refreshQuarantine();
      // Purging quarantined item does NOT change reclaimedBytes (it was already reclaimed).
      showNotice({
        kind: "success",
        message: `Purged "${entryName}" (${formatBytes(purgedBytes)}) from quarantine.`,
      });
    } catch (err) {
      console.error(err);
      showNotice({ kind: "error", message: `Purge failed: ${toMessage(err)}` });
    } finally {
      setQuarantineBusyId(null);
    }
  };

  const openQuarantine = async () => {
    setQuarantineOpen(true);
    await refreshQuarantine();
  };

  const onToggleCategory = (category: CleanCategory | "all") => {
    setActiveCategory((prev) => (prev === category ? "all" : category));
  };

  // Keyboard escape closes panels
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        if (confirmOpen && !cleaning) setConfirmOpen(false);
        else if (quarantineOpen) setQuarantineOpen(false);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [confirmOpen, quarantineOpen, cleaning]);

  const totalReclaimableBytes = scan?.totalReclaimableBytes ?? sumBytes(items);

  return (
    <div className="h-full min-h-screen bg-[#09090b] text-zinc-100 flex flex-col overflow-hidden">
      {/* Top bar */}
      <header className="flex-shrink-0 border-b border-zinc-800/80 bg-[#09090b]/95 backdrop-blur-sm">
        <div className="px-5 py-3 flex items-center justify-between gap-4">
          <div className="flex items-center gap-3 min-w-0">
            <div className="w-9 h-9 rounded-xl bg-emerald-500/10 border border-emerald-500/20 flex items-center justify-center text-emerald-400 flex-shrink-0">
              <Shield size={18} strokeWidth={1.8} />
            </div>
            <div className="min-w-0">
              <div className="flex items-center gap-2">
                <h1 className="text-[17px] font-semibold tracking-tight text-zinc-50">GameSweep</h1>
                <span className="text-[10px] px-1.5 py-0.5 rounded border border-zinc-800 text-zinc-500 uppercase tracking-[0.08em]">
                  Local-only
                </span>
                {!tauri && (
                  <span className="text-[10px] px-1.5 py-0.5 rounded border border-sky-500/30 bg-sky-500/10 text-sky-300">
                    Browser Preview Mode
                  </span>
                )}
              </div>
              <p className="text-[11px] text-zinc-500 mt-0.5 truncate">
                Recover wasted storage from old game installs, mods, shader caches, and compatdata.
              </p>
            </div>
          </div>

          <div className="flex items-center gap-4">
            {/* Space Reclaimed counter */}
            <div className="hidden md:flex items-center gap-3 px-3 py-2 rounded-lg border border-zinc-800/80 bg-[#111114]">
              <div className="w-8 h-8 rounded-md bg-emerald-500/10 border border-emerald-500/20 flex items-center justify-center text-emerald-400">
                <Sparkles size={15} />
              </div>
              <div>
                <p className="text-[10px] uppercase tracking-[0.07em] text-zinc-500 leading-none">Space Reclaimed</p>
                <p className="mt-1 text-[18px] leading-none font-semibold text-emerald-400 mono-num">
                  {formatGb(displayReclaimedBytes)}
                </p>
              </div>
            </div>

            <button
              type="button"
              onClick={() => void openQuarantine()}
              className="inline-flex items-center gap-2 px-3 py-2 rounded-lg border border-zinc-800/80 bg-[#111114] hover:bg-zinc-900/70 hover:border-zinc-700 transition-colors"
              title="Open Quarantine & Restore"
            >
              <FolderOpen size={15} className="text-zinc-300" />
              <span className="text-[12px] text-zinc-200 font-medium">Quarantine &amp; Restore</span>
              <span className="ml-1 inline-flex items-center gap-1 text-[10px] px-1.5 py-0.5 rounded bg-zinc-800 text-zinc-300 border border-zinc-700/70 mono-num">
                {(quarantineStatus?.entries.length ?? 0).toLocaleString()}
                <span className="text-zinc-500">·</span>
                {formatBytes(quarantineStatus?.totalBytes ?? 0)}
              </span>
            </button>
          </div>
        </div>

        {/* Launcher & Custom folder strip */}
        <div className="px-5 py-2.5 border-t border-zinc-800/50 bg-[#0c0c0f] flex flex-wrap items-center gap-3">
          <div className="flex items-center gap-2">
            <span className="text-[10px] uppercase tracking-[0.06em] text-zinc-500 mr-1">Launchers</span>
            <LauncherPills launchers={launchers} />
          </div>

          <div className="h-5 w-px bg-zinc-800/80 mx-1 hidden sm:block" />

          <div className="flex items-center gap-2 flex-1 min-w-[280px]">
            <span className="text-[10px] uppercase tracking-[0.06em] text-zinc-500 mr-1 whitespace-nowrap">Custom Folders</span>
            <div className="flex items-center gap-2 flex-1 min-w-0">
              <div className="flex items-center gap-1.5 min-w-0 flex-1">
                {customFolders.map((folder) => (
                  <span
                    key={folder}
                    className="inline-flex items-center gap-1.5 max-w-[260px] px-2 py-1 rounded-md border border-zinc-700/70 bg-zinc-800/40 text-[10px] text-zinc-300"
                    title={folder}
                  >
                    <HardDrive size={10} className="text-zinc-400 flex-shrink-0" />
                    <span className="truncate font-mono">{folder}</span>
                    <button
                      type="button"
                      onClick={() => removeCustomFolder(folder)}
                      className="p-0.5 rounded hover:bg-zinc-700/70 text-zinc-500 hover:text-zinc-200"
                      aria-label={`Remove ${folder}`}
                    >
                      <X size={10} />
                    </button>
                  </span>
                ))}
                {customFolders.length === 0 && (
                  <span className="text-[10px] text-zinc-600">No custom folders added</span>
                )}
              </div>

              <div className="flex items-center gap-1.5 ml-auto">
                <input
                  type="text"
                  value={customFolderInput}
                  onChange={(e) => setCustomFolderInput(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") addCustomFolder(customFolderInput);
                  }}
                  placeholder="Add path..."
                  className="w-[180px] bg-[#09090b] border border-zinc-800 rounded-md px-2.5 py-1.5 text-[11px] text-zinc-200 placeholder:text-zinc-600 outline-none focus:border-zinc-600"
                  spellCheck={false}
                />
                <button
                  type="button"
                  onClick={() => addCustomFolder(customFolderInput)}
                  className="px-2 py-1.5 rounded-md border border-zinc-700/80 bg-zinc-800/30 text-zinc-300 text-[11px] hover:bg-zinc-800/60 transition-colors"
                  title="Add custom folder path"
                >
                  Add
                </button>
                <button
                  type="button"
                  onClick={() => void handlePickFolder()}
                  className="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-md border border-zinc-700/80 bg-zinc-800/30 text-zinc-300 text-[11px] hover:bg-zinc-800/60 transition-colors"
                  title="Browse for a custom folder"
                >
                  <FolderPlus size={12} />
                  Browse
                </button>
              </div>
            </div>
          </div>

          <div className="ml-auto flex items-center gap-3">
            {scanning && (
              <span className="inline-flex items-center gap-2 text-[11px] text-zinc-400">
                <Loader2 size={13} className="animate-sweep-spin text-sky-400" />
                Scanning libraries…
                {lastScanMs != null && <span className="text-zinc-600 mono-num">prev {lastScanMs}ms</span>}
              </span>
            )}
            {!scanning && scan && (
              <span className="text-[11px] text-zinc-500">
                Last scan: <span className="text-zinc-400 mono-num">{scan.durationMs}ms</span>
              </span>
            )}
            <button
              type="button"
              onClick={() => void runScan()}
              disabled={scanning}
              className="inline-flex items-center gap-2 px-3.5 py-2 rounded-md bg-zinc-100 text-zinc-950 text-[12px] font-semibold hover:bg-white disabled:opacity-60 disabled:cursor-not-allowed transition-colors"
            >
              {scanning ? <Loader2 size={14} className="animate-sweep-spin" /> : <RefreshCw size={14} />}
              {scanning ? "Scanning..." : "Scan Now"}
            </button>
          </div>
        </div>
      </header>

      {/* Notice */}
      {notice && (
        <div className="px-5 pt-3 flex-shrink-0">
          <div
            className={`rounded-lg border px-3 py-2.5 text-[12px] flex items-start gap-2 ${
              notice.kind === "error"
                ? "bg-rose-500/8 border-rose-500/25 text-rose-200"
                : notice.kind === "success"
                  ? "bg-emerald-500/8 border-emerald-500/25 text-emerald-200"
                  : "bg-sky-500/8 border-sky-500/25 text-sky-200"
            }`}
          >
            {notice.kind === "error" ? (
              <AlertTriangle size={14} className="mt-0.5 flex-shrink-0" />
            ) : notice.kind === "success" ? (
              <CheckCircle2 size={14} className="mt-0.5 flex-shrink-0" />
            ) : (
              <ShieldAlert size={14} className="mt-0.5 flex-shrink-0" />
            )}
            <p className="flex-1 leading-relaxed">{notice.message}</p>
            <button
              type="button"
              onClick={() => setNotice(null)}
              className="p-0.5 rounded hover:bg-white/5 text-current/70 hover:text-current"
              aria-label="Dismiss"
            >
              <X size={13} />
            </button>
          </div>
        </div>
      )}

      {/* Main content */}
      <main className="flex-1 min-h-0 overflow-auto">
        <div className="px-5 py-4 space-y-4 max-w-[1760px] mx-auto">
          {/* Summary cards */}
          <div className="grid grid-cols-2 xl:grid-cols-4 gap-3">
            <SummaryCard
              label="Total Reclaimable"
              value={formatGb(totalReclaimableBytes)}
              sub={`${items.length} leftover item${items.length === 1 ? "" : "s"} detected`}
              icon={<HardDrive size={16} />}
              tone="neutral"
            />
            <SummaryCard
              label="Safe to Clean"
              value={formatGb(safeToCleanBytes)}
              sub="No save indicators detected"
              icon={<CheckCircle2 size={16} />}
              tone="emerald"
            />
            <SummaryCard
              label="Save-Shield Protected"
              value={`${shieldedItems.length} items`}
              sub={`${formatGb(shieldedBytes)} locked by default`}
              icon={<ShieldAlert size={16} />}
              tone="amber"
            />
            <SummaryCard
              label="Space Reclaimed"
              value={formatGb(displayReclaimedBytes)}
              sub={lastCleanResult ? `Last clean: ${lastCleanResult.cleanedCount} item(s)` : "Nothing cleaned this session yet"}
              icon={<Sparkles size={16} />}
              tone="emeraldStrong"
            />
          </div>

          {scanError && (
            <div className="rounded-lg border border-rose-500/25 bg-rose-500/8 px-4 py-3 text-[12px] text-rose-200 flex items-start gap-2">
              <AlertTriangle size={14} className="mt-0.5 flex-shrink-0" />
              <div>
                <p className="font-medium">Scan error</p>
                <p className="text-rose-200/80 mt-0.5">{scanError}</p>
              </div>
            </div>
          )}

          {/* Treemap */}
          <Treemap
            items={items}
            categories={categories}
            activeCategory={activeCategory}
            selectedIds={selectedIds}
            focusedId={focusedId}
            onToggleCategory={onToggleCategory}
            onFocusItem={handleFocusItem}
          />

          {/* Candidate list */}
          <CandidateList
            items={items}
            selectedIds={selectedIds}
            unlockedIds={unlockedShieldIds}
            activeCategory={activeCategory}
            focusedId={focusedId}
            onActiveCategoryChange={setActiveCategory}
            onToggleSelect={handleToggleSelect}
            onSelectAllSafe={handleSelectAllSafe}
            onDeselectAll={handleDeselectAll}
            onUnlockShield={handleUnlockShield}
            onFocusItem={handleFocusItem}
          />

          <div className="h-20" />
        </div>
      </main>

      {/* Sticky bottom action bar */}
      <footer className="flex-shrink-0 border-t border-zinc-800/80 bg-[#0c0c0f]/95 backdrop-blur-sm">
        <div className="px-5 py-3 flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-4 min-w-0">
            <div className="min-w-0">
              <p className="text-[12px] text-zinc-200">
                <span className="font-semibold mono-num text-zinc-100">{selectedItems.length}</span>{" "}
                <span className="text-zinc-400">item{selectedItems.length === 1 ? "" : "s"} selected</span>
                <span className="text-zinc-600 mx-2">•</span>
                <span className="font-semibold mono-num text-zinc-100">{formatBytes(selectedBytes)}</span>
              </p>
              <p className="text-[10px] text-zinc-500 mt-0.5">
                {unlockedShieldedSelected.length > 0 ? (
                  <span className="text-amber-300/90">
                    Includes {unlockedShieldedSelected.length} manually unlocked save-shielded item{unlockedShieldedSelected.length === 1 ? "" : "s"}.
                  </span>
                ) : (
                  "Only selected items will be cleaned. Save-shielded items stay locked unless you unlock them."
                )}
              </p>
            </div>

            <div className="h-8 w-px bg-zinc-800/80 hidden md:block" />

            <div className="flex items-center gap-2">
              <span className="text-[10px] uppercase tracking-[0.06em] text-zinc-500">Clean mode</span>
              <div className="inline-flex items-center rounded-md border border-zinc-800 bg-[#111114] p-0.5">
                <ModeToggle
                  active={cleanMode === "quarantine"}
                  onClick={() => setCleanMode("quarantine")}
                  label="Quarantine"
                  sub="1-click restore"
                />
                <ModeToggle
                  active={cleanMode === "recycleBin"}
                  onClick={() => setCleanMode("recycleBin")}
                  label="Recycle Bin"
                  sub="OS-managed"
                />
              </div>
            </div>
          </div>

          <div className="flex items-center gap-3">
            {lastCleanResult && lastCleanResult.failures.length > 0 && (
              <span className="text-[10px] text-amber-300/90">
                Last clean had {lastCleanResult.failures.length} failure{lastCleanResult.failures.length === 1 ? "" : "s"}.
              </span>
            )}
            <button
              type="button"
              onClick={openConfirmClean}
              disabled={selectedItems.length === 0 || scanning || cleaning}
              className="inline-flex items-center gap-2 px-4 py-2.5 rounded-lg bg-emerald-500 text-[#052e1a] text-[13px] font-semibold hover:bg-emerald-400 disabled:opacity-50 disabled:cursor-not-allowed transition-colors shadow-[0_0_0_1px_rgba(16,185,129,0.25)]"
            >
              <Trash2 size={15} />
              Clean Selected
              <span className="mono-num text-[12px] font-semibold">
                ({selectedItems.length} • {formatBytes(selectedBytes)})
              </span>
            </button>
          </div>
        </div>
      </footer>

      <QuarantinePanel
        open={quarantineOpen}
        status={quarantineStatus}
        loading={quarantineLoading}
        busyId={quarantineBusyId}
        onClose={() => setQuarantineOpen(false)}
        onRestore={handleRestore}
        onPurge={handlePurge}
        onRefresh={refreshQuarantine}
      />

      <ConfirmCleanModal
        open={confirmOpen}
        items={selectedItems}
        mode={cleanMode}
        unlockedShieldedIds={unlockedShieldIds}
        busy={cleaning}
        onCancel={() => !cleaning && setConfirmOpen(false)}
        onConfirm={() => void executeClean()}
      />
    </div>
  );
}

function LauncherPills({ launchers }: { launchers: DetectedLauncher[] }) {
  // Show Steam/Epic/GOG always (detected or not) for clarity, plus any custom detected.
  const byKind = new Map(launchers.map((l) => [l.kind, l]));
  const base: { kind: "steam" | "epic" | "gog"; label: string }[] = [
    { kind: "steam", label: "Steam" },
    { kind: "epic", label: "Epic" },
    { kind: "gog", label: "GOG" },
  ];
  const customs = launchers.filter((l) => l.kind === "custom");

  return (
    <div className="flex flex-wrap items-center gap-1.5">
      {base.map((b) => {
        const l = byKind.get(b.kind);
        const detected = !!l?.detected;
        return (
          <span
            key={b.kind}
            className={`inline-flex items-center gap-1.5 px-2 py-1 rounded-md border text-[10px] ${
              detected
                ? "border-emerald-500/25 bg-emerald-500/8 text-emerald-200"
                : "border-zinc-800 bg-zinc-900/40 text-zinc-500"
            }`}
            title={
              detected && l
                ? `${l.label} detected (${l.installedCount} installs)\n${l.rootPath}`
                : `${b.label} not detected`
            }
          >
            <span className={`w-1.5 h-1.5 rounded-full ${detected ? "bg-emerald-400" : "bg-zinc-600"}`} />
            {b.label}
            {detected && l ? <span className="text-emerald-300/70 mono-num">{l.installedCount}</span> : <span className="text-zinc-600">Not found</span>}
          </span>
        );
      })}
      {customs.map((l) => (
        <span
          key={`${l.kind}-${l.rootPath}`}
          className="inline-flex items-center gap-1.5 px-2 py-1 rounded-md border border-sky-500/25 bg-sky-500/8 text-sky-200 text-[10px]"
          title={l.rootPath}
        >
          <span className="w-1.5 h-1.5 rounded-full bg-sky-400" />
          {l.label || launcherLabel(l.kind)}
        </span>
      ))}
    </div>
  );
}

function SummaryCard({
  label,
  value,
  sub,
  icon,
  tone,
}: {
  label: string;
  value: string;
  sub: string;
  icon: React.ReactNode;
  tone: "neutral" | "emerald" | "amber" | "emeraldStrong";
}) {
  const toneClasses: Record<string, { card: string; icon: string; value: string }> = {
    neutral: {
      card: "border-zinc-800/80 bg-[#111114]",
      icon: "text-zinc-300 bg-zinc-800/70 border-zinc-700/70",
      value: "text-zinc-100",
    },
    emerald: {
      card: "border-emerald-500/15 bg-[#101614]",
      icon: "text-emerald-400 bg-emerald-500/10 border-emerald-500/20",
      value: "text-emerald-300",
    },
    amber: {
      card: "border-amber-500/15 bg-[#16130d]",
      icon: "text-amber-400 bg-amber-500/10 border-amber-500/20",
      value: "text-amber-200",
    },
    emeraldStrong: {
      card: "border-emerald-500/20 bg-[#0f1714]",
      icon: "text-emerald-400 bg-emerald-500/10 border-emerald-500/20",
      value: "text-emerald-400",
    },
  };
  const t = toneClasses[tone];
  return (
    <div className={`rounded-xl border px-4 py-3.5 ${t.card}`}>
      <div className="flex items-start justify-between gap-3">
        <div>
          <p className="text-[10px] uppercase tracking-[0.07em] text-zinc-500">{label}</p>
          <p className={`mt-1.5 text-[24px] leading-none font-semibold tracking-tight mono-num ${t.value}`}>{value}</p>
          <p className="mt-2 text-[11px] text-zinc-500 leading-snug">{sub}</p>
        </div>
        <div className={`w-8 h-8 rounded-lg border flex items-center justify-center flex-shrink-0 ${t.icon}`}>{icon}</div>
      </div>
    </div>
  );
}

function ModeToggle({
  active,
  onClick,
  label,
  sub,
}: {
  active: boolean;
  onClick: () => void;
  label: string;
  sub: string;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`px-2.5 py-1.5 rounded-[5px] text-left transition-colors ${
        active ? "bg-zinc-100 text-zinc-950" : "text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800/60"
      }`}
    >
      <span className="block text-[11px] font-medium leading-tight">{label}</span>
      <span className={`block text-[9px] leading-tight mt-0.5 ${active ? "text-zinc-600" : "text-zinc-500"}`}>{sub}</span>
    </button>
  );
}

function toMessage(err: unknown): string {
  if (err instanceof Error) return err.message;
  if (typeof err === "string") return err;
  try {
    return JSON.stringify(err);
  } catch {
    return "Unknown error";
  }
}
