import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  CandidateItem,
  CleanCategory,
  CleanMode,
  CleanRequest,
  CleanResult,
  CleanTargetInput,
  DetectedLauncher,
  QuarantineEntry,
  QuarantineStatus,
  RestoreResult,
  ScanRequest,
  ScanSummary,
} from "../types";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

// ---------- Browser Preview Mode (stateful in-memory sandbox) ----------

const PREVIEW_QUARANTINE_DIR = "C:\\GameSweep\\Quarantine";

function nowIso(): string {
  return new Date().toISOString();
}

function daysAgoMs(days: number): number {
  return Date.now() - days * 24 * 60 * 60 * 1000;
}

function clone<T>(v: T): T {
  return JSON.parse(JSON.stringify(v)) as T;
}

function makeId(prefix: string, n: number): string {
  return `${prefix}-${n}`;
}

function buildPreviewLaunchers(): DetectedLauncher[] {
  return [
    {
      kind: "steam",
      label: "Steam",
      rootPath: "C:\\Program Files (x86)\\Steam",
      libraryPaths: [
        "C:\\Program Files (x86)\\Steam\\steamapps",
        "D:\\SteamLibrary\\steamapps",
      ],
      installedCount: 42,
      detected: true,
    },
    {
      kind: "epic",
      label: "Epic Games",
      rootPath: "C:\\Program Files\\Epic Games",
      libraryPaths: ["D:\\EpicLibrary"],
      installedCount: 11,
      detected: true,
    },
    {
      kind: "gog",
      label: "GOG Galaxy",
      rootPath: "C:\\Program Files (x86)\\GOG Galaxy",
      libraryPaths: ["D:\\GOG Games"],
      installedCount: 7,
      detected: true,
    },
  ];
}

