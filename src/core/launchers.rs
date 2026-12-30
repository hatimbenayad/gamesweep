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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UninstallEntry {
    pub display_name: String,
    pub install_location: PathBuf,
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
    build_generic_detected(LauncherKind::DodiRepacks, "DODI-Repacks", roots, game_dirs.len())
}

fn build_generic_detected(
    kind: LauncherKind,
    label: &str,
    roots: &[PathBuf],
    installed_count: usize,
) -> DetectedLauncher {
    DetectedLauncher {
        kind,
        label: label.to_string(),
        root_path: roots
            .first()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default(),
        library_paths: roots
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect(),
        installed_count,
        detected: !roots.is_empty(),
    }
}

fn discover_game_subdirs_in(candidate_roots: &[PathBuf]) -> (Vec<PathBuf>, Vec<PathBuf>) {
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

pub fn fitgirl_root_candidates() -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for key in ["ProgramFiles(x86)", "ProgramFiles"] {
            if let Ok(base) = std::env::var(key) {
                candidates.push(PathBuf::from(&base).join("FitGirl Repacks"));
                candidates.push(PathBuf::from(&base).join("FitGirl-Repacks"));
            }
        }
        candidates.push(PathBuf::from(r"C:\Program Files (x86)\FitGirl Repacks"));
        candidates.push(PathBuf::from(r"C:\Program Files\FitGirl Repacks"));
        for drive in 'C'..='Z' {
            let root = PathBuf::from(format!("{drive}:\\"));
            candidates.push(root.join("FitGirl Repacks"));
            candidates.push(root.join("FitGirl-Repacks"));
            candidates.push(root.join(r"Games\FitGirl Repacks"));
            candidates.push(root.join(r"Games\FitGirl-Repacks"));
        }
    } else if let Some(home) = dirs::home_dir() {
        candidates.push(home.join("FitGirl Repacks"));
        candidates.push(home.join("Games/FitGirl Repacks"));
        candidates.push(home.join(".wine/drive_c/Program Files (x86)/FitGirl Repacks"));
    }
    dedup_paths(candidates)
}

pub fn discover_fitgirl_installs_in(candidate_roots: &[PathBuf]) -> (Vec<PathBuf>, Vec<PathBuf>) {
    discover_game_subdirs_in(candidate_roots)
}

pub fn discover_fitgirl_installs() -> (Vec<PathBuf>, Vec<PathBuf>) {
    discover_fitgirl_installs_in(&fitgirl_root_candidates())
}

pub fn build_fitgirl_detected(roots: &[PathBuf], game_dirs: &[PathBuf]) -> DetectedLauncher {
    build_generic_detected(LauncherKind::FitGirl, "FitGirl Repacks", roots, game_dirs.len())
}

pub fn xbox_root_candidates() -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for drive in 'C'..='Z' {
            candidates.push(PathBuf::from(format!(r"{drive}:\XboxGames")));
        }
    }
    dedup_paths(candidates)
}

pub fn discover_xbox_installs_in(candidate_roots: &[PathBuf]) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let detected_roots = dedup_paths(
        candidate_roots
            .iter()
            .filter(|p| p.is_dir())
            .cloned()
            .collect(),
    );
    let mut installed_dirs = Vec::new();
    for root in &detected_roots {
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let has_xbox_marker = path.join("Content").join("MicrosoftGame.config").is_file()
                || path.join("MicrosoftGame.config").is_file()
                || path.join(".gamingroot").is_file();
            if has_xbox_marker {
                installed_dirs.push(path);
            }
        }
    }
    (detected_roots, dedup_paths(installed_dirs))
}

pub fn discover_xbox_installs() -> (Vec<PathBuf>, Vec<PathBuf>) {
    discover_xbox_installs_in(&xbox_root_candidates())
}

pub fn build_xbox_detected(roots: &[PathBuf], installed: &[PathBuf]) -> DetectedLauncher {
    build_generic_detected(LauncherKind::Xbox, "Xbox / Game Pass", roots, installed.len())
}

pub fn ea_root_candidates() -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        if let Ok(pf) = std::env::var("ProgramFiles") {
            candidates.push(PathBuf::from(pf).join("EA Games"));
        }
        if let Ok(pfx86) = std::env::var("ProgramFiles(x86)") {
            candidates.push(PathBuf::from(pfx86).join("Origin Games"));
        }
        for drive in 'C'..='Z' {
            let root = PathBuf::from(format!("{drive}:\\"));
            candidates.push(root.join("EA Games"));
            candidates.push(root.join("Origin Games"));
        }
    }
    dedup_paths(candidates)
}

