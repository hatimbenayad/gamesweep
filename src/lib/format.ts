import type { CandidateItem, CleanCategory } from "../types";

const GB = 1024 * 1024 * 1024;
const MB = 1024 * 1024;
const KB = 1024;

export function formatBytes(bytes: number): string {
  const b = Math.max(0, Math.floor(bytes));
  if (b >= GB) {
    const gb = b / GB;
    const digits = gb >= 100 ? 0 : gb >= 10 ? 1 : 2;
    return `${gb.toFixed(digits)} GB`;
  }
  if (b >= MB) {
    const mb = b / MB;
    const digits = mb >= 100 ? 0 : mb >= 10 ? 1 : 1;
    return `${mb.toFixed(digits)} MB`;
  }
  if (b >= KB) {
    const kb = b / KB;
    const digits = kb >= 100 ? 0 : 1;
    return `${kb.toFixed(digits)} KB`;
  }
  return `${b} B`;
}

export function formatGb(bytes: number): string {
  const gb = Math.max(0, bytes) / GB;
  const digits = gb >= 100 ? 0 : gb >= 10 ? 1 : 2;
  return `${gb.toFixed(digits)} GB`;
}

export function formatRelativeTime(epochMs?: number | null): string {
  if (epochMs == null || !Number.isFinite(epochMs)) return "Unknown";
  const diffMs = Date.now() - epochMs;
  if (diffMs < 0) return "just now";
  const sec = Math.floor(diffMs / 1000);
  if (sec < 60) return "just now";
  const min = Math.floor(sec / 60);
  if (min < 60) return `${min}m ago`;
  const hr = Math.floor(min / 60);
  if (hr < 24) return `${hr}h ago`;
  const day = Math.floor(hr / 24);
  if (day < 30) return `${day}d ago`;
  const month = Math.floor(day / 30);
  if (month < 12) return `${month}mo ago`;
  const year = Math.floor(month / 12);
  return `${year}y ago`;
}