function buildPreviewItems(): CandidateItem[] {
  // Realistic leftover data across all 4 categories. Includes Save-Shield locked items.
  return [
    {
      id: makeId("cand", 1),
      name: "Cyberpunk 2077 (Orphaned Install)",
      path: "D:\\SteamLibrary\\steamapps\\common\\Cyberpunk 2077",
      launcher: "steam",
      category: "orphanedGameFolder",
      sizeBytes: 68_452_345_856, // ~63.7 GB
      fileCount: 18420,
      lastModifiedEpochMs: daysAgoMs(120),
      reason: "Steam manifest missing (appmanifest_1091500.acf not found) but folder remains on disk.",
      appId: "1091500",
      saveShield: {
        locked: true,
        badge: "Contains Save Files",
        reasons: [
          "Found save-like files inside an orphaned game folder.",
          "Manual unlock required before cleaning.",
        ],
        matchedFiles: [
          "D:\\SteamLibrary\\steamapps\\common\\Cyberpunk 2077\\Saved\\SaveGames\\ManualSave-42.sav",
          "D:\\SteamLibrary\\steamapps\\common\\Cyberpunk 2077\\Saved\\SaveGames\\AutoSave-9.sav",
        ],
      },
      selectedByDefault: false,
    },
    {
      id: makeId("cand", 2),
      name: "The Witcher 3 - HD Reworked Project (Leftover)",
      path: "D:\\SteamLibrary\\steamapps\\common\\The Witcher 3\\mods\\modHDReworkedProject",
      launcher: "steam",
      category: "leftoverMod",
      sizeBytes: 11_811_160_064, // ~11.0 GB
      fileCount: 3421,
      lastModifiedEpochMs: daysAgoMs(410),
      reason: "Mod folder remains but the base game is no longer installed in any detected Steam library.",
      appId: "292030",
      saveShield: { locked: false, badge: null, reasons: [], matchedFiles: [] },
      selectedByDefault: true,
    },
    {
      id: makeId("cand", 3),
      name: "Elden Ring Shader Cache",
      path: "C:\\Users\\Player\\AppData\\Local\\NVIDIA\\DXCache\\eldenring_pipeline.cache",
      launcher: "steam",
      category: "deadShaderCache",
      sizeBytes: 3_435_973_836, // ~3.2 GB
      fileCount: 842,
      lastModifiedEpochMs: daysAgoMs(200),
      reason: "Shader cache references a game that is no longer installed (Steam app 1245620).",
      appId: "1245620",
      saveShield: { locked: false, badge: null, reasons: [], matchedFiles: [] },
      selectedByDefault: true,
    },
    {
      id: makeId("cand", 4),
      name: "Horizon Zero Dawn Compatdata",
      path: "D:\\SteamLibrary\\steamapps\\compatdata\\1151640",
      launcher: "steam",
      category: "orphanedCompatdata",
      sizeBytes: 7_516_192_768, // ~7.0 GB
      fileCount: 1290,
      lastModifiedEpochMs: daysAgoMs(260),
      reason: "Proton compatdata exists but Steam app 1151640 is not installed.",
      appId: "1151640",
      saveShield: { locked: false, badge: null, reasons: [], matchedFiles: [] },
      selectedByDefault: true,
    },
    {
      id: makeId("cand", 5),
      name: "Star Wars Jedi: Survivor (Orphaned Install)",
      path: "D:\\EpicLibrary\\JediSurvivor",
      launcher: "epic",
      category: "orphanedGameFolder",
      sizeBytes: 155_692_564_480, // ~145 GB
      fileCount: 22110,
      lastModifiedEpochMs: daysAgoMs(45),
      reason: "Epic manifest missing (.egstore/.item manifest not found) but install folder remains.",
      appId: null,
      saveShield: {
        locked: true,
        badge: "Contains Save Files",
        reasons: [
          "Save data indicators detected inside the folder.",
          "Unlock manually only if you have backed these saves up.",
        ],
        matchedFiles: [
          "D:\\EpicLibrary\\JediSurvivor\\Saved\\SaveGames\\Slot1\\Backup.sav",
          "D:\\EpicLibrary\\JediSurvivor\\Saved\\SaveGames\\Slot1\\Profile.ess",
        ],
      },
      selectedByDefault: false,
    },
    {
      id: makeId("cand", 6),
      name: "Baldur's Gate 3 Shader Cache",
      path: "C:\\Users\\Player\\AppData\\Local\\Larian Studios\\Baldur's Gate 3\\LevelCache",
      launcher: "gog",
      category: "deadShaderCache",
      sizeBytes: 1_610_612_736, // ~1.5 GB
      fileCount: 220,
      lastModifiedEpochMs: daysAgoMs(30),
      reason: "Shader/level cache remains for a GOG title that is no longer installed.",
      appId: "1456460669",
      saveShield: { locked: false, badge: null, reasons: [], matchedFiles: [] },
      selectedByDefault: true,
    },
    {
      id: makeId("cand", 7),
      name: "Skyrim Script Extender Leftover Mods",
      path: "D:\\GOG Games\\Skyrim Anniversary Edition\\mods\\SKSE_leftovers",
      launcher: "gog",
      category: "leftoverMod",
      sizeBytes: 2_684_354_560, // ~2.5 GB
      fileCount: 980,
      lastModifiedEpochMs: daysAgoMs(500),
      reason: "Orphaned mod payload detected; owning GOG install not present.",
      appId: null,
      saveShield: {
        locked: true,
        badge: "Contains Save Files",
        reasons: ["A nested 'saves' directory was detected inside this leftover mod folder."],
        matchedFiles: ["D:\\GOG Games\\Skyrim Anniversary Edition\\mods\\SKSE_leftovers\\saves\\quicksave.sav"],
      },
      selectedByDefault: false,
    },
    {
      id: makeId("cand", 8),
      name: "Fallout 4 Compatdata",
      path: "D:\\SteamLibrary\\steamapps\\compatdata\\377160",
      launcher: "steam",
      category: "orphanedCompatdata",
      sizeBytes: 4_294_967_296, // 4.0 GB
      fileCount: 640,
      lastModifiedEpochMs: daysAgoMs(90),
      reason: "Proton compatdata exists but Steam app 377160 is not installed.",
      appId: "377160",
      saveShield: { locked: false, badge: null, reasons: [], matchedFiles: [] },
      selectedByDefault: true,
    },
    {
      id: makeId("cand", 9),
      name: "Red Dead Redemption 2 Shader Cache",
      path: "C:\\Users\\Player\\AppData\\Roaming\\Rockstar Games\\RDR2\\PipelineCache",
      launcher: "epic",
      category: "deadShaderCache",
      sizeBytes: 2_147_483_648, // 2.0 GB
      fileCount: 64,
      lastModifiedEpochMs: daysAgoMs(75),
      reason: "Pipeline cache remains but the launcher no longer reports RDR2 as installed.",
      appId: null,
      saveShield: { locked: false, badge: null, reasons: [], matchedFiles: [] },
      selectedByDefault: true,
    },
    {
      id: makeId("cand", 10),
      name: "Custom Library: Old LAN Party Pack",
      path: "E:\\Games\\OldLANPack",
      launcher: "custom",
      category: "orphanedGameFolder",
      sizeBytes: 23_696_949_248, // ~22.1 GB
      fileCount: 5100,
      lastModifiedEpochMs: daysAgoMs(800),
      reason: "Custom folder flagged as an unreferenced game install (no launcher owns this path).",
      appId: null,
      saveShield: { locked: false, badge: null, reasons: [], matchedFiles: [] },
      selectedByDefault: true,
    },
  ];
}

