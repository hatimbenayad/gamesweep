import { useEffect, useMemo, useRef, useState } from "react";
import {
  ChevronDown,
  ChevronRight,
  FolderOpen,
  Lock,
  Search,
  ShieldAlert,
  ShieldCheck,
  Unlock,
} from "lucide-react";
import type { CandidateItem, CleanCategory } from "../types";
import { CATEGORY_META, categoryLabel, formatBytes, formatRelativeTime, launcherLabel } from "../lib/format";

type SortKey = "size" | "name" | "launcher";

interface CandidateListProps {
  items: CandidateItem[];
  selectedIds: Set<string>;
  unlockedIds: Set<string>;
  activeCategory: CleanCategory | "all";
  focusedId: string | null;
  onActiveCategoryChange: (category: CleanCategory | "all") => void;
  onToggleSelect: (id: string) => void;
  onSelectAllSafe: () => void;
  onDeselectAll: () => void;
  onUnlockShield: (id: string) => void;
  onFocusItem: (id: string) => void;
}

const FILTERS: { value: CleanCategory | "all"; label: string }[] = [
  { value: "all", label: "All" },
  { value: "orphanedGameFolder", label: "Orphaned Game Folders" },
  { value: "leftoverMod", label: "Leftover Mods" },
  { value: "deadShaderCache", label: "Dead Shader Caches" },
  { value: "orphanedCompatdata", label: "Orphaned Compatdata" },
];

