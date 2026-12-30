import { useEffect, useMemo, useRef, useState } from "react";
import { ShieldAlert } from "lucide-react";
import type { CandidateItem, CategoryBreakdown, CleanCategory } from "../types";
import {
  CATEGORY_META,
  categoryLabel,
  computeSquarifiedTreemap,
  formatBytes,
  launcherLabel,
} from "../lib/format";

interface TreemapProps {
  items: CandidateItem[];
  categories: CategoryBreakdown[];
  activeCategory: CleanCategory | "all";
  selectedIds: Set<string>;
  focusedId: string | null;
  onToggleCategory: (category: CleanCategory | "all") => void;
  onFocusItem: (id: string) => void;
}

interface HoverInfo {
  item: CandidateItem;
  x: number;
  y: number;
}

export function Treemap({
  items,
  categories,
  activeCategory,
  selectedIds,
  focusedId,
  onToggleCategory,
  onFocusItem,
}: TreemapProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const [size, setSize] = useState({ w: 0, h: 0 });
  const [hover, setHover] = useState<HoverInfo | null>(null);

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;
    const ro = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const cr = entry.contentRect;
        setSize({ w: Math.floor(cr.width), h: Math.floor(cr.height) });
      }
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const filteredItems = useMemo(() => {
    const base = activeCategory === "all" ? items : items.filter((i) => i.category === activeCategory);
    // Sort desc by size for stable layout
    return [...base].sort((a, b) => b.sizeBytes - a.sizeBytes);
  }, [items, activeCategory]);

  const itemRects = useMemo(() => {
    return computeSquarifiedTreemap(
      filteredItems.map((item) => ({ item, value: item.sizeBytes })),
      size.w,
      size.h,
    );
  }, [filteredItems, size.w, size.h]);

  // Category summary tiles when in "all" and no items? (we still show items; categories are legend pills)
  const totalBytes = useMemo(() => filteredItems.reduce((s, i) => s + i.sizeBytes, 0), [filteredItems]);

  const handleMouseMove = (e: React.MouseEvent, item: CandidateItem) => {
    const el = containerRef.current;
    if (!el) return;
    const r = el.getBoundingClientRect();
    setHover({
      item,
      x: e.clientX - r.left,
      y: e.clientY - r.top,
    });
  };

  return (
    <div className="bg-[#111114] border border-zinc-800/80 rounded-xl overflow-hidden">
      <div className="px-4 py-3 border-b border-zinc-800/80 flex items-center justify-between gap-4">
        <div>
          <div className="flex items-center gap-2">
            <h2 className="text-[13px] font-medium text-zinc-100 tracking-tight">Storage Treemap</h2>
            <span className="text-[11px] text-zinc-500 mono-num">
              {filteredItems.length} item{filteredItems.length === 1 ? "" : "s"} · {formatBytes(totalBytes)}
            </span>
          </div>
          <p className="text-[11px] text-zinc-500 mt-0.5">
            Area is proportional to file size. Click a tile to focus it in the list.
          </p>
        </div>
        <div className="flex items-center gap-2 text-[10px] text-zinc-500">
          <span className="inline-flex items-center gap-1">
            <span className="w-2 h-2 rounded-[2px] bg-amber-500/80 inline-block" />
            Save-shielded
          </span>
        </div>
      </div>

      {/* Category legend / filters */}
      <div className="px-4 py-2.5 border-b border-zinc-800/60 flex flex-wrap items-center gap-2">
        <LegendPill
          active={activeCategory === "all"}
          color="#71717a"
          label="All Categories"
          meta={`${items.length} items`}
          onClick={() => onToggleCategory("all")}
        />
        {categories.map((cat) => {
          const meta = CATEGORY_META[cat.category];
          return (
            <LegendPill
              key={cat.category}
              active={activeCategory === cat.category}
              color={meta.color}
              label={meta.label}
              meta={`${formatBytes(cat.totalBytes)} · ${cat.itemCount}`}
              onClick={() => onToggleCategory(cat.category)}
            />
          );
        })}
      </div>

      <div className="p-3">
        <div
          ref={containerRef}
          className="relative w-full rounded-lg overflow-hidden bg-[#0c0c0f] border border-zinc-800/60"
          style={{ height: 320 }}
          onMouseLeave={() => setHover(null)}
        >
          {itemRects.length === 0 ? (
            <div className="absolute inset-0 flex items-center justify-center text-sm text-zinc-500">
              {items.length === 0 ? "No scan results yet. Run a scan to map reclaimable space." : "No items in this category."}
            </div>
          ) : (
            itemRects.map((r) => {
              const item = r.item;
              const meta = CATEGORY_META[item.category];
              const isFocused = focusedId === item.id;
              const isSelected = selectedIds.has(item.id);
              const shielded = item.saveShield.locked;
              const showLabel = r.w > 72 && r.h > 38;
              const showSize = r.w > 72 && r.h > 56;
              const showShield = r.w > 34 && r.h > 28 && shielded;
              return (
                <button
                  type="button"
                  key={item.id}
                  onClick={() => onFocusItem(item.id)}
                  onMouseMove={(e) => handleMouseMove(e, item)}
                  onMouseEnter={(e) => handleMouseMove(e, item)}
                  className="absolute text-left transition-[filter,box-shadow] duration-100 ease-out group"
                  style={{
                    left: r.x,
                    top: r.y,
                    width: r.w,
                    height: r.h,
                    padding: 1.5,
                  }}
                  aria-label={`${item.name}, ${formatBytes(item.sizeBytes)}`}
                  title={item.name}
                >
                  <div
                    className="w-full h-full rounded-[5px] border overflow-hidden relative"
                    style={{
                      backgroundColor: hexToRgba(meta.fill, isFocused ? 0.42 : isSelected ? 0.30 : 0.20),
                      borderColor: isFocused
                        ? meta.color
                        : shielded
                          ? "rgba(245,158,11,0.55)"
                          : hexToRgba(meta.color, 0.35),
                      boxShadow: isFocused
                        ? `inset 0 0 0 1px ${hexToRgba(meta.color, 0.9)}, 0 0 0 1px ${hexToRgba(meta.color, 0.25)}`
                        : "inset 0 1px 0 rgba(255,255,255,0.04)",
                    }}
                  >
                    {/* top highlight line */}
                    <div
                      className="absolute top-0 left-0 right-0 h-px"
                      style={{ backgroundColor: hexToRgba(meta.color, 0.45) }}
                    />
                    {showLabel && (
                      <div className="p-2 pr-6">
                        <div className="text-[11px] font-medium text-zinc-100 leading-tight truncate">
                          {item.name}
                        </div>
                        {showSize && (
                          <div className="text-[10px] text-zinc-300/80 mono-num mt-0.5 truncate">
                            {formatBytes(item.sizeBytes)}
                          </div>
                        )}
                        {r.w > 110 && r.h > 72 && (
                          <div className="text-[9px] text-zinc-400/80 mt-1 truncate">
                            {categoryLabel(item.category)}
                          </div>
                        )}
                      </div>
                    )}
                    {showShield && (
                      <div className="absolute top-1.5 right-1.5 text-amber-400/90" title="Contains Save Files">
                        <ShieldAlert size={13} strokeWidth={1.8} />
                      </div>
                    )}
                    {/* selection indicator */}
                    {isSelected && !shielded && (
                      <div
                        className="absolute bottom-1.5 right-1.5 w-2 h-2 rounded-full"
                        style={{ backgroundColor: "#10b981", boxShadow: "0 0 0 2px rgba(16,185,129,0.2)" }}
                      />
                    )}
                  </div>
                </button>
              );
            })
          )}

          {/* Hover tooltip */}
          {hover && (
            <div
              className="pointer-events-none absolute z-20 max-w-[320px] rounded-lg border border-zinc-700/80 bg-[#18181b]/96 backdrop-blur-sm shadow-2xl p-3"
              style={{
                left: clamp(hover.x + 14, 8, Math.max(8, size.w - 330)),
                top: clamp(hover.y + 14, 8, Math.max(8, size.h - 170)),
              }}
            >
              <div className="flex items-start justify-between gap-3">
                <div className="min-w-0">
                  <p className="text-[12px] font-medium text-zinc-100 leading-snug truncate">{hover.item.name}</p>
                  <p className="text-[10px] text-zinc-500 mt-0.5 truncate">{hover.item.path}</p>
                </div>
                <span className="mono-num text-[11px] text-zinc-200 whitespace-nowrap">
                  {formatBytes(hover.item.sizeBytes)}
                </span>
              </div>
              <div className="mt-2 flex flex-wrap items-center gap-1.5">
                <span
                  className="inline-flex items-center px-1.5 py-0.5 rounded text-[10px] border"
                  style={{
                    color: CATEGORY_META[hover.item.category].color,
                    borderColor: hexToRgba(CATEGORY_META[hover.item.category].color, 0.35),
                    backgroundColor: hexToRgba(CATEGORY_META[hover.item.category].color, 0.08),
                  }}
                >
                  {categoryLabel(hover.item.category)}
                </span>
                <span className="inline-flex items-center px-1.5 py-0.5 rounded text-[10px] border border-zinc-700/80 text-zinc-300 bg-zinc-800/50">
                  {launcherLabel(hover.item.launcher)}
                </span>
                {hover.item.saveShield.locked && (
                  <span className="inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-[10px] border border-amber-500/40 text-amber-300 bg-amber-500/10">
                    <ShieldAlert size={10} />
                    Contains Save Files
                  </span>
                )}
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

function LegendPill({
  active,
  color,
  label,
  meta,
  onClick,
}: {
  active: boolean;
  color: string;
  label: string;
  meta: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="inline-flex items-center gap-2 px-2.5 py-1.5 rounded-md border text-left transition-colors"
      style={{
        borderColor: active ? hexToRgba(color, 0.55) : "rgba(63,63,70,0.7)",
        backgroundColor: active ? hexToRgba(color, 0.10) : "rgba(24,24,27,0.4)",
        boxShadow: active ? `inset 0 0 0 1px ${hexToRgba(color, 0.2)}` : "none",
      }}
    >
      <span className="w-2 h-2 rounded-[2px] flex-shrink-0" style={{ backgroundColor: color }} />
      <span className="min-w-0">
        <span className={`block text-[11px] leading-tight ${active ? "text-zinc-100" : "text-zinc-300"}`}>
          {label}
        </span>
        <span className="block text-[10px] leading-tight text-zinc-500 mono-num mt-0.5">{meta}</span>
      </span>
    </button>
  );
}

function clamp(v: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, v));
}

function hexToRgba(hex: string, alpha: number): string {
  const clean = hex.replace("#", "").trim();
  const full = clean.length === 3 ? clean.split("").map((c) => c + c).join("") : clean;
  const num = parseInt(full, 16);
  const r = (num >> 16) & 255;
  const g = (num >> 8) & 255;
  const b = num & 255;
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}
