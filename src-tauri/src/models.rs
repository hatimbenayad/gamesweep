use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum LauncherKind {
    Steam,
    Epic,
    Gog,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CleanCategory {
    OrphanedGameFolder,
    LeftoverMod,
    DeadShaderCache,
    OrphanedCompatdata,
}

impl CleanCategory {
    pub fn label(&self) -> &'static str {
        match self {
            CleanCategory::OrphanedGameFolder => "Orphaned Game Folder",
            CleanCategory::LeftoverMod => "Leftover Mod",
            CleanCategory::DeadShaderCache => "Dead Shader Cache",
            CleanCategory::OrphanedCompatdata => "Orphaned Compatdata",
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