type PreviewState = {
  launchers: DetectedLauncher[];
  items: CandidateItem[];
  quarantine: QuarantineEntry[];
  nextQuarantineId: number;
};

const previewState: PreviewState = {
  launchers: buildPreviewLaunchers(),
  items: buildPreviewItems(),
  quarantine: [],
  nextQuarantineId: 1,
};

function computeCategories(items: CandidateItem[]) {
  const order: CleanCategory[] = [
    "orphanedGameFolder",
    "leftoverMod",
    "deadShaderCache",
    "orphanedCompatdata",
  ];
  const label: Record<CleanCategory, string> = {
    orphanedGameFolder: "Orphaned Game Folder",
    leftoverMod: "Leftover Mod",
    deadShaderCache: "Dead Shader Cache",
    orphanedCompatdata: "Orphaned Compatdata",
  };
  return order.map((category) => {
    const bucket = items.filter((i) => i.category === category);
    return {
      category,
      label: label[category],
      totalBytes: bucket.reduce((s, i) => s + i.sizeBytes, 0),
      itemCount: bucket.length,
    };
  });
}

function computeSafeBytes(items: CandidateItem[]): number {
  return items
    .filter((i) => !i.saveShield.locked)
    .reduce((s, i) => s + i.sizeBytes, 0);
}

async function previewDetectLaunchers(): Promise<DetectedLauncher[]> {
  await delay(250);
  return clone(previewState.launchers);
}

async function previewScanStorage(request: ScanRequest): Promise<ScanSummary> {
  const started = Date.now();
  await delay(900); // simulate scan

  const includeSteam = request.includeSteam ?? true;
  const includeEpic = request.includeEpic ?? true;
  const includeGog = request.includeGog ?? true;
  const custom = request.customFolders ?? [];

  let items = previewState.items.filter((item) => {
    if (item.launcher === "steam") return includeSteam;
    if (item.launcher === "epic") return includeEpic;
    if (item.launcher === "gog") return includeGog;
    if (item.launcher === "custom") {
      if (custom.length === 0) return true; // show sample custom item in preview
      return custom.some((c) => item.path.toLowerCase().startsWith(c.toLowerCase()));
    }
    return true;
  });

  // If the user added a custom folder that doesn't match our sample, synthesize a sample finding
  // so the UI demonstrates custom-folder scanning.
  for (const folder of custom) {
    const exists = items.some((i) => i.path.toLowerCase().startsWith(folder.toLowerCase()));
    if (!exists) {
      const baseName = folder.split(/[/\\]/).filter(Boolean).pop() || "Custom Folder";
      items = [
        ...items,
        {
          id: `cand-custom-${hashString(folder)}`,
          name: `${baseName} (Unreferenced Install)`,
          path: folder,
          launcher: "custom",
          category: "orphanedGameFolder",
          sizeBytes: 6_442_450_944, // ~6 GB
          fileCount: 1200,
          lastModifiedEpochMs: daysAgoMs(365),
          reason: "Custom folder is not referenced by any detected launcher manifest.",
          appId: null,
          saveShield: { locked: false, badge: null, reasons: [], matchedFiles: [] },
          selectedByDefault: true,
        },
      ];
    }
  }

  const categories = computeCategories(items);
  const totalReclaimableBytes = items.reduce((s, i) => s + i.sizeBytes, 0);
  const safeToCleanBytes = computeSafeBytes(items);
  const shieldedItemCount = items.filter((i) => i.saveShield.locked).length;

  // Reflect custom folders in launcher pills (as a pseudo detected custom entry)
  const launchers = clone(previewState.launchers);
  for (const folder of custom) {
    const name = folder.split(/[/\\]/).filter(Boolean).pop() || folder;
    launchers.push({
      kind: "custom",
      label: `Custom: ${name}`,
      rootPath: folder,
      libraryPaths: [folder],
      installedCount: 0,
      detected: true,
    });
  }

  return {
    scannedAt: nowIso(),
    durationMs: Math.max(120, Date.now() - started),
    totalReclaimableBytes,
    safeToCleanBytes,
    shieldedItemCount,
    launchers,
    categories,
    items,
  };
}