export function formatIsoTimestamp(iso: string): string {
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso;
  return d.toLocaleString(undefined, {
    year: "numeric",
    month: "short",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export const CATEGORY_META: Record<
  CleanCategory,
  { label: string; short: string; color: string; fill: string; muted: string }
> = {
  orphanedGameFolder: {
    label: "Orphaned Game Folders",
    short: "Game Folders",
    color: "#38bdf8",
    fill: "#0ea5e9",
    muted: "rgba(14,165,233,0.18)",
  },
  leftoverMod: {
    label: "Leftover Mods",
    short: "Mods",
    color: "#a78bfa",
    fill: "#8b5cf6",
    muted: "rgba(139,92,246,0.18)",
  },
  deadShaderCache: {
    label: "Dead Shader Caches",
    short: "Shader Caches",
    color: "#34d399",
    fill: "#10b981",
    muted: "rgba(16,185,129,0.18)",
  },
  orphanedCompatdata: {
    label: "Orphaned Compatdata",
    short: "Compatdata",
    color: "#f472b6",
    fill: "#ec4899",
    muted: "rgba(236,72,153,0.18)",
  },
};

export function categoryLabel(category: CleanCategory): string {
  return CATEGORY_META[category].label;
}

export function launcherLabel(kind: string): string {
  switch (kind) {
    case "steam":
      return "Steam";
    case "epic":
      return "Epic";
    case "gog":
      return "GOG";
    case "custom":
      return "Custom";
    default:
      return kind;
  }
}

export function sumBytes(items: { sizeBytes: number }[]): number {
  let total = 0;
  for (const it of items) total += it.sizeBytes;
  return total;
}

// ---- Squarified treemap (Bruls, Huizing, van Wijk) ----

export interface TreemapNode<T> {
  item: T;
  value: number;
}

export interface TreemapRect<T> {
  item: T;
  x: number;
  y: number;
  w: number;
  h: number;
}

interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

function worstRatio(row: number[], rowArea: number, side: number): number {
  if (row.length === 0 || side <= 0 || rowArea <= 0) return Number.POSITIVE_INFINITY;
  const s2 = side * side;
  const rowArea2 = rowArea * rowArea;
  let worst = 0;
  for (const v of row) {
    if (v <= 0) return Number.POSITIVE_INFINITY;
    const r = Math.max((s2 * v) / rowArea2, rowArea2 / (s2 * v));
    if (r > worst) worst = r;
  }
  return worst;
}

function layoutRow<T>(
  row: TreemapNode<T>[],
  rowValues: number[],
  rect: Rect,
  out: TreemapRect<T>[],
): Rect {
  const rowSum = rowValues.reduce((a, b) => a + b, 0);
  if (rowSum <= 0 || row.length === 0) return rect;

  const horizontal = rect.w >= rect.h;
  if (horizontal) {
    const rowWidth = rowSum / rect.h;
    let y = rect.y;
    for (let i = 0; i < row.length; i++) {
      const h = i === row.length - 1 ? rect.y + rect.h - y : rowValues[i] / rowWidth;
      out.push({ item: row[i].item, x: rect.x, y, w: rowWidth, h: Math.max(0, h) });
      y += h;
    }
    return { x: rect.x + rowWidth, y: rect.y, w: Math.max(0, rect.w - rowWidth), h: rect.h };
  } else {
    const rowHeight = rowSum / rect.w;
    let x = rect.x;
    for (let i = 0; i < row.length; i++) {
      const w = i === row.length - 1 ? rect.x + rect.w - x : rowValues[i] / rowHeight;
      out.push({ item: row[i].item, x, y: rect.y, w: Math.max(0, w), h: rowHeight });
      x += w;
    }
    return { x: rect.x, y: rect.y + rowHeight, w: rect.w, h: Math.max(0, rect.h - rowHeight) };
  }
}

function squarify<T>(
  nodes: TreemapNode<T>[],
  row: TreemapNode<T>[],
  rowValues: number[],
  rect: Rect,
  out: TreemapRect<T>[],
): void {
  if (nodes.length === 0) {
    layoutRow(row, rowValues, rect, out);
    return;
  }
  const node = nodes[0];
  const side = Math.min(rect.w, rect.h);
  const rowSum = rowValues.reduce((a, b) => a + b, 0);
  const currentWorst = worstRatio(rowValues, rowSum, side);
  const nextRowSum = rowSum + node.value;
  const nextWorst = worstRatio([...rowValues, node.value], nextRowSum, side);

  if (row.length === 0 || nextWorst <= currentWorst) {
    squarify(nodes.slice(1), [...row, node], [...rowValues, node.value], rect, out);
  } else {
    const remaining = layoutRow(row, rowValues, rect, out);
    squarify(nodes, [], [], remaining, out);
  }
}

export function computeSquarifiedTreemap<T>(
  nodes: TreemapNode<T>[],
  width: number,
  height: number,
): TreemapRect<T>[] {
  const w = Math.max(0, Math.floor(width));
  const h = Math.max(0, Math.floor(height));
  if (w <= 0 || h <= 0) return [];

  const filtered = nodes
    .filter((n) => Number.isFinite(n.value) && n.value > 0)
    .map((n) => ({ item: n.item, value: n.value }));
  if (filtered.length === 0) return [];

  // Sort descending by value for stable, good aspect ratios.
  filtered.sort((a, b) => b.value - a.value);

  const total = filtered.reduce((s, n) => s + n.value, 0);
  const area = w * h;
  const normalized = filtered.map((n) => ({ item: n.item, value: (n.value / total) * area }));

  const out: TreemapRect<T>[] = [];
  squarify(normalized, [], [], { x: 0, y: 0, w, h }, out);

  // Clamp tiny floating rounding to bounds and drop degenerate rects.
  return out
    .map((r) => ({
      ...r,
      x: Math.max(0, Math.min(w, r.x)),
      y: Math.max(0, Math.min(h, r.y)),
      w: Math.max(0, Math.min(w - Math.max(0, r.x), r.w)),
      h: Math.max(0, Math.min(h - Math.max(0, r.y), r.h)),
    }))
    .filter((r) => r.w > 0.5 && r.h > 0.5);
}

// Convenience to build nodes from candidate items
export function candidateTreemapNodes(items: CandidateItem[]): TreemapNode<CandidateItem>[] {
  return items.map((item) => ({ item, value: item.sizeBytes }));
}
