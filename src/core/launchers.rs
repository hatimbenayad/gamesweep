use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::models::{DetectedLauncher, LauncherKind};
use crate::vdf::{parse_app_manifest, parse_library_folders, SteamAppManifest};

#[derive(Debug, Clone)]
pub struct SteamLibrary {
    pub path: PathBuf,
    pub manifests: Vec<SteamAppManifest>,
}

#[derive(Debug, Clone)]
pub struct EpicInstall {
    pub install_location: PathBuf,
    pub display_name: String,
}

#[derive(Debug, Clone)]
pub struct GogInstall {
    pub install_location: PathBuf,
    pub name: String,
}

pub fn discover_steam_libraries() -> (Vec<PathBuf>, Vec<SteamLibrary>) {
    let roots = steam_root_candidates()
        .into_iter()
        .filter(|p| p.exists())
        .collect::<Vec<_>>();
    let mut library_paths: BTreeSet<PathBuf> = BTreeSet::new();

    // Each root may itself be a library and/or contain libraryfolders.vdf
    for root in &roots {
        // If root has steamapps, treat as library
        if root.join("steamapps").is_dir() {
            library_paths.insert(normalize_path(root));
        }
        // Also check common Steam/steamapps layout
        let vdf_paths = [
            root.join("steamapps").join("libraryfolders.vdf"),
            root.join("config").join("libraryfolders.vdf"),
        ];
        for vdf_path in vdf_paths {
            if let Ok(content) = fs::read_to_string(&vdf_path) {
                for entry in parse_library_folders(&content) {
                    let p = PathBuf::from(entry.path);
                    if p.join("steamapps").is_dir() || p.exists() {
                        library_paths.insert(normalize_path(&p));
                    }
                }
            }
        }
    }

    let mut libraries = Vec::new();
    for lib_path in library_paths {
        let steamapps = lib_path.join("steamapps");
        let manifests = read_steam_manifests(&steamapps);
        libraries.push(SteamLibrary {
            path: lib_path,
            manifests,
        });
    }

    (roots, libraries)
}

fn read_steam_manifests(steamapps: &Path) -> Vec<SteamAppManifest> {
    let mut manifests = Vec::new();
    let Ok(entries) = fs::read_dir(steamapps) else {
        return manifests;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let lower = name.to_ascii_lowercase();
        if lower.starts_with("appmanifest_") && lower.ends_with(".acf") {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Some(manifest) = parse_app_manifest(&content) {
                    manifests.push(manifest);
                }
            }
        }
    }
    manifests
}

pub fn steam_root_candidates() -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if cfg!(windows) {
        if let Ok(pfx86) = std::env::var("ProgramFiles(x86)") {
            candidates.push(PathBuf::from(pfx86).join("Steam"));
        }
        if let Ok(pf) = std::env::var("ProgramFiles") {
            candidates.push(PathBuf::from(pf).join("Steam"));
        }
        candidates.push(PathBuf::from(r"C:\Steam"));
        candidates.push(PathBuf::from(r"D:\SteamLibrary"));
        candidates.push(PathBuf::from(r"E:\SteamLibrary"));
    } else {
        if let Some(home) = dirs::home_dir() {
            candidates.push(home.join(".local/share/Steam"));
            candidates.push(home.join(".steam/steam"));
            candidates.push(home.join(".steam/root"));
            candidates.push(home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
            candidates.push(home.join(".var/app/com.valvesoftware.Steam/data/Steam"));
        }
        candidates.push(PathBuf::from("/run/media/mmcblk0p1"));
        candidates.push(PathBuf::from("/run/media/mmcblk0p1/SteamLibrary"));
    }

    dedup_paths(candidates)
}