pub fn discover_ea_installs_in(candidate_roots: &[PathBuf]) -> (Vec<PathBuf>, Vec<PathBuf>) {
    discover_game_subdirs_in(candidate_roots)
}

pub fn discover_ea_installs() -> (Vec<PathBuf>, Vec<PathBuf>) {
    discover_ea_installs_in(&ea_root_candidates())
}

pub fn build_ea_detected(roots: &[PathBuf], game_dirs: &[PathBuf]) -> DetectedLauncher {
    build_generic_detected(LauncherKind::Ea, "EA App", roots, game_dirs.len())
}

pub fn ubisoft_root_candidates() -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for key in ["ProgramFiles(x86)", "ProgramFiles"] {
            if let Ok(base) = std::env::var(key) {
                candidates.push(PathBuf::from(base).join(r"Ubisoft\Ubisoft Game Launcher\games"));
            }
        }
        for drive in 'C'..='Z' {
            candidates.push(PathBuf::from(format!(
                r"{drive}:\Ubisoft Game Launcher\games"
            )));
        }
    }
    dedup_paths(candidates)
}

pub fn discover_ubisoft_installs_in(candidate_roots: &[PathBuf]) -> (Vec<PathBuf>, Vec<PathBuf>) {
    discover_game_subdirs_in(candidate_roots)
}

pub fn discover_ubisoft_installs() -> (Vec<PathBuf>, Vec<PathBuf>) {
    discover_ubisoft_installs_in(&ubisoft_root_candidates())
}

pub fn build_ubisoft_detected(roots: &[PathBuf], game_dirs: &[PathBuf]) -> DetectedLauncher {
    build_generic_detected(LauncherKind::Ubisoft, "Ubisoft Connect", roots, game_dirs.len())
}

pub fn battlenet_root_candidates() -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for drive in 'C'..='Z' {
            let root = PathBuf::from(format!("{drive}:\\"));
            candidates.push(root.join("Battle.net"));
            candidates.push(root.join(r"Games\Battle.net"));
        }
    }
    dedup_paths(candidates)
}

pub fn discover_battlenet_installs_in(candidate_roots: &[PathBuf]) -> (Vec<PathBuf>, Vec<PathBuf>) {
    discover_game_subdirs_in(candidate_roots)
}

pub fn discover_battlenet_installs() -> (Vec<PathBuf>, Vec<PathBuf>) {
    discover_battlenet_installs_in(&battlenet_root_candidates())
}

pub fn build_battlenet_detected(roots: &[PathBuf], game_dirs: &[PathBuf]) -> DetectedLauncher {
    build_generic_detected(LauncherKind::BattleNet, "Battle.net", roots, game_dirs.len())
}

pub fn parse_reg_uninstall_output(output: &str) -> Vec<UninstallEntry> {
    let mut entries = Vec::new();
    let mut current_name: Option<String> = None;
    let mut current_install: Option<PathBuf> = None;
    let mut current_uninstall_parent: Option<PathBuf> = None;

    let flush = |entries: &mut Vec<UninstallEntry>,
                 name: &mut Option<String>,
                 install: &mut Option<PathBuf>,
                 uninst_parent: &mut Option<PathBuf>| {
        let loc = install.take().or_else(|| uninst_parent.take());
        let display = name.take();
        if let Some(loc) = loc {
            if !loc.as_os_str().is_empty() {
                let display_name = display.unwrap_or_else(|| {
                    loc.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("Installed App")
                        .to_string()
                });
                entries.push(UninstallEntry {
                    display_name,
                    install_location: normalize_path(&loc),
                });
            }
        }
    };

    for raw_line in output.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            flush(
                &mut entries,
                &mut current_name,
                &mut current_install,
                &mut current_uninstall_parent,
            );
            continue;
        }
        if line.starts_with("HKEY_") {
            flush(
                &mut entries,
                &mut current_name,
                &mut current_install,
                &mut current_uninstall_parent,
            );
            continue;
        }
        if let Some((key, val)) = parse_reg_value_line(line) {
            if key.eq_ignore_ascii_case("DisplayName") && !val.is_empty() {
                current_name = Some(val.to_string());
            } else if key.eq_ignore_ascii_case("InstallLocation") && !val.is_empty() {
                let cleaned = val.trim().trim_matches('"').trim();
                if !cleaned.is_empty() {
                    current_install = Some(PathBuf::from(cleaned));
                }
            } else if key.eq_ignore_ascii_case("UninstallString") && !val.is_empty() {
                if let Some(exe_path) = extract_exe_path_from_uninstall_string(val) {
                    if let Some(parent) = Path::new(&exe_path).parent() {
                        if !parent.as_os_str().is_empty() {
                            current_uninstall_parent = Some(parent.to_path_buf());
                        }
                    }
                }
            }
        }
    }
    flush(
        &mut entries,
        &mut current_name,
        &mut current_install,
        &mut current_uninstall_parent,
    );

    let mut seen: BTreeSet<String> = BTreeSet::new();
    entries.retain(|e| {
        let key = normalize_key(&e.install_location);
        !key.is_empty() && seen.insert(key)
    });
    entries
}

