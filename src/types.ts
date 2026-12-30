export type LauncherKind = "steam" | "epic" | "gog" | "custom";

export type CleanCategory =
  | "orphanedGameFolder"
  | "leftoverMod"
  | "deadShaderCache"
  | "orphanedCompatdata";

export type CleanMode = "quarantine" | "recycleBin";

export interface DetectedLauncher {
  kind: LauncherKind;
  label: string;
  rootPath: string;
  libraryPaths: string[];
  installedCount: number;
  detected: boolean;
}

export interface SaveShieldInfo {
  locked: boolean;
  badge: string | null;
  reasons: string[];
  matchedFiles: string[];
}

export interface CandidateItem {
  id: string;
  name: string;
  path: string;
  launcher: LauncherKind;
  category: CleanCategory;
  sizeBytes: number;
  fileCount: number;
  lastModifiedEpochMs: number | null;
  reason: string;
  appId: string | null;
  saveShield: SaveShieldInfo;
  selectedByDefault: boolean;
}

export interface CategoryBreakdown {
  category: CleanCategory;
  label: string;
  totalBytes: number;
  itemCount: number;
}

export interface ScanRequest {
  customFolders: string[];
  includeSteam?: boolean | null;
  includeEpic?: boolean | null;
  includeGog?: boolean | null;
}

export interface ScanSummary {
  scannedAt: string;
  durationMs: number;
  totalReclaimableBytes: number;
  safeToCleanBytes: number;
  shieldedItemCount: number;
  launchers: DetectedLauncher[];
  categories: CategoryBreakdown[];
  items: CandidateItem[];
}

export interface CleanTargetInput {
  id: string;
  name: string;
  path: string;
  launcher: LauncherKind;
  category: CleanCategory;
  sizeBytes: number;
  allowSaveOverride: boolean;
}

export interface CleanRequest {
  items: CleanTargetInput[];
  mode: CleanMode;
}

export interface QuarantineEntry {
  id: string;
  itemId: string;
  name: string;
  originalPath: string;
  quarantinePath: string;
  launcher: LauncherKind;
  category: CleanCategory;
  sizeBytes: number;
  quarantinedAt: string;
  saveShieldLocked: boolean;
}

export interface CleanFailure {
  path: string;
  name: string;
  error: string;
}

export interface CleanResult {
  mode: CleanMode;
  cleanedCount: number;
  reclaimedBytes: number;
  quarantinedItems: QuarantineEntry[];
  failures: CleanFailure[];
  totalQuarantineBytes: number;
}

export interface QuarantineStatus {
  quarantineDir: string;
  totalBytes: number;
  entries: QuarantineEntry[];
}

export interface RestoreResult {
  id: string;
  name: string;
  restoredPath: string;
  sizeBytes: number;
}