pub fn discover_epic_installs() -> (Vec<PathBuf>, Vec<EpicInstall>) {
    let mut roots: Vec<PathBuf> = Vec::new();
    let mut installs: Vec<EpicInstall> = Vec::new();

    // Windows Epic manifests
    let mut manifest_dirs: Vec<PathBuf> = Vec::new();
    if let Ok(pd) = std::env::var("ProgramData") {
        manifest_dirs.push(PathBuf::from(&pd).join("Epic/EpicGamesLauncher/Data/Manifests"));
        // Some setups
        manifest_dirs.push(PathBuf::from(&pd).join("Epic/UnrealEngineLauncher/Data/Manifests"));
    }
    if cfg!(windows) {
        manifest_dirs.push(PathBuf::from(r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests"));
    }

    for dir in manifest_dirs {
        if dir.is_dir() {
            roots.push(dir.clone());
            read_epic_manifest_dir(&dir, &mut installs);
        }
    }

    // Heroic legendary installed.json (Linux/Windows cross-platform)
    for path in heroic_legendary_installed_paths() {
        if path.is_file() {
            if let Some(parent) = path.parent() {
                roots.push(parent.to_path_buf());
            }
            read_heroic_legendary_installed(&path, &mut installs);
        }
    }

    // Dedup installs by normalized location
    let mut seen: BTreeSet<String> = BTreeSet::new();
    installs.retain(|i| {
        let key = normalize_key(&i.install_location);
        if key.is_empty() {
            return false;
        }
        seen.insert(key)
    });

    (dedup_paths(roots), installs)
}

fn read_epic_manifest_dir(dir: &Path, installs: &mut Vec<EpicInstall>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_item = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("item"))
            .unwrap_or(false);
        if !is_item {
            continue;
        }
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) else {
            continue;
        };
        let install_location = json
            .get("InstallLocation")
            .or_else(|| json.get("installLocation"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        if install_location.is_empty() {
            continue;
        }
        let display_name = json
            .get("DisplayName")
            .or_else(|| json.get("displayName"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let install_location = PathBuf::from(install_location);
        let name = if display_name.is_empty() {
            install_location
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Epic Game")
                .to_string()
        } else {
            display_name
        };
        installs.push(EpicInstall {
            install_location,
            display_name: name,
        });
    }
}

fn heroic_legendary_installed_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(home) = dirs::home_dir() {
        paths.push(home.join(".config/heroic/legendaryConfig/legendary/installed.json"));
        paths.push(home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic/legendaryConfig/legendary/installed.json"));
    }
    if cfg!(windows) {
        if let Ok(appdata) = std::env::var("APPDATA") {
            paths.push(PathBuf::from(appdata).join("heroic/legendaryConfig/legendary/installed.json"));
        }
    }
    paths
}

fn read_heroic_legendary_installed(path: &Path, installs: &mut Vec<EpicInstall>) {
    let Ok(content) = fs::read_to_string(path) else {
        return;
    };
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) else {
        return;
    };
    // Format is typically an object keyed by app name with install_path/install_size etc.
    let Some(obj) = json.as_object() else {
        return;
    };
    for (key, value) in obj {
        let install_path = value
            .get("install_path")
            .or_else(|| value.get("installPath"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        if install_path.is_empty() {
            continue;
        }
        let title = value
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or(key)
            .to_string();
        installs.push(EpicInstall {
            install_location: PathBuf::from(install_path),
            display_name: title,
        });
    }
}

pub fn discover_gog_installs() -> (Vec<PathBuf>, Vec<GogInstall>) {
    let mut roots: Vec<PathBuf> = Vec::new();
    let mut installs: Vec<GogInstall> = Vec::new();

    // Common GOG library roots
    let mut candidate_roots: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        if let Ok(pfx86) = std::env::var("ProgramFiles(x86)") {
            candidate_roots.push(PathBuf::from(pfx86).join("GOG Galaxy/Games"));
        }
        candidate_roots.push(PathBuf::from(r"C:\GOG Games"));
        if let Ok(pd) = std::env::var("ProgramData") {
            candidate_roots.push(PathBuf::from(pd).join("GOG.com/Galaxy"));
        }
    }
    if let Some(home) = dirs::home_dir() {
        candidate_roots.push(home.join("GOG Games"));
        // Heroic GOG config
        candidate_roots.push(home.join(".config/heroic/gog_store/installed.json"));
        candidate_roots.push(home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic/gog_store/installed.json"));
    }
    if cfg!(windows) {
        if let Ok(appdata) = std::env::var("APPDATA") {
            candidate_roots.push(PathBuf::from(appdata).join("heroic/gog_store/installed.json"));
        }
    }

    for candidate in candidate_roots {
        if candidate.is_file() && candidate.file_name().and_then(|n| n.to_str()) == Some("installed.json") {
            roots.push(candidate.parent().unwrap_or(&candidate).to_path_buf());
            read_heroic_gog_installed(&candidate, &mut installs);
            continue;
        }
        if candidate.is_dir() {
            roots.push(candidate.clone());
            // Scan for goggame-*.info to identify installed games
            scan_gog_root(&candidate, &mut installs);
        }
    }

    // Dedup
    let mut seen: BTreeSet<String> = BTreeSet::new();
    installs.retain(|i| {
        let key = normalize_key(&i.install_location);
        if key.is_empty() {
            return false;
        }
        seen.insert(key)
    });

    (dedup_paths(roots), installs)
}

fn scan_gog_root(root: &Path, installs: &mut Vec<GogInstall>) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        if let Some(info) = find_gog_info(&path) {
            let name = read_gog_name(&info).unwrap_or_else(|| {
                path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("GOG Game")
                    .to_string()
            });
            installs.push(GogInstall {
                install_location: path,
                name,
            });
        }
    }
}

fn find_gog_info(game_dir: &Path) -> Option<PathBuf> {
    let entries = fs::read_dir(game_dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path.file_name()?.to_str()?.to_ascii_lowercase();
        if name.starts_with("goggame-") && name.ends_with(".info") {
            return Some(path);
        }
    }
    None
}

fn read_gog_name(info_path: &Path) -> Option<String> {
    let content = fs::read_to_string(info_path).ok()?;
    let json = serde_json::from_str::<serde_json::Value>(&content).ok()?;
    json.get("name")
        .or_else(|| json.get("gameTitle"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn read_heroic_gog_installed(path: &Path, installs: &mut Vec<GogInstall>) {
    let Ok(content) = fs::read_to_string(path) else {
        return;
    };
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) else {
        return;
    };

    // Heroic GOG installed.json can be an object with "installed" array or an object map.
    if let Some(arr) = json.get("installed").and_then(|v| v.as_array()) {
        for item in arr {
            let install_path = item
                .get("install_path")
                .or_else(|| item.get("installPath"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if install_path.is_empty() {
                continue;
            }
            let name = item
                .get("appName")
                .or_else(|| item.get("app_name"))
                .and_then(|v| v.as_str())
                .unwrap_or("GOG Game")
                .to_string();
            installs.push(GogInstall {
                install_location: PathBuf::from(install_path),
                name,
            });
        }
        return;
    }

    if let Some(obj) = json.as_object() {
        for (key, value) in obj {
            let install_path = value
                .get("install_path")
                .or_else(|| value.get("installPath"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if install_path.is_empty() {
                continue;
            }
            let name = value
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or(key)
                .to_string();
            installs.push(GogInstall {
                install_location: PathBuf::from(install_path),
                name,
            });
        }
    }
}

pub fn build_steam_detected(roots: &[PathBuf], libraries: &[SteamLibrary]) -> DetectedLauncher {
    let detected = !roots.is_empty() || !libraries.is_empty();
    let root_path = roots
        .first()
        .map(|p| p.to_string_lossy().to_string())
        .or_else(|| libraries.first().map(|l| l.path.to_string_lossy().to_string()))
        .unwrap_or_default();
    let library_paths = libraries
        .iter()
        .map(|l| l.path.to_string_lossy().to_string())
        .collect::<Vec<_>>();
    let installed_count = libraries.iter().map(|l| l.manifests.len()).sum();
    DetectedLauncher {
        kind: LauncherKind::Steam,
        label: "Steam".to_string(),
        root_path,
        library_paths,
        installed_count,
        detected,
    }
}

pub fn build_epic_detected(roots: &[PathBuf], installs: &[EpicInstall]) -> DetectedLauncher {
    let detected = !roots.is_empty() || !installs.is_empty();
    let root_path = roots
        .first()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let library_paths = installs
        .iter()
        .filter_map(|i| i.install_location.parent().map(|p| p.to_string_lossy().to_string()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    DetectedLauncher {
        kind: LauncherKind::Epic,
        label: "Epic Games".to_string(),
        root_path,
        library_paths,
        installed_count: installs.len(),
        detected,
    }
}

pub fn build_gog_detected(roots: &[PathBuf], installs: &[GogInstall]) -> DetectedLauncher {
    let detected = !roots.is_empty() || !installs.is_empty();
    let root_path = roots
        .first()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let library_paths = installs
        .iter()
        .filter_map(|i| i.install_location.parent().map(|p| p.to_string_lossy().to_string()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    DetectedLauncher {
        kind: LauncherKind::Gog,
        label: "GOG Galaxy".to_string(),
        root_path,
        library_paths,
        installed_count: installs.len(),
        detected,
    }
}

const DODI_SKIP_FOLDERS: &[&str] = &[
    "_redist",
    "_commonredist",
    "directx",
    "directxredist",
    "launcher",
    ".egstore",
    "!downloads",
];

pub fn dodi_root_candidates() -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if cfg!(windows) {
        if let Ok(pfx86) = std::env::var("ProgramFiles(x86)") {
            candidates.push(PathBuf::from(pfx86).join("DODI-Repacks"));
        }
        if let Ok(pf) = std::env::var("ProgramFiles") {
            candidates.push(PathBuf::from(pf).join("DODI-Repacks"));
        }
        candidates.push(PathBuf::from(r"C:\Program Files (x86)\DODI-Repacks"));
        candidates.push(PathBuf::from(r"C:\Program Files\DODI-Repacks"));
        for drive in 'C'..='Z' {
            let root = PathBuf::from(format!("{drive}:\\"));
            candidates.push(root.join("DODI-Repacks"));
            candidates.push(root.join(r"Games\DODI-Repacks"));
        }
    } else if let Some(home) = dirs::home_dir() {
        candidates.push(home.join("DODI-Repacks"));
        candidates.push(home.join("Games/DODI-Repacks"));
        candidates.push(home.join(".wine/drive_c/Program Files (x86)/DODI-Repacks"));
    }

    dedup_paths(candidates)
}

pub fn is_dodi_runtime_folder(name: &str) -> bool {
    let lower = name.trim().to_ascii_lowercase();
    DODI_SKIP_FOLDERS.contains(&lower.as_str())
}

pub fn discover_dodi_installs_in(candidate_roots: &[PathBuf]) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let detected_roots = dedup_paths(
        candidate_roots
            .iter()
            .filter(|p| p.is_dir())
            .cloned()
            .collect(),
    );
    let mut game_dirs = Vec::new();
    for root in &detected_roots {
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if is_dodi_runtime_folder(name) {
                continue;
            }
            game_dirs.push(path);
        }
    }
    (detected_roots, dedup_paths(game_dirs))
}

pub fn discover_dodi_installs() -> (Vec<PathBuf>, Vec<PathBuf>) {
    discover_dodi_installs_in(&dodi_root_candidates())
}

pub fn build_dodi_detected(roots: &[PathBuf], game_dirs: &[PathBuf]) -> DetectedLauncher {
    DetectedLauncher {
        kind: LauncherKind::DodiRepacks,
        label: "DODI-Repacks".to_string(),
        root_path: roots
            .first()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default(),
        library_paths: roots
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect(),
        installed_count: game_dirs.len(),
        detected: !roots.is_empty(),
    }
}

pub fn normalize_path(path: &Path) -> PathBuf {
    // Normalize without requiring the path to exist; strip trailing separators.
    let s = path.to_string_lossy().to_string();
    let trimmed = s.trim_end_matches(['\\', '/']);
    if trimmed.is_empty() {
        path.to_path_buf()
    } else {
        PathBuf::from(trimmed)
    }
}

pub fn normalize_key(path: &Path) -> String {
    let s = normalize_path(path).to_string_lossy().replace('/', "\\");
    if cfg!(windows) {
        s.to_ascii_lowercase()
    } else {
        s
    }
}

fn dedup_paths(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut out = Vec::new();
    for p in paths {
        let key = normalize_key(&p);
        if key.is_empty() {
            continue;
        }
        if seen.insert(key) {
            out.push(normalize_path(&p));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn discover_dodi_installs_in_detects_games_and_skips_runtime_folders() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path().join("DODI-Repacks");
        let game = root.join("Split Fiction");
        let redist = root.join("_Redist");
        fs::create_dir_all(&game).unwrap();
        fs::create_dir_all(&redist).unwrap();
        let missing = tmp.path().join("Missing");

        let (roots, games) = discover_dodi_installs_in(&[root.clone(), root.clone(), missing]);
        assert_eq!(roots, vec![normalize_path(&root)]);
        assert_eq!(games, vec![normalize_path(&game)]);
    }

    #[test]
    fn build_dodi_detected_reports_roots_and_game_count() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path().join("DODI-Repacks");
        let game = root.join("Split Fiction");
        let detected = build_dodi_detected(std::slice::from_ref(&root), &[game]);
        assert_eq!(detected.kind, LauncherKind::DodiRepacks);
        assert_eq!(detected.label, "DODI-Repacks");
        assert_eq!(detected.root_path, root.to_string_lossy().to_string());
        assert_eq!(detected.library_paths, vec![root.to_string_lossy().to_string()]);
        assert_eq!(detected.installed_count, 1);
        assert!(detected.detected);

        let empty = build_dodi_detected(&[], &[]);
        assert!(!empty.detected);
        assert_eq!(empty.installed_count, 0);
        assert!(empty.root_path.is_empty());
        assert!(empty.library_paths.is_empty());
    }
}