fn parse_reg_value_line(line: &str) -> Option<(&str, &str)> {
    for reg_type in ["REG_SZ", "REG_EXPAND_SZ"] {
        if let Some(idx) = line.find(reg_type) {
            let key = line[..idx].trim();
            let val = line[idx + reg_type.len()..].trim();
            if !key.is_empty() {
                return Some((key, val));
            }
        }
    }
    None
}

fn extract_exe_path_from_uninstall_string(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix('"') {
        let end = rest.find('"')?;
        let candidate = rest[..end].trim();
        if candidate.to_ascii_lowercase().ends_with(".exe") {
            return Some(candidate.to_string());
        }
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if let Some(idx) = lower.find(".exe") {
        return Some(trimmed[..idx + 4].trim().to_string());
    }
    None
}

#[cfg(windows)]
pub fn discover_windows_uninstall_entries() -> Vec<UninstallEntry> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const KEYS: &[&str] = &[
        r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
    ];

    let mut all = Vec::new();
    for key in KEYS {
        let output = Command::new("reg")
            .args(["query", key, "/s"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        if let Ok(out) = output {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                all.extend(parse_reg_uninstall_output(&text));
            }
        }
    }
    let mut seen: BTreeSet<String> = BTreeSet::new();
    all.retain(|e| {
        let key = normalize_key(&e.install_location);
        !key.is_empty() && seen.insert(key)
    });
    all
}

#[cfg(not(windows))]
pub fn discover_windows_uninstall_entries() -> Vec<UninstallEntry> {
    Vec::new()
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

    #[test]
    fn parse_reg_uninstall_output_extracts_install_location_and_uninstall_parent() {
        let sample = r#"
HKEY_LOCAL_MACHINE\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\SplitFiction_is1
    DisplayName    REG_SZ    Split Fiction
    InstallLocation    REG_SZ    C:\Program Files (x86)\DODI-Repacks\Split Fiction\

HKEY_CURRENT_USER\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\FitGirlGame_is1
    DisplayName    REG_SZ    Cyberpunk 2077
    UninstallString    REG_SZ    "D:\FitGirl Repacks\Cyberpunk 2077\unins000.exe" /SILENT
"#;
        let entries = parse_reg_uninstall_output(sample);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].display_name, "Split Fiction");
        assert_eq!(
            entries[0].install_location,
            PathBuf::from(r"C:\Program Files (x86)\DODI-Repacks\Split Fiction")
        );
        assert_eq!(entries[1].display_name, "Cyberpunk 2077");
        assert_eq!(
            entries[1].install_location,
            PathBuf::from(r"D:\FitGirl Repacks\Cyberpunk 2077")
        );
    }

    #[test]
    fn discover_fitgirl_and_xbox_installs_in_work_with_tempdir() {
        let tmp = TempDir::new().unwrap();
        let fg_root = tmp.path().join("FitGirl Repacks");
        let fg_game = fg_root.join("Hades II");
        fs::create_dir_all(&fg_game).unwrap();

        let (fg_roots, fg_games) = discover_fitgirl_installs_in(std::slice::from_ref(&fg_root));
        assert_eq!(fg_roots, vec![normalize_path(&fg_root)]);
        assert_eq!(fg_games, vec![normalize_path(&fg_game)]);

        let xbox_root = tmp.path().join("XboxGames");
        let xbox_game = xbox_root.join("Starfield");
        fs::create_dir_all(xbox_game.join("Content")).unwrap();
        fs::write(xbox_game.join("Content/MicrosoftGame.config"), "<Game/>").unwrap();
        let xbox_orphan = xbox_root.join("OldXboxLeftover");
        fs::create_dir_all(&xbox_orphan).unwrap();

        let (x_roots, x_installed) = discover_xbox_installs_in(std::slice::from_ref(&xbox_root));
        assert_eq!(x_roots, vec![normalize_path(&xbox_root)]);
        assert_eq!(x_installed, vec![normalize_path(&xbox_game)]);
    }
}