async function previewCleanItems(request: CleanRequest): Promise<CleanResult> {
  await delay(600);
  const mode: CleanMode = request.mode;
  const quarantinedItems: QuarantineEntry[] = [];
  const failures = [] as CleanResult["failures"];
  let reclaimedBytes = 0;
  let cleanedCount = 0;

  for (const target of request.items) {
    const idx = previewState.items.findIndex((i) => i.id === target.id);
    if (idx === -1) {
      failures.push({ path: target.path, name: target.name, error: "Item no longer exists in scan results." });
      continue;
    }
    const item = previewState.items[idx];
    // Save shield enforcement: refuse locked items unless allowSaveOverride is true.
    if (item.saveShield.locked && !target.allowSaveOverride) {
      failures.push({ path: item.path, name: item.name, error: "Blocked by Save-File Shield (unlock required)." });
      continue;
    }

    // Remove from candidates (simulates move to quarantine / recycle bin).
    previewState.items.splice(idx, 1);
    reclaimedBytes += item.sizeBytes;
    cleanedCount += 1;

    if (mode === "quarantine") {
      const entry: QuarantineEntry = {
        id: `q-${previewState.nextQuarantineId++}`,
        itemId: item.id,
        name: item.name,
        originalPath: item.path,
        quarantinePath: `${PREVIEW_QUARANTINE_DIR}\\${item.id}__${sanitizeName(item.name)}`,
        launcher: item.launcher,
        category: item.category,
        sizeBytes: item.sizeBytes,
        quarantinedAt: nowIso(),
        saveShieldLocked: item.saveShield.locked,
      };
      previewState.quarantine.unshift(entry);
      quarantinedItems.push(entry);
    }
    // recycleBin: no quarantine entry, just "gone" (simulated).
  }

  const totalQuarantineBytes = previewState.quarantine.reduce((s, q) => s + q.sizeBytes, 0);
  return {
    mode,
    cleanedCount,
    reclaimedBytes,
    quarantinedItems,
    failures,
    totalQuarantineBytes,
  };
}

async function previewListQuarantine(): Promise<QuarantineStatus> {
  await delay(150);
  return {
    quarantineDir: PREVIEW_QUARANTINE_DIR,
    totalBytes: previewState.quarantine.reduce((s, q) => s + q.sizeBytes, 0),
    entries: clone(previewState.quarantine),
  };
}