export function CandidateList({
  items,
  selectedIds,
  unlockedIds,
  activeCategory,
  focusedId,
  onActiveCategoryChange,
  onToggleSelect,
  onSelectAllSafe,
  onDeselectAll,
  onUnlockShield,
  onFocusItem,
}: CandidateListProps) {
  const [query, setQuery] = useState("");
  const [sortKey, setSortKey] = useState<SortKey>("size");
  const [expandedIds, setExpandedIds] = useState<Set<string>>(new Set());
  const rowRefs = useRef<Map<string, HTMLLIElement>>(new Map());

  // When a treemap tile is clicked, scroll the matching row into view.
  useEffect(() => {
    if (!focusedId) return;
    const el = rowRefs.current.get(focusedId);
    if (el) {
      el.scrollIntoView({ block: "nearest", behavior: "smooth" });
    }
  }, [focusedId]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    let list = items.filter((item) => {
      if (activeCategory !== "all" && item.category !== activeCategory) return false;
      if (!q) return true;
      const hay = `${item.name} ${item.path} ${item.reason} ${launcherLabel(item.launcher)} ${categoryLabel(item.category)}`.toLowerCase();
      return hay.includes(q);
    });

    list = [...list].sort((a, b) => {
      if (sortKey === "size") return b.sizeBytes - a.sizeBytes || a.name.localeCompare(b.name);
      if (sortKey === "name") return a.name.localeCompare(b.name) || b.sizeBytes - a.sizeBytes;
      // launcher
      const la = launcherLabel(a.launcher).localeCompare(launcherLabel(b.launcher));
      if (la !== 0) return la;
      return b.sizeBytes - a.sizeBytes;
    });
    return list;
  }, [items, activeCategory, query, sortKey]);

  const safeVisibleCount = filtered.filter((i) => !i.saveShield.locked).length;
  const selectedVisibleCount = filtered.filter((i) => selectedIds.has(i.id)).length;
  const visibleSelectedBytes = filtered
    .filter((i) => selectedIds.has(i.id))
    .reduce((s, i) => s + i.sizeBytes, 0);

  const toggleExpanded = (id: string) => {
    setExpandedIds((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  return (
    <div className="bg-[#111114] border border-zinc-800/80 rounded-xl overflow-hidden flex flex-col min-h-0">
      <div className="px-4 py-3 border-b border-zinc-800/80 flex items-start justify-between gap-4">
        <div>
          <div className="flex items-center gap-2">
            <h2 className="text-[13px] font-medium text-zinc-100 tracking-tight">Cleanup Candidates</h2>
            <span className="text-[11px] text-zinc-500 mono-num">
              {filtered.length} shown · {selectedVisibleCount} selected · {formatBytes(visibleSelectedBytes)}
            </span>
          </div>
          <p className="text-[11px] text-zinc-500 mt-0.5">
            Review leftovers before cleaning. Save-shielded items stay locked until you explicitly unlock them.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={onSelectAllSafe}
            className="px-2.5 py-1.5 rounded-md border border-emerald-500/30 bg-emerald-500/10 text-emerald-300 text-[11px] font-medium hover:bg-emerald-500/15 transition-colors"
            title="Select all visible items that are not save-shielded"
          >
            Select All Safe
          </button>
          <button
            type="button"
            onClick={onDeselectAll}
            className="px-2.5 py-1.5 rounded-md border border-zinc-700/80 bg-zinc-800/30 text-zinc-300 text-[11px] hover:bg-zinc-800/60 transition-colors"
          >
            Deselect All
          </button>
        </div>
      </div>

      {/* Filters / search / sort */}
      <div className="px-4 py-3 border-b border-zinc-800/60 flex flex-wrap items-center gap-3">
        <div className="flex flex-wrap items-center gap-1.5">
          {FILTERS.map((f) => {
            const active = activeCategory === f.value;
            const meta = f.value === "all" ? null : CATEGORY_META[f.value];
            return (
              <button
                key={f.value}
                type="button"
                onClick={() => onActiveCategoryChange(f.value)}
                className={`px-2.5 py-1.5 rounded-md text-[11px] border transition-colors ${
                  active
                    ? "text-zinc-100 border-zinc-600 bg-zinc-800/80"
                    : "text-zinc-400 border-zinc-800 bg-transparent hover:text-zinc-200 hover:border-zinc-700"
                }`}
                style={
                  active && meta
                    ? {
                        borderColor: `${meta.color}88`,
                        backgroundColor: `${meta.color}14`,
                        color: "#f4f4f5",
                      }
                    : undefined
                }
              >
                <span className="inline-flex items-center gap-1.5">
                  {meta && <span className="w-1.5 h-1.5 rounded-full" style={{ backgroundColor: meta.color }} />}
                  {f.label}
                </span>
              </button>
            );
          })}
        </div>

        <div className="ml-auto flex items-center gap-2">
          <label className="relative block">
            <Search
              size={14}
              className="absolute left-2.5 top-1/2 -translate-y-1/2 text-zinc-500 pointer-events-none"
            />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Search name or path..."
              className="w-[240px] bg-[#0c0c0f] border border-zinc-800 rounded-md pl-8 pr-3 py-1.5 text-[11px] text-zinc-200 placeholder:text-zinc-600 outline-none focus:border-zinc-600 focus:ring-1 focus:ring-zinc-700"
              spellCheck={false}
            />
          </label>

          <div className="flex items-center gap-1 rounded-md border border-zinc-800 bg-[#0c0c0f] p-0.5">
            <SortBtn label="Size" active={sortKey === "size"} onClick={() => setSortKey("size")} />
            <SortBtn label="Name" active={sortKey === "name"} onClick={() => setSortKey("name")} />
            <SortBtn label="Launcher" active={sortKey === "launcher"} onClick={() => setSortKey("launcher")} />
          </div>
        </div>
      </div>

      <div className="px-4 py-2 text-[10px] text-zinc-500 border-b border-zinc-800/40 flex items-center gap-3">
        <span className="inline-flex items-center gap-1.5">
          <ShieldCheck size={11} className="text-emerald-400" />
          <span className="mono-num">{safeVisibleCount}</span> safe in view
        </span>
        <span className="text-zinc-700">|</span>
        <span className="inline-flex items-center gap-1.5">
          <ShieldAlert size={11} className="text-amber-400" />
          Save-shielded items require manual unlock
        </span>
      </div>

      {/* List */}
      <div className="overflow-auto max-h-[420px] min-h-[220px]">
        {filtered.length === 0 ? (
          <div className="px-6 py-14 text-center">
            <FolderOpen size={22} className="mx-auto text-zinc-700 mb-3" />
            <p className="text-sm text-zinc-400">No candidates match this view.</p>
            <p className="text-[11px] text-zinc-600 mt-1">
              {items.length === 0 ? "Run a scan to detect reclaimable game leftovers." : "Try clearing the search or category filter."}
            </p>
          </div>
        ) : (
          <ul className="divide-y divide-zinc-800/60">
            {filtered.map((item) => {
              const isSelected = selectedIds.has(item.id);
              const isExpanded = expandedIds.has(item.id);
              const isFocused = focusedId === item.id;
              const shielded = item.saveShield.locked;
              const unlocked = unlockedIds.has(item.id);
              const meta = CATEGORY_META[item.category];
              const canSelect = !shielded || unlocked;

              return (
                <li
                  key={item.id}
                  ref={(el) => {
                    if (el) rowRefs.current.set(item.id, el);
                    else rowRefs.current.delete(item.id);
                  }}
                  className={`transition-colors ${isFocused ? "bg-zinc-800/25" : "hover:bg-zinc-900/40"}`}
                  onMouseEnter={() => onFocusItem(item.id)}
                >
                  <div className="px-4 py-3 flex items-start gap-3">
                    <div className="pt-0.5">
                      <input
                        type="checkbox"
                        checked={isSelected}
                        disabled={!canSelect}
                        onChange={() => canSelect && onToggleSelect(item.id)}
                        className="h-4 w-4 rounded border-zinc-600 bg-zinc-900 text-emerald-500 accent-emerald-500 disabled:opacity-40 disabled:cursor-not-allowed cursor-pointer"
                        aria-label={`Select ${item.name}`}
                        title={
                          canSelect
                            ? isSelected
                              ? "Deselect item"
                              : "Select item for cleaning"
                            : "Locked by Save-File Shield. Unlock to allow cleaning."
                        }
                      />
                    </div>

                    <button
                      type="button"
                      onClick={() => toggleExpanded(item.id)}
                      className="mt-0.5 p-0.5 rounded text-zinc-500 hover:text-zinc-300 hover:bg-zinc-800/70"
                      aria-label={isExpanded ? "Collapse details" : "Expand details"}
                    >
                      {isExpanded ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
                    </button>

                    <div className="min-w-0 flex-1">
                      <div className="flex items-start justify-between gap-3">
                        <div className="min-w-0">
                          <div className="flex items-center gap-2 min-w-0">
                            <p className="text-[13px] text-zinc-100 font-medium truncate">{item.name}</p>
                            {shielded && (
                              <span className="inline-flex items-center gap-1 px-1.5 py-0.5 rounded border border-amber-500/40 bg-amber-500/10 text-amber-300 text-[10px] font-medium whitespace-nowrap">
                                <ShieldAlert size={10} />
                                Contains Save Files
                              </span>
                            )}
                            {shielded && unlocked && (
                              <span className="inline-flex items-center gap-1 px-1.5 py-0.5 rounded border border-amber-500/25 bg-transparent text-amber-200/80 text-[10px] whitespace-nowrap">
                                <Unlock size={10} />
                                Unlocked
                              </span>
                            )}
                          </div>
                          <div className="mt-1 flex flex-wrap items-center gap-1.5">
                            <span className="inline-flex items-center px-1.5 py-0.5 rounded text-[10px] border border-zinc-700/80 bg-zinc-800/50 text-zinc-300">
                              {launcherLabel(item.launcher)}
                            </span>
                            <span
                              className="inline-flex items-center px-1.5 py-0.5 rounded text-[10px] border"
                              style={{
                                color: meta.color,
                                borderColor: `${meta.color}55`,
                                backgroundColor: `${meta.color}10`,
                              }}
                            >
                              {categoryLabel(item.category)}
                            </span>
                            <span className="text-[10px] text-zinc-500 mono-num">
                              {item.fileCount.toLocaleString()} files
                            </span>
                            <span className="text-[10px] text-zinc-600">·</span>
                            <span className="text-[10px] text-zinc-500">
                              Modified {formatRelativeTime(item.lastModifiedEpochMs)}
                            </span>
                          </div>
                          <p
                            className="mt-1.5 text-[11px] text-zinc-500 truncate font-mono"
                            title={item.path}
                          >
                            {item.path}
                          </p>
                        </div>

                        <div className="flex flex-col items-end gap-2 flex-shrink-0 pl-2">
                          <span className="mono-num text-[13px] text-zinc-100">{formatBytes(item.sizeBytes)}</span>
                          {shielded && !unlocked && (
                            <button
                              type="button"
                              onClick={() => onUnlockShield(item.id)}
                              className="inline-flex items-center gap-1.5 px-2 py-1 rounded-md border border-amber-500/35 bg-amber-500/8 text-amber-200 text-[10px] hover:bg-amber-500/14 transition-colors"
                              title="Manually unlock this save-shielded item for cleaning"
                            >
                              <Lock size={10} />
                              Unlock to allow cleaning
                            </button>
                          )}
                          {shielded && unlocked && (
                            <span className="inline-flex items-center gap-1 text-[10px] text-amber-300/80">
                              <Unlock size={10} />
                              Manual override enabled
                            </span>
                          )}
                        </div>
                      </div>

                      {isExpanded && (
                        <div className="mt-3 rounded-lg border border-zinc-800/80 bg-[#0c0c0f] p-3">
                          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                            <div>
                              <p className="text-[10px] font-medium text-zinc-400 uppercase tracking-[0.06em]">
                                Detection reason
                              </p>
                              <p className="mt-1 text-[11px] text-zinc-300 leading-relaxed">{item.reason}</p>
                              {item.appId && (
                                <p className="mt-2 text-[10px] text-zinc-500">
                                  App ID: <span className="mono-num text-zinc-400">{item.appId}</span>
                                </p>
                              )}
                            </div>
                            <div>
                              <p className="text-[10px] font-medium text-zinc-400 uppercase tracking-[0.06em]">
                                Save-File Shield
                              </p>
                              {shielded ? (
                                <div className="mt-1">
                                  <p className="text-[11px] text-amber-200/90 flex items-center gap-1.5">
                                    <ShieldAlert size={12} className="text-amber-400" />
                                    Locked by default because save-like files were detected.
                                  </p>
                                  {item.saveShield.reasons.length > 0 && (
                                    <ul className="mt-2 space-y-1">
                                      {item.saveShield.reasons.map((r, idx) => (
                                        <li key={idx} className="text-[10px] text-zinc-400 leading-relaxed">
                                          • {r}
                                        </li>
                                      ))}
                                    </ul>
                                  )}
                                  {item.saveShield.matchedFiles.length > 0 && (
                                    <div className="mt-2">
                                      <p className="text-[10px] text-zinc-500 mb-1">Matched files / indicators:</p>
                                      <ul className="space-y-1">
                                        {item.saveShield.matchedFiles.map((f, idx) => (
                                          <li
                                            key={idx}
                                            className="text-[10px] text-zinc-400 font-mono truncate"
                                            title={f}
                                          >
                                            {f}
                                          </li>
                                        ))}
                                      </ul>
                                    </div>
                                  )}
                                </div>
                              ) : (
                                <p className="mt-1 text-[11px] text-emerald-300/90 flex items-center gap-1.5">
                                  <ShieldCheck size={12} className="text-emerald-400" />
                                  No save indicators detected. Safe to clean by default.
                                </p>
                              )}
                            </div>
                          </div>
                        </div>
                      )}
                    </div>
                  </div>
                </li>
              );
            })}
          </ul>
        )}
      </div>
    </div>
  );
}

function SortBtn({ label, active, onClick }: { label: string; active: boolean; onClick: () => void }) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`px-2 py-1 rounded text-[10px] transition-colors ${
        active ? "bg-zinc-700/70 text-zinc-100" : "text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800/70"
      }`}
    >
      {label}
    </button>
  );
}
