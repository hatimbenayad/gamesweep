use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum LauncherKind {
    Steam,
    Epic,
    Gog,
    DodiRepacks,
    FitGirl,
    Xbox,
    Ea,
    Ubisoft,
    BattleNet,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CleanCategory {
    OrphanedGameFolder,
    LeftoverMod,
    DeadShaderCache,
    OrphanedCompatdata,
    Redistributable,
}

impl CleanCategory {
    pub fn label(&self) -> &'static str {
        match self {
            CleanCategory::OrphanedGameFolder => "Orphaned Game Folder",
            CleanCategory::LeftoverMod => "Leftover Mod",
            CleanCategory::DeadShaderCache => "Dead Shader Cache",
            CleanCategory::OrphanedCompatdata => "Orphaned Compatdata",
            CleanCategory::Redistributable => "Redistributable",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DetectedLauncher {
    pub kind: LauncherKind,
    pub label: String,
    pub root_path: String,
    pub library_paths: Vec<String>,
    pub installed_count: usize,
    pub detected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SaveShieldInfo {
    pub locked: bool,
    pub badge: Option<String>,
    pub reasons: Vec<String>,
    pub matched_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CandidateItem {
    pub id: String,
    pub name: String,
    pub path: String,
    pub launcher: LauncherKind,
    pub category: CleanCategory,
    pub size_bytes: u64,
    pub file_count: u64,
    pub last_modified_epoch_ms: Option<u64>,
    pub reason: String,
    pub app_id: Option<String>,
    pub save_shield: SaveShieldInfo,
    pub selected_by_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CategoryBreakdown {
    pub category: CleanCategory,
    pub label: String,
    pub total_bytes: u64,
    pub item_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ScanRequest {
    pub custom_folders: Vec<String>,
    pub include_steam: Option<bool>,
    pub include_epic: Option<bool>,
    pub include_gog: Option<bool>,
    #[serde(default)]
    pub include_dodi: Option<bool>,
    #[serde(default)]
    pub include_gpu_caches: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ScanSummary {
    pub scanned_at: String,
    pub duration_ms: u64,
    pub total_reclaimable_bytes: u64,
    pub safe_to_clean_bytes: u64,
    pub shielded_item_count: usize,
    pub launchers: Vec<DetectedLauncher>,
    pub categories: Vec<CategoryBreakdown>,
    pub items: Vec<CandidateItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum CleanMode {
    #[default]
    Quarantine,
    RecycleBin,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CleanTargetInput {
    pub id: String,
    pub name: String,
    pub path: String,
    pub launcher: LauncherKind,
    pub category: CleanCategory,
    pub size_bytes: u64,
    pub allow_save_override: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CleanRequest {
    pub items: Vec<CleanTargetInput>,
    pub mode: CleanMode,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct QuarantineEntry {
    pub id: String,
    pub item_id: String,
    pub name: String,
    pub original_path: String,
    pub quarantine_path: String,
    pub launcher: LauncherKind,
    pub category: CleanCategory,
    pub size_bytes: u64,
    pub quarantined_at: String,
    pub save_shield_locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CleanFailure {
    pub path: String,
    pub name: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CleanResult {
    pub mode: CleanMode,
    pub cleaned_count: usize,
    pub reclaimed_bytes: u64,
    pub quarantined_items: Vec<QuarantineEntry>,
    pub failures: Vec<CleanFailure>,
    pub total_quarantine_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct QuarantineStatus {
    pub quarantine_dir: String,
    pub total_bytes: u64,
    pub entries: Vec<QuarantineEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RestoreResult {
    pub id: String,
    pub name: String,
    pub restored_path: String,
    pub size_bytes: u64,
}