async function previewRestoreQuarantineItem(id: string): Promise<RestoreResult> {
  await delay(300);
  const idx = previewState.quarantine.findIndex((q) => q.id === id);
  if (idx === -1) throw new Error("Quarantine entry not found.");
  const [entry] = previewState.quarantine.splice(idx, 1);

  // Recreate the candidate item in scan results so it becomes visible again.
  // (The UI will also re-trigger a scan to refresh totals; this keeps state consistent.)
  const restoredItem: CandidateItem = {
    id: entry.itemId,
    name: entry.name,
    path: entry.originalPath,
    launcher: entry.launcher,
    category: entry.category,
    sizeBytes: entry.sizeBytes,
    fileCount: Math.max(1, Math.round(entry.sizeBytes / (1024 * 1024))),
    lastModifiedEpochMs: Date.now(),
    reason: "Restored from GameSweep Quarantine (preview).",
    appId: null,
    saveShield: entry.saveShieldLocked
      ? {
          locked: true,
          badge: "Contains Save Files",
          reasons: ["This item was shielded before quarantine. Re-verify before cleaning."],
          matchedFiles: [],
        }
      : { locked: false, badge: null, reasons: [], matchedFiles: [] },
    selectedByDefault: false,
  };
  // Avoid duplicates by itemId.
  previewState.items = previewState.items.filter((i) => i.id !== restoredItem.id);
  previewState.items.push(restoredItem);

  return {
    id: entry.id,
    name: entry.name,
    restoredPath: entry.originalPath,
    sizeBytes: entry.sizeBytes,
  };
}

async function previewPurgeQuarantineItem(id: string): Promise<number> {
  await delay(250);
  const idx = previewState.quarantine.findIndex((q) => q.id === id);
  if (idx === -1) throw new Error("Quarantine entry not found.");
  const [entry] = previewState.quarantine.splice(idx, 1);
  return entry.sizeBytes;
}

function delay(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function sanitizeName(name: string): string {
  return name.replace(/[^a-zA-Z0-9._-]+/g, "_").slice(0, 60);
}

function hashString(input: string): string {
  let h = 0;
  for (let i = 0; i < input.length; i++) {
    h = (h << 5) - h + input.charCodeAt(i);
    h |= 0;
  }
  return Math.abs(h).toString(16);
}

// ---------- Public API (Tauri when available, preview sandbox otherwise) ----------

export async function detectLaunchers(): Promise<DetectedLauncher[]> {
  if (isTauriRuntime()) {
    return invoke<DetectedLauncher[]>("detect_launchers");
  }
  return previewDetectLaunchers();
}

export async function scanStorage(request: ScanRequest): Promise<ScanSummary> {
  if (isTauriRuntime()) {
    return invoke<ScanSummary>("scan_storage", { request });
  }
  return previewScanStorage(request);
}

export async function cleanItems(request: CleanRequest): Promise<CleanResult> {
  if (isTauriRuntime()) {
    return invoke<CleanResult>("clean_items", { request });
  }
  return previewCleanItems(request);
}

export async function listQuarantine(): Promise<QuarantineStatus> {
  if (isTauriRuntime()) {
    return invoke<QuarantineStatus>("list_quarantine");
  }
  return previewListQuarantine();
}

export async function restoreQuarantineItem(id: string): Promise<RestoreResult> {
  if (isTauriRuntime()) {
    return invoke<RestoreResult>("restore_quarantine_item", { id });
  }
  return previewRestoreQuarantineItem(id);
}

export async function purgeQuarantineItem(id: string): Promise<number> {
  if (isTauriRuntime()) {
    return invoke<number>("purge_quarantine_item", { id });
  }
  return previewPurgeQuarantineItem(id);
}

export async function pickCustomDirectory(): Promise<string | null> {
  if (isTauriRuntime()) {
    const selected = await open({
      directory: true,
      multiple: false,
      title: "Select Game Library or Custom Folder",
    });
    if (typeof selected === "string" && selected.trim().length > 0) return selected;
    return null;
  }
  // Preview mode: simulate a picked folder.
  await delay(120);
  const suggestions = [
    "E:\\Games\\OldLANPack",
    "F:\\Backups\\GameInstalls",
    "D:\\ModArchive",
  ];
  // Rotate through suggestions so repeated clicks feel interactive.
  const w = window as unknown as { __gsPickIdx?: number };
  const idx = (w.__gsPickIdx ?? 0) % suggestions.length;
  w.__gsPickIdx = idx + 1;
  return suggestions[idx];
}

// Re-export helper for building clean targets from UI selections.
export function toCleanTarget(item: CandidateItem, allowSaveOverride: boolean): CleanTargetInput {
  return {
    id: item.id,
    name: item.name,
    path: item.path,
    launcher: item.launcher,
    category: item.category,
    sizeBytes: item.sizeBytes,
    allowSaveOverride,
  };
}
