use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use walkdir::WalkDir;

use crate::launchers::{
    build_battlenet_detected, build_dodi_detected, build_ea_detected, build_epic_detected,
    build_fitgirl_detected, build_gog_detected, build_steam_detected, build_ubisoft_detected,
    build_xbox_detected, discover_battlenet_installs, discover_dodi_installs, discover_ea_installs,
    discover_epic_installs, discover_fitgirl_installs, discover_gog_installs,
    discover_steam_libraries, discover_ubisoft_installs, discover_windows_uninstall_entries,
    discover_xbox_installs, is_dodi_runtime_folder, normalize_key, EpicInstall, GogInstall,
    SteamLibrary,
};
use crate::models::{
    CandidateItem, CategoryBreakdown, CleanCategory, DetectedLauncher, LauncherKind, ScanRequest,
    ScanSummary,
};
use crate::safety::{inspect_save_shield_at, is_safe_candidate_path};

const STEAM_SKIP_COMMON: &[&str] = &[
    "steamworks shared",
    "steam controller configs",
];

const LAUNCHER_RUNTIME_FOLDERS: &[&str] = &[
    "launcher",
    "directxredist",
    "epic online services",
    "!downloads",
    ".egstore",
];

#[derive(Debug, Clone, Default)]
pub struct ScanRoots {
    pub steam_libraries: Vec<SteamLibrary>,
    pub epic_installs: Vec<EpicInstall>,
    pub gog_installs: Vec<GogInstall>,
    pub dodi_roots: Vec<PathBuf>,
    pub fitgirl_roots: Vec<PathBuf>,
    pub xbox_roots: Vec<PathBuf>,
    pub ea_roots: Vec<PathBuf>,
    pub ubisoft_roots: Vec<PathBuf>,
    pub battlenet_roots: Vec<PathBuf>,
    pub windows_uninstall_paths: BTreeSet<String>,
    pub include_gpu_caches: bool,
    pub gpu_cache_roots: Vec<PathBuf>,
    pub custom_folders: Vec<PathBuf>,
}

pub fn detect_launchers() -> Result<Vec<DetectedLauncher>, String> {
    let (steam_roots, steam_libs) = discover_steam_libraries();
    let (epic_roots, epic_installs) = discover_epic_installs();
    let (gog_roots, gog_installs) = discover_gog_installs();
    let (dodi_roots, dodi_games) = discover_dodi_installs();
    let (fitgirl_roots, fitgirl_games) = discover_fitgirl_installs();
    let (xbox_roots, xbox_games) = discover_xbox_installs();
    let (ea_roots, ea_games) = discover_ea_installs();
    let (ubisoft_roots, ubisoft_games) = discover_ubisoft_installs();
    let (battlenet_roots, battlenet_games) = discover_battlenet_installs();

    Ok(vec![
        build_steam_detected(&steam_roots, &steam_libs),
        build_epic_detected(&epic_roots, &epic_installs),
        build_gog_detected(&gog_roots, &gog_installs),
        build_dodi_detected(&dodi_roots, &dodi_games),
        build_fitgirl_detected(&fitgirl_roots, &fitgirl_games),
        build_xbox_detected(&xbox_roots, &xbox_games),
        build_ea_detected(&ea_roots, &ea_games),
        build_ubisoft_detected(&ubisoft_roots, &ubisoft_games),
        build_battlenet_detected(&battlenet_roots, &battlenet_games),
    ])
}

pub fn scan_storage(request: ScanRequest) -> Result<ScanSummary, String> {
    let start = Instant::now();

    let include_steam = request.include_steam.unwrap_or(true);
    let include_epic = request.include_epic.unwrap_or(true);
    let include_gog = request.include_gog.unwrap_or(true);
    let include_dodi = request.include_dodi.unwrap_or(true);
    let include_gpu_caches = request.include_gpu_caches.unwrap_or(false);

    let (steam_roots, steam_libs) = if include_steam {
        discover_steam_libraries()
    } else {
        (Vec::new(), Vec::new())
    };
    let (epic_roots, epic_installs) = if include_epic {
        discover_epic_installs()
    } else {
        (Vec::new(), Vec::new())
    };
    let (gog_roots, gog_installs) = if include_gog {
        discover_gog_installs()
    } else {
        (Vec::new(), Vec::new())
    };
    let (dodi_roots, dodi_games) = if include_dodi {
        discover_dodi_installs()
    } else {
        (Vec::new(), Vec::new())
    };
    let (fitgirl_roots, fitgirl_games) = discover_fitgirl_installs();
    let (xbox_roots, xbox_games) = discover_xbox_installs();
    let (ea_roots, ea_games) = discover_ea_installs();
    let (ubisoft_roots, ubisoft_games) = discover_ubisoft_installs();
    let (battlenet_roots, battlenet_games) = discover_battlenet_installs();
    let windows_uninstall_paths: BTreeSet<String> = discover_windows_uninstall_entries()
        .into_iter()
        .map(|e| normalize_key(&e.install_location))
        .filter(|k| !k.is_empty())
        .collect();
    let gpu_cache_roots = if include_gpu_caches {
        default_gpu_and_crash_cache_roots()
    } else {
        Vec::new()
    };

    let launchers = vec![
        build_steam_detected(&steam_roots, &steam_libs),
        build_epic_detected(&epic_roots, &epic_installs),
        build_gog_detected(&gog_roots, &gog_installs),
        build_dodi_detected(&dodi_roots, &dodi_games),
        build_fitgirl_detected(&fitgirl_roots, &fitgirl_games),
        build_xbox_detected(&xbox_roots, &xbox_games),
        build_ea_detected(&ea_roots, &ea_games),
        build_ubisoft_detected(&ubisoft_roots, &ubisoft_games),
        build_battlenet_detected(&battlenet_roots, &battlenet_games),
    ];

    let custom_folders = request
        .custom_folders
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .collect::<Vec<_>>();

    let roots = ScanRoots {
        steam_libraries: steam_libs,
        epic_installs,
        gog_installs,
        dodi_roots,
        fitgirl_roots,
        xbox_roots,
        ea_roots,
        ubisoft_roots,
        battlenet_roots,
        windows_uninstall_paths,
        include_gpu_caches,
        gpu_cache_roots,
        custom_folders,
    };

    let mut items = scan_with_roots(&roots, SystemTime::now());

    // Sort deterministically: category, then size desc, then path
    items.sort_by(|a, b| {
        category_rank(&a.category)
            .cmp(&category_rank(&b.category))
            .then_with(|| b.size_bytes.cmp(&a.size_bytes))
            .then_with(|| a.path.to_lowercase().cmp(&b.path.to_lowercase()))
    });

    let total_reclaimable_bytes = items.iter().map(|i| i.size_bytes).sum::<u64>();
    let safe_to_clean_bytes = items
        .iter()
        .filter(|i| !i.save_shield.locked)
        .map(|i| i.size_bytes)
        .sum::<u64>();
    let shielded_item_count = items.iter().filter(|i| i.save_shield.locked).count();
    let categories = build_category_breakdown(&items);

    Ok(ScanSummary {
        scanned_at: chrono::Utc::now().to_rfc3339(),
        duration_ms: start.elapsed().as_millis() as u64,
        total_reclaimable_bytes,
        safe_to_clean_bytes,
        shielded_item_count,
        launchers,
        categories,
        items,
    })
}

fn category_rank(cat: &CleanCategory) -> u8 {
    match cat {
        CleanCategory::OrphanedGameFolder => 0,
        CleanCategory::LeftoverMod => 1,
        CleanCategory::DeadShaderCache => 2,
        CleanCategory::OrphanedCompatdata => 3,
        CleanCategory::Redistributable => 4,
    }
}

pub fn scan_with_roots(roots: &ScanRoots, now: SystemTime) -> Vec<CandidateItem> {
    let mut items: Vec<CandidateItem> = Vec::new();
    let mut seen_paths: BTreeSet<String> = BTreeSet::new();

    // Build known installed path sets for cross-launcher safety
    let known_epic_paths: BTreeSet<String> = roots
        .epic_installs
        .iter()
        .map(|i| normalize_key(&i.install_location))
        .collect();
    let known_gog_paths: BTreeSet<String> = roots
        .gog_installs
        .iter()
        .map(|i| normalize_key(&i.install_location))
        .collect();
    // Steam keeps shadercache/compatdata/workshop in the primary library even when the
    // game's appmanifest lives on another drive/SD card, so cross-reference globally.
    let all_steam_installed_ids: BTreeSet<String> = roots
        .steam_libraries
        .iter()
        .flat_map(|l| l.manifests.iter().map(|m| m.appid.trim().to_string()))
        .filter(|s| !s.is_empty())
        .collect();

    // Steam
    for library in &roots.steam_libraries {
        scan_steam_library(
            library,
            &all_steam_installed_ids,
            &known_epic_paths,
            &known_gog_paths,
            now,
            &mut items,
            &mut seen_paths,
        );
    }

    // Epic: scan parent dirs of install locations for unreferenced leftovers
    scan_epic_leftovers(&roots.epic_installs, now, &mut items, &mut seen_paths);

    // GOG: scan known GOG roots for orphaned/mod folders
    scan_gog_leftovers(&roots.gog_installs, now, &mut items, &mut seen_paths);

    // DODI-Repacks, FitGirl, EA App, Ubisoft Connect, Battle.net
    scan_standalone_library(
        &roots.dodi_roots,
        LauncherKind::DodiRepacks,
        "DODI-Repacks",
        &known_epic_paths,
        &known_gog_paths,
        &roots.windows_uninstall_paths,
        now,
        &mut items,
        &mut seen_paths,
    );
    scan_standalone_library(
        &roots.fitgirl_roots,
        LauncherKind::FitGirl,
        "FitGirl Repacks",
        &known_epic_paths,
        &known_gog_paths,
        &roots.windows_uninstall_paths,
        now,
        &mut items,
        &mut seen_paths,
    );
    scan_standalone_library(
        &roots.ea_roots,
        LauncherKind::Ea,
        "EA App",
        &known_epic_paths,
        &known_gog_paths,
        &roots.windows_uninstall_paths,
        now,
        &mut items,
        &mut seen_paths,
    );
    scan_standalone_library(
        &roots.ubisoft_roots,
        LauncherKind::Ubisoft,
        "Ubisoft Connect",
        &known_epic_paths,
        &known_gog_paths,
        &roots.windows_uninstall_paths,
        now,
        &mut items,
        &mut seen_paths,
    );
    scan_standalone_library(
        &roots.battlenet_roots,
        LauncherKind::BattleNet,
        "Battle.net",
        &known_epic_paths,
        &known_gog_paths,
        &roots.windows_uninstall_paths,
        now,
        &mut items,
        &mut seen_paths,
    );

    // Xbox / Game Pass
    scan_xbox_leftovers(&roots.xbox_roots, now, &mut items, &mut seen_paths);

    // Opt-in GPU & Crash Caches
    if roots.include_gpu_caches {
        scan_gpu_and_crash_caches(&roots.gpu_cache_roots, now, &mut items, &mut seen_paths);
    }

    let known_auto_roots: BTreeSet<String> = roots
        .dodi_roots
        .iter()
        .chain(roots.fitgirl_roots.iter())
        .chain(roots.xbox_roots.iter())
        .chain(roots.ea_roots.iter())
        .chain(roots.ubisoft_roots.iter())
        .chain(roots.battlenet_roots.iter())
        .map(|p| normalize_key(p))
        .collect();

    // Custom folders
    for folder in &roots.custom_folders {
        if known_auto_roots.contains(&normalize_key(folder)) {
            continue;
        }
        scan_custom_folder(
            folder,
            &roots.steam_libraries,
            &all_steam_installed_ids,
            &known_epic_paths,
            &known_gog_paths,
            now,
            &mut items,
            &mut seen_paths,
        );
    }

    items
}

#[allow(clippy::too_many_arguments)]
fn scan_steam_library(
    library: &SteamLibrary,
    all_installed_ids: &BTreeSet<String>,
    known_epic_paths: &BTreeSet<String>,
    known_gog_paths: &BTreeSet<String>,
    now: SystemTime,
    items: &mut Vec<CandidateItem>,
    seen_paths: &mut BTreeSet<String>,
) {
    let steamapps = library.path.join("steamapps");
    if !steamapps.is_dir() {
        return;
    }

    let installed_dirs: BTreeSet<String> = library
        .manifests
        .iter()
        .map(|m| normalize_dir_name(&m.installdir))
        .filter(|s| !s.is_empty())
        .collect();

    // common/*
    let common = steamapps.join("common");
    if common.is_dir() {
        if let Ok(entries) = fs::read_dir(&common) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let Some(name) = path.file_name().and_then(OsStr::to_str) else {
                    continue;
                };
                if should_skip_steam_common_name(name) {
                    continue;
                }
                let norm = normalize_dir_name(name);
                if installed_dirs.contains(&norm) {
                    scan_redistributables_in_game_dir(
                        &path,
                        name,
                        LauncherKind::Steam,
                        now,
                        items,
                        seen_paths,
                    );
                    continue;
                }
                // Skip if this path is a known Epic/GOG install
                let key = normalize_key(&path);
                if known_epic_paths.contains(&key) || known_gog_paths.contains(&key) {
                    continue;
                }
                if !is_safe_candidate_path(&path) {
                    continue;
                }

                let category = classify_unreferenced_common_dir(&path);
                let reason = match category {
                    CleanCategory::LeftoverMod => format!(
                        "Folder '{}' in steamapps/common is not referenced by any installed Steam manifest and looks like mod leftovers.",
                        name
                    ),
                    CleanCategory::OrphanedGameFolder => format!(
                        "Folder '{}' in steamapps/common is not referenced by any installed Steam manifest.",
                        name
                    ),
                    _ => format!("Folder '{}' is not referenced by any installed Steam manifest.", name),
                };
                push_candidate(
                    items,
                    seen_paths,
                    &path,
                    name.to_string(),
                    LauncherKind::Steam,
                    category,
                    reason,
                    None,
                    now,
                );
            }
        }
    }

    // workshop/content/<appid>
    let workshop_content = steamapps.join("workshop").join("content");
    scan_numeric_cache_dir(
        &workshop_content,
        all_installed_ids,
        LauncherKind::Steam,
        CleanCategory::LeftoverMod,
        "Steam Workshop content",
        now,
        items,
        seen_paths,
        true, // skip 0
    );

    // shadercache/<appid>
    let shadercache = steamapps.join("shadercache");
    scan_numeric_cache_dir(
        &shadercache,
        all_installed_ids,
        LauncherKind::Steam,
        CleanCategory::DeadShaderCache,
        "Steam shader cache",
        now,
        items,
        seen_paths,
        true,
    );

    // compatdata/<appid>
    let compatdata = steamapps.join("compatdata");
    scan_numeric_cache_dir(
        &compatdata,
        all_installed_ids,
        LauncherKind::Steam,
        CleanCategory::OrphanedCompatdata,
        "Steam compatdata",
        now,
        items,
        seen_paths,
        true,
    );
}

#[allow(clippy::too_many_arguments)]
fn scan_numeric_cache_dir(
    root: &Path,
    installed_ids: &BTreeSet<String>,
    launcher: LauncherKind,
    category: CleanCategory,
    label: &str,
    now: SystemTime,
    items: &mut Vec<CandidateItem>,
    seen_paths: &mut BTreeSet<String>,
    skip_zero: bool,
) {
    if !root.is_dir() {
        return;
    }
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(OsStr::to_str) else {
            continue;
        };
        let trimmed = name.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !trimmed.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if skip_zero && trimmed == "0" {
            continue;
        }
        if installed_ids.contains(trimmed) {
            continue;
        }
        if !is_safe_candidate_path(&path) {
            continue;
        }
        let reason = format!(
            "{} for app {} is not referenced by any installed Steam manifest.",
            label, trimmed
        );
        push_candidate(
            items,
            seen_paths,
            &path,
            format!("{} {}", label, trimmed),
            launcher.clone(),
            category.clone(),
            reason,
            Some(trimmed.to_string()),
            now,
        );
    }
}

fn is_known_launcher_runtime_folder(name: &str) -> bool {
    let lower = name.trim().to_ascii_lowercase();
    LAUNCHER_RUNTIME_FOLDERS.contains(&lower.as_str())
}

fn should_skip_steam_common_name(name: &str) -> bool {
    let lower = name.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return true;
    }
    if STEAM_SKIP_COMMON.iter().any(|s| *s == lower) {
        return true;
    }
    if lower.starts_with("proton ") || lower == "proton" {
        return true;
    }
    if lower.starts_with("steamlinuxruntime") {
        return true;
    }
    // SteamVR and other shared redistributables sometimes appear; be conservative only for known shared
    false
}

fn classify_unreferenced_common_dir(path: &Path) -> CleanCategory {
    if looks_like_mod_leftover(path) {
        CleanCategory::LeftoverMod
    } else {
        CleanCategory::OrphanedGameFolder
    }
}

fn looks_like_mod_leftover(path: &Path) -> bool {
    let mod_markers = [
        "bepinex",
        "melonloader",
        "mods",
        "red4ext",
        "ue4ss",
        "skse",
        "plugins",
        "mod",
        "scripts",
    ];
    let mut marker_hits = 0usize;
    let mut has_exe = false;
    let mut total_entries = 0usize;

    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            total_entries += 1;
            let p = entry.path();
            let name = p
                .file_name()
                .and_then(OsStr::to_str)
                .unwrap_or("")
                .to_ascii_lowercase();
            if p.is_dir() && mod_markers.iter().any(|m| name == *m) {
                marker_hits += 1;
            }
            if p.is_file() {
                if let Some(ext) = p.extension().and_then(OsStr::to_str) {
                    let ext = ext.to_ascii_lowercase();
                    if ext == "exe" || ext == "x86_64" || ext == "x86" {
                        // Heuristic: top-level executable suggests a game/app, not just mods
                        // but keep looking; some mod folders may include loaders.
                        if name != "modinstaller.exe" && !name.contains("loader") {
                            has_exe = true;
                        }
                    }
                }
            }
        }
    }

    // Mod-only leftover: has mod markers and no obvious game executable, or is very small/mod-ish.
    if marker_hits > 0 && !has_exe {
        return true;
    }
    // Tiny leftover directory with just a mod folder
    if marker_hits > 0 && total_entries <= 3 {
        return true;
    }
    false
}

fn scan_epic_leftovers(
    installs: &[EpicInstall],
    now: SystemTime,
    items: &mut Vec<CandidateItem>,
    seen_paths: &mut BTreeSet<String>,
) {
    let installed: BTreeSet<String> = installs.iter().map(|i| normalize_key(&i.install_location)).collect();
    let mut parents: BTreeSet<PathBuf> = BTreeSet::new();
    for inst in installs {
        if let Some(parent) = inst.install_location.parent() {
            parents.insert(parent.to_path_buf());
        }
    }
    // Also consider common Epic roots even if no manifests found? No - only scan known parents.
    for parent in parents {
        let Ok(entries) = fs::read_dir(&parent) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let key = normalize_key(&path);
            if installed.contains(&key) {
                continue;
            }
            if !is_safe_candidate_path(&path) {
                continue;
            }
            // Skip if it looks like an active GOG game
            if has_gog_info(&path) {
                continue;
            }
            let Some(name) = path.file_name().and_then(OsStr::to_str) else {
                continue;
            };
            if is_known_launcher_runtime_folder(name) {
                continue;
            }
            // Heuristic: only flag if it looks like a leftover mod folder or an orphaned game-like folder
            // that is not referenced. Epic libraries usually only contain games; an unreferenced dir is suspicious.
            let category = if looks_like_mod_leftover(&path) {
                CleanCategory::LeftoverMod
            } else {
                CleanCategory::OrphanedGameFolder
            };
            let reason = match category {
                CleanCategory::LeftoverMod => format!(
                    "Folder '{}' is not referenced by any Epic manifest and looks like mod leftovers.",
                    name
                ),
                _ => format!(
                    "Folder '{}' is in an Epic install location but not referenced by any Epic manifest.",
                    name
                ),
            };
            push_candidate(
                items,
                seen_paths,
                &path,
                name.to_string(),
                LauncherKind::Epic,
                category,
                reason,
                None,
                now,
            );
        }
    }
}

fn scan_gog_leftovers(
    installs: &[GogInstall],
    now: SystemTime,
    items: &mut Vec<CandidateItem>,
    seen_paths: &mut BTreeSet<String>,
) {
    let installed: BTreeSet<String> = installs.iter().map(|i| normalize_key(&i.install_location)).collect();
    let mut parents: BTreeSet<PathBuf> = BTreeSet::new();
    for inst in installs {
        if let Some(parent) = inst.install_location.parent() {
            parents.insert(parent.to_path_buf());
        }
    }
    for parent in parents {
        let Ok(entries) = fs::read_dir(&parent) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let key = normalize_key(&path);
            if installed.contains(&key) {
                continue;
            }
            if has_gog_info(&path) {
                // Has goggame info but wasn't in manifests list - treat as active
                continue;
            }
            if !is_safe_candidate_path(&path) {
                continue;
            }
            let Some(name) = path.file_name().and_then(OsStr::to_str) else {
                continue;
            };
            if is_known_launcher_runtime_folder(name) {
                continue;
            }
            let category = if looks_like_mod_leftover(&path) {
                CleanCategory::LeftoverMod
            } else {
                CleanCategory::OrphanedGameFolder
            };
            let reason = match category {
                CleanCategory::LeftoverMod => format!(
                    "Folder '{}' is not referenced by any GOG install manifest and looks like mod leftovers.",
                    name
                ),
                _ => format!(
                    "Folder '{}' is in a GOG library but not referenced by any GOG install manifest.",
                    name
                ),
            };
            push_candidate(
                items,
                seen_paths,
                &path,
                name.to_string(),
                LauncherKind::Gog,
                category,
                reason,
                None,
                now,
            );
        }
    }
}

const REDIST_DIR_NAMES: &[&str] = &[
    "_commonredist",
    "_redist",
    "redist",
    "directx",
    "directxredist",
    "vcredist",
];

fn scan_redistributables_in_game_dir(
    game_dir: &Path,
    game_name: &str,
    launcher: LauncherKind,
    now: SystemTime,
    items: &mut Vec<CandidateItem>,
    seen_paths: &mut BTreeSet<String>,
) {
    let Ok(entries) = fs::read_dir(game_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(OsStr::to_str) else {
            continue;
        };
        let lower = name.trim().to_ascii_lowercase();
        if !REDIST_DIR_NAMES.contains(&lower.as_str()) {
            continue;
        }
        if !is_safe_candidate_path(&path) {
            continue;
        }
        let reason = format!(
            "Redundant redistributable installer folder '{}' inside '{}' (safe to remove after first-time setup).",
            name, game_name
        );
        push_candidate(
            items,
            seen_paths,
            &path,
            format!("{game_name} / {name}"),
            launcher.clone(),
            CleanCategory::Redistributable,
            reason,
            None,
            now,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn scan_standalone_library(
    roots: &[PathBuf],
    launcher: LauncherKind,
    launcher_name: &str,
    known_epic_paths: &BTreeSet<String>,
    known_gog_paths: &BTreeSet<String>,
    windows_uninstall_paths: &BTreeSet<String>,
    now: SystemTime,
    items: &mut Vec<CandidateItem>,
    seen_paths: &mut BTreeSet<String>,
) {
    for root in roots {
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let Some(name) = path.file_name().and_then(OsStr::to_str) else {
                continue;
            };
            if is_dodi_runtime_folder(name) || is_known_launcher_runtime_folder(name) {
                continue;
            }
            let key = normalize_key(&path);
            if known_epic_paths.contains(&key) || known_gog_paths.contains(&key) {
                continue;
            }
            if has_gog_info(&path) || has_appmanifest(&path) || path.join("steamapps").is_dir() {
                continue;
            }
            if !is_safe_candidate_path(&path) {
                continue;
            }

            if looks_like_mod_leftover(&path) {
                let reason = format!(
                    "Folder '{}' in {} library ('{}') looks like mod leftovers.",
                    name,
                    launcher_name,
                    root.to_string_lossy()
                );
                push_candidate(
                    items,
                    seen_paths,
                    &path,
                    name.to_string(),
                    launcher.clone(),
                    CleanCategory::LeftoverMod,
                    reason,
                    None,
                    now,
                );
                continue;
            }

            let in_registry = windows_uninstall_paths.contains(&key);
            let has_executables = contains_executable_files(&path);
            let active_install = in_registry || has_executables;
            let reason = if in_registry {
                format!(
                    "Registered in Windows Uninstall registry under {} ('{}') — active install, unchecked by default.",
                    launcher_name,
                    root.to_string_lossy()
                )
            } else if has_executables {
                format!(
                    "Detected in {} library ('{}'). Active game executables present — unchecked by default until you select it.",
                    launcher_name,
                    root.to_string_lossy()
                )
            } else {
                format!(
                    "Folder '{}' in {} library ('{}') contains no detected executables or Windows Uninstall entry.",
                    name,
                    launcher_name,
                    root.to_string_lossy()
                )
            };
            push_candidate_with_default(
                items,
                seen_paths,
                &path,
                name.to_string(),
                launcher.clone(),
                CleanCategory::OrphanedGameFolder,
                reason,
                None,
                now,
                !active_install,
            );
        }
    }
}

fn scan_xbox_leftovers(
    xbox_roots: &[PathBuf],
    now: SystemTime,
    items: &mut Vec<CandidateItem>,
    seen_paths: &mut BTreeSet<String>,
) {
    for root in xbox_roots {
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let Some(name) = path.file_name().and_then(OsStr::to_str) else {
                continue;
            };
            if is_dodi_runtime_folder(name) || is_known_launcher_runtime_folder(name) {
                continue;
            }
            let is_active = path.join("Content").join("MicrosoftGame.config").is_file()
                || path.join("MicrosoftGame.config").is_file()
                || path.join(".gamingroot").is_file();
            if is_active {
                scan_redistributables_in_game_dir(
                    &path,
                    name,
                    LauncherKind::Xbox,
                    now,
                    items,
                    seen_paths,
                );
                continue;
            }
            if !is_safe_candidate_path(&path) {
                continue;
            }
            let reason = format!(
                "Folder '{}' in XboxGames ('{}') has no MicrosoftGame.config manifest.",
                name,
                root.to_string_lossy()
            );
            push_candidate(
                items,
                seen_paths,
                &path,
                name.to_string(),
                LauncherKind::Xbox,
                CleanCategory::OrphanedGameFolder,
                reason,
                None,
                now,
            );
        }
    }
}

fn default_gpu_and_crash_cache_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if cfg!(windows) {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let base = PathBuf::from(local);
            roots.push(base.join(r"NVIDIA\DXCache"));
            roots.push(base.join(r"NVIDIA\GLCache"));
            roots.push(base.join(r"AMD\DxCache"));
            roots.push(base.join("CrashDumps"));
            roots.push(base.join(r"UnrealEngine\Common\DerivedDataCache"));
        }
    } else if let Some(home) = dirs::home_dir() {
        roots.push(home.join(".cache/nvidia/GLCache"));
        roots.push(home.join(".cache/mesa_shader_cache"));
    }
    roots.into_iter().filter(|p| p.is_dir()).collect()
}

fn scan_gpu_and_crash_caches(
    cache_roots: &[PathBuf],
    now: SystemTime,
    items: &mut Vec<CandidateItem>,
    seen_paths: &mut BTreeSet<String>,
) {
    for path in cache_roots {
        if !path.is_dir() || !is_safe_candidate_path(path) {
            continue;
        }
        let label = path
            .file_name()
            .and_then(OsStr::to_str)
            .unwrap_or("GPU / Crash Cache");
        let parent_hint = path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(OsStr::to_str)
            .unwrap_or("System");
        let display = format!("{parent_hint} / {label}");
        let reason = format!(
            "Opt-in GPU shader cache or crash dump directory ('{}'). Rebuilt automatically by drivers/games if removed.",
            path.to_string_lossy()
        );
        push_candidate_with_default(
            items,
            seen_paths,
            path,
            display,
            LauncherKind::Custom,
            CleanCategory::DeadShaderCache,
            reason,
            None,
            now,
            false,
        );
    }
}

fn contains_executable_files(path: &Path) -> bool {
    const EXE_EXTENSIONS: &[&str] = &["exe", "bat", "cmd", "msi"];
    for entry in WalkDir::new(path)
        .follow_links(false)
        .max_depth(5)
        .into_iter()
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() {
            continue;
        }
        if let Some(ext) = entry.path().extension().and_then(OsStr::to_str) {
            let lower = ext.to_ascii_lowercase();
            if EXE_EXTENSIONS.iter().any(|e| *e == lower) {
                return true;
            }
        }
    }
    false
}

#[allow(clippy::too_many_arguments)]
fn scan_custom_folder(
    folder: &Path,
    steam_libraries: &[SteamLibrary],
    all_steam_installed_ids: &BTreeSet<String>,
    known_epic_paths: &BTreeSet<String>,
    known_gog_paths: &BTreeSet<String>,
    now: SystemTime,
    items: &mut Vec<CandidateItem>,
    seen_paths: &mut BTreeSet<String>,
) {
    if !folder.exists() || !folder.is_dir() {
        return;
    }
    if !is_safe_candidate_path(folder) {
        return;
    }

    // If it contains steamapps/, scan as a Steam library
    let steamapps = folder.join("steamapps");
    if steamapps.is_dir() {
        // Try to find a matching discovered library; otherwise build a minimal one from manifests on disk.
        let lib = steam_libraries
            .iter()
            .find(|l| normalize_key(&l.path) == normalize_key(folder))
            .cloned()
            .unwrap_or_else(|| SteamLibrary {
                path: folder.to_path_buf(),
                manifests: read_manifests_in_steamapps(&steamapps),
            });
        let mut ids = all_steam_installed_ids.clone();
        ids.extend(
            lib.manifests
                .iter()
                .map(|m| m.appid.trim().to_string())
                .filter(|s| !s.is_empty()),
        );
        scan_steam_library(&lib, &ids, known_epic_paths, known_gog_paths, now, items, seen_paths);
        // Also scan root-level shadercache/compatdata/workshop patterns if present directly under custom
        // (some users point at odd layouts) - handled by steamapps scan above.
        return;
    }

    // Otherwise scan subdirectories
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };

    // Collect all installed steam IDs across known libraries for cache cross-ref
    let all_steam_ids: BTreeSet<String> = steam_libraries
        .iter()
        .flat_map(|l| l.manifests.iter().map(|m| m.appid.clone()))
        .collect();

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(OsStr::to_str) else {
            continue;
        };
        let lower = name.to_ascii_lowercase();

        // shadercache / compatdata caches at this level
        if lower == "shadercache" || lower == "compatdata" {
            let category = if lower == "shadercache" {
                CleanCategory::DeadShaderCache
            } else {
                CleanCategory::OrphanedCompatdata
            };
            let label = if lower == "shadercache" {
                "Shader cache"
            } else {
                "Compatdata"
            };
            scan_numeric_cache_dir(
                &path,
                &all_steam_ids,
                LauncherKind::Custom,
                category,
                label,
                now,
                items,
                seen_paths,
                true,
            );
            continue;
        }

        // workshop/content style
        if lower == "workshop" {
            let content = path.join("content");
            scan_numeric_cache_dir(
                &content,
                &all_steam_ids,
                LauncherKind::Custom,
                CleanCategory::LeftoverMod,
                "Workshop content",
                now,
                items,
                seen_paths,
                true,
            );
            continue;
        }

        // Skip runtime/redistributable helper folders & active games
        if is_dodi_runtime_folder(name) || is_known_launcher_runtime_folder(name) {
            continue;
        }
        if has_gog_info(&path) {
            continue;
        }
        let key = normalize_key(&path);
        if known_epic_paths.contains(&key) || known_gog_paths.contains(&key) {
            continue;
        }
        // Skip if this looks like a Steam library root (has steamapps) - handled above
        if path.join("steamapps").is_dir() {
            // scan as steam library
            let lib = SteamLibrary {
                path: path.clone(),
                manifests: read_manifests_in_steamapps(&path.join("steamapps")),
            };
            let mut ids = all_steam_installed_ids.clone();
            ids.extend(
                lib.manifests
                    .iter()
                    .map(|m| m.appid.trim().to_string())
                    .filter(|s| !s.is_empty()),
            );
            scan_steam_library(&lib, &ids, known_epic_paths, known_gog_paths, now, items, seen_paths);
            continue;
        }
        if !is_safe_candidate_path(&path) {
            continue;
        }

        // If it contains mod markers, classify as leftover mod
        if looks_like_mod_leftover(&path) {
            let reason = format!(
                "Folder '{}' in custom scan location looks like mod leftovers (no active game manifest detected).",
                name
            );
            push_candidate(
                items,
                seen_paths,
                &path,
                name.to_string(),
                LauncherKind::Custom,
                CleanCategory::LeftoverMod,
                reason,
                None,
                now,
            );
            continue;
        }

        // Orphaned game folder candidate: only when there is no evidence of an active install.
        // Heuristic: if it has a goggame-*.info we already skipped; if it contains an appmanifest_*.acf
        // at top level treat as active. Otherwise treat as orphaned game folder.
        if has_appmanifest(&path) {
            continue;
        }

        let reason = format!(
            "Folder '{}' in custom scan location is not referenced by any detected launcher manifest.",
            name
        );
        push_candidate(
            items,
            seen_paths,
            &path,
            name.to_string(),
            LauncherKind::Custom,
            CleanCategory::OrphanedGameFolder,
            reason,
            None,
            now,
        );
    }
}

fn read_manifests_in_steamapps(steamapps: &Path) -> Vec<crate::vdf::SteamAppManifest> {
    let mut manifests = Vec::new();
    let Ok(entries) = fs::read_dir(steamapps) else {
        return manifests;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(OsStr::to_str) else {
            continue;
        };
        let lower = name.to_ascii_lowercase();
        if lower.starts_with("appmanifest_") && lower.ends_with(".acf") {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Some(manifest) = crate::vdf::parse_app_manifest(&content) {
                    manifests.push(manifest);
                }
            }
        }
    }
    manifests
}

fn has_gog_info(path: &Path) -> bool {
    let Ok(entries) = fs::read_dir(path) else {
        return false;
    };
    for entry in entries.flatten() {
        let name = entry
            .file_name()
            .to_str()
            .unwrap_or("")
            .to_ascii_lowercase();
        if name.starts_with("goggame-") && name.ends_with(".info") {
            return true;
        }
    }
    false
}

fn has_appmanifest(path: &Path) -> bool {
    let Ok(entries) = fs::read_dir(path) else {
        return false;
    };
    for entry in entries.flatten() {
        let name = entry
            .file_name()
            .to_str()
            .unwrap_or("")
            .to_ascii_lowercase();
        if name.starts_with("appmanifest_") && name.ends_with(".acf") {
            return true;
        }
    }
    false
}

fn normalize_dir_name(name: &str) -> String {
    name.trim().to_ascii_lowercase()
}

#[allow(clippy::too_many_arguments)]
fn push_candidate(
    items: &mut Vec<CandidateItem>,
    seen_paths: &mut BTreeSet<String>,
    path: &Path,
    name: String,
    launcher: LauncherKind,
    category: CleanCategory,
    reason: String,
    app_id: Option<String>,
    now: SystemTime,
) {
    push_candidate_with_default(
        items,
        seen_paths,
        path,
        name,
        launcher,
        category,
        reason,
        app_id,
        now,
        true,
    );
}

#[allow(clippy::too_many_arguments)]
fn push_candidate_with_default(
    items: &mut Vec<CandidateItem>,
    seen_paths: &mut BTreeSet<String>,
    path: &Path,
    name: String,
    launcher: LauncherKind,
    category: CleanCategory,
    reason: String,
    app_id: Option<String>,
    now: SystemTime,
    allow_auto_select: bool,
) {
    let key = normalize_key(path);
    if key.is_empty() || !seen_paths.insert(key) {
        return;
    }
    if !path.exists() || !is_safe_candidate_path(path) {
        return;
    }

    let (size_bytes, file_count, last_modified_epoch_ms) = compute_dir_stats(path);
    let save_shield = inspect_save_shield_at(path, now, 14);
    let selected_by_default = allow_auto_select && !save_shield.locked;
    let id = make_id(path, &category);

    items.push(CandidateItem {
        id,
        name,
        path: path.to_string_lossy().to_string(),
        launcher,
        category,
        size_bytes,
        file_count,
        last_modified_epoch_ms,
        reason,
        app_id,
        save_shield,
        selected_by_default,
    });
}

fn compute_dir_stats(path: &Path) -> (u64, u64, Option<u64>) {
    let mut size_bytes: u64 = 0;
    let mut file_count: u64 = 0;
    let mut latest: Option<SystemTime> = None;

    for entry in WalkDir::new(path).follow_links(false).into_iter().filter_map(Result::ok) {
        if entry.file_type().is_file() {
            if let Ok(meta) = entry.metadata() {
                size_bytes = size_bytes.saturating_add(meta.len());
                file_count = file_count.saturating_add(1);
                if let Ok(modified) = meta.modified() {
                    latest = Some(match latest {
                        Some(existing) => {
                            if modified > existing {
                                modified
                            } else {
                                existing
                            }
                        }
                        None => modified,
                    });
                }
            }
        }
    }

    let last_modified_epoch_ms = latest.and_then(|t| {
        t.duration_since(UNIX_EPOCH)
            .ok()
            .map(|d| d.as_millis() as u64)
    });

    (size_bytes, file_count, last_modified_epoch_ms)
}

fn make_id(path: &Path, category: &CleanCategory) -> String {
    // FNV-1a 64-bit over normalized path + category
    let mut input = normalize_key(path);
    input.push('|');
    input.push_str(match category {
        CleanCategory::OrphanedGameFolder => "orphaned_game_folder",
        CleanCategory::LeftoverMod => "leftover_mod",
        CleanCategory::DeadShaderCache => "dead_shader_cache",
        CleanCategory::OrphanedCompatdata => "orphaned_compatdata",
        CleanCategory::Redistributable => "redistributable",
    });
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in input.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", hash)
}

fn build_category_breakdown(items: &[CandidateItem]) -> Vec<CategoryBreakdown> {
    let mut map: BTreeMap<String, CategoryBreakdown> = BTreeMap::new();
    for item in items {
        let key = item.category.label().to_string();
        let entry = map.entry(key.clone()).or_insert(CategoryBreakdown {
            category: item.category.clone(),
            label: key,
            total_bytes: 0,
            item_count: 0,
        });
        entry.total_bytes = entry.total_bytes.saturating_add(item.size_bytes);
        entry.item_count += 1;
    }
    // Return in a stable, user-friendly order
    let mut out: Vec<CategoryBreakdown> = map.into_values().collect();
    out.sort_by_key(|a| category_rank(&a.category));
    out
}

// --------------------
// Async wrappers for desktop UI
// --------------------

pub async fn detect_launchers_async() -> Result<Vec<DetectedLauncher>, String> {
    tokio::task::spawn_blocking(detect_launchers)
        .await
        .map_err(|e| format!("detect_launchers task failed: {e}"))?
}

pub async fn scan_storage_async(request: ScanRequest) -> Result<ScanSummary, String> {
    tokio::task::spawn_blocking(move || scan_storage(request))
        .await
        .map_err(|e| format!("scan_storage task failed: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vdf::SteamAppManifest;
    use std::io::Write;
    use tempfile::TempDir;

    fn write_file(path: &Path, contents: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let mut f = fs::File::create(path).unwrap();
        f.write_all(contents.as_bytes()).unwrap();
    }

    fn make_manifest(appid: &str, installdir: &str, name: &str) -> SteamAppManifest {
        SteamAppManifest {
            appid: appid.to_string(),
            name: name.to_string(),
            installdir: installdir.to_string(),
            size_on_disk: None,
            state_flags: Some(4),
        }
    }

    #[test]
    fn steam_cross_reference_finds_orphaned_folder_and_skips_installed() {
        let tmp = TempDir::new().unwrap();
        let lib = tmp.path().join("SteamLibrary");
        let common = lib.join("steamapps/common");
        let installed_dir = common.join("Stardew Valley");
        let orphan_dir = common.join("OldGameLeftovers");
        fs::create_dir_all(&installed_dir).unwrap();
        fs::create_dir_all(&orphan_dir).unwrap();
        write_file(&installed_dir.join("Stardew Valley.exe"), "bin");
        write_file(&orphan_dir.join("data.bin"), "bin");

        let roots = ScanRoots {
            steam_libraries: vec![SteamLibrary {
                path: lib.clone(),
                manifests: vec![make_manifest("413150", "Stardew Valley", "Stardew Valley")],
            }],
            epic_installs: vec![],
            gog_installs: vec![],
            dodi_roots: vec![],
            custom_folders: vec![],
            ..ScanRoots::default()
        };

        let now = SystemTime::now() + std::time::Duration::from_secs(30 * 24 * 60 * 60);
        let items = scan_with_roots(&roots, now);

        assert!(items.iter().any(|i| Path::new(&i.path) == orphan_dir
            && i.category == CleanCategory::OrphanedGameFolder
            && i.launcher == LauncherKind::Steam));
        assert!(!items.iter().any(|i| Path::new(&i.path) == installed_dir));
    }

    #[test]
    fn steam_detects_dead_shadercache_and_orphaned_compatdata() {
        let tmp = TempDir::new().unwrap();
        let lib = tmp.path().join("SteamLibrary");
        let steamapps = lib.join("steamapps");
        let shader_orphan = steamapps.join("shadercache/999999");
        let shader_installed = steamapps.join("shadercache/413150");
        let compat_orphan = steamapps.join("compatdata/888888");
        let compat_zero = steamapps.join("compatdata/0");
        fs::create_dir_all(&shader_orphan).unwrap();
        fs::create_dir_all(&shader_installed).unwrap();
        fs::create_dir_all(&compat_orphan).unwrap();
        fs::create_dir_all(&compat_zero).unwrap();
        write_file(&shader_orphan.join("cache.bin"), "x");
        write_file(&compat_orphan.join("pfx.bin"), "x");

        let roots = ScanRoots {
            steam_libraries: vec![SteamLibrary {
                path: lib.clone(),
                manifests: vec![make_manifest("413150", "Stardew Valley", "Stardew Valley")],
            }],
            epic_installs: vec![],
            gog_installs: vec![],
            dodi_roots: vec![],
            custom_folders: vec![],
            ..ScanRoots::default()
        };

        let now = SystemTime::now() + std::time::Duration::from_secs(30 * 24 * 60 * 60);
        let items = scan_with_roots(&roots, now);

        assert!(items.iter().any(|i| Path::new(&i.path) == shader_orphan
            && i.category == CleanCategory::DeadShaderCache
            && i.app_id.as_deref() == Some("999999")));
        assert!(!items.iter().any(|i| Path::new(&i.path) == shader_installed));
        assert!(items.iter().any(|i| Path::new(&i.path) == compat_orphan
            && i.category == CleanCategory::OrphanedCompatdata
            && i.app_id.as_deref() == Some("888888")));
        assert!(!items.iter().any(|i| Path::new(&i.path) == compat_zero));
    }

    #[test]
    fn steam_detects_leftover_mod_in_common() {
        let tmp = TempDir::new().unwrap();
        let lib = tmp.path().join("SteamLibrary");
        let common = lib.join("steamapps/common");
        let mod_dir = common.join("SomeGameMods");
        fs::create_dir_all(mod_dir.join("BepInEx/plugins")).unwrap();
        write_file(&mod_dir.join("BepInEx/plugins/mod.dll"), "x");

        let roots = ScanRoots {
            steam_libraries: vec![SteamLibrary {
                path: lib.clone(),
                manifests: vec![],
            }],
            epic_installs: vec![],
            gog_installs: vec![],
            dodi_roots: vec![],
            custom_folders: vec![],
            ..ScanRoots::default()
        };

        let now = SystemTime::now() + std::time::Duration::from_secs(30 * 24 * 60 * 60);
        let items = scan_with_roots(&roots, now);

        let item = items
            .iter()
            .find(|i| Path::new(&i.path) == mod_dir)
            .expect("mod leftover should be detected");
        assert_eq!(item.category, CleanCategory::LeftoverMod);
    }

    #[test]
    fn epic_cross_reference_flags_unreferenced_folder() {
        let tmp = TempDir::new().unwrap();
        let epic_root = tmp.path().join("EpicGames");
        let installed = epic_root.join("Fortnite");
        let leftover = epic_root.join("OldUnrealProject");
        fs::create_dir_all(&installed).unwrap();
        fs::create_dir_all(&leftover).unwrap();
        write_file(&installed.join("FortniteGame.exe"), "x");
        write_file(&leftover.join("data.pak"), "x");

        let roots = ScanRoots {
            steam_libraries: vec![],
            epic_installs: vec![EpicInstall {
                install_location: installed.clone(),
                display_name: "Fortnite".to_string(),
            }],
            gog_installs: vec![],
            dodi_roots: vec![],
            custom_folders: vec![],
            ..ScanRoots::default()
        };

        let now = SystemTime::now() + std::time::Duration::from_secs(30 * 24 * 60 * 60);
        let items = scan_with_roots(&roots, now);

        assert!(items.iter().any(|i| Path::new(&i.path) == leftover
            && i.launcher == LauncherKind::Epic
            && i.category == CleanCategory::OrphanedGameFolder));
        assert!(!items.iter().any(|i| Path::new(&i.path) == installed));
    }

    #[test]
    fn custom_folder_scans_steamapps_and_flags_orphans() {
        let tmp = TempDir::new().unwrap();
        let custom = tmp.path().join("MyLibrary");
        let steamapps = custom.join("steamapps");
        let common = steamapps.join("common");
        let orphan = common.join("OrphanGame");
        fs::create_dir_all(&orphan).unwrap();
        write_file(&orphan.join("game.bin"), "x");
        // no manifests -> orphan

        let roots = ScanRoots {
            steam_libraries: vec![],
            epic_installs: vec![],
            gog_installs: vec![],
            dodi_roots: vec![],
            custom_folders: vec![custom.clone()],
            ..ScanRoots::default()
        };

        let now = SystemTime::now() + std::time::Duration::from_secs(30 * 24 * 60 * 60);
        let items = scan_with_roots(&roots, now);

        assert!(items.iter().any(|i| Path::new(&i.path) == orphan
            && i.launcher == LauncherKind::Steam
            && i.category == CleanCategory::OrphanedGameFolder));
    }

    #[test]
    fn custom_folder_detects_mod_and_ignores_active_gog_game() {
        let tmp = TempDir::new().unwrap();
        let custom = tmp.path().join("Games");
        let active_gog = custom.join("ActiveGOG");
        let mod_dir = custom.join("LeftoverMods");
        fs::create_dir_all(&active_gog).unwrap();
        fs::create_dir_all(mod_dir.join("mods")).unwrap();
        write_file(&active_gog.join("goggame-12345.info"), "{\"name\":\"Active\"}");
        write_file(&mod_dir.join("mods/mod.dll"), "x");

        let roots = ScanRoots {
            steam_libraries: vec![],
            epic_installs: vec![],
            gog_installs: vec![],
            dodi_roots: vec![],
            custom_folders: vec![custom.clone()],
            ..ScanRoots::default()
        };

        let now = SystemTime::now() + std::time::Duration::from_secs(30 * 24 * 60 * 60);
        let items = scan_with_roots(&roots, now);

        assert!(!items.iter().any(|i| Path::new(&i.path) == active_gog));
        let mod_item = items
            .iter()
            .find(|i| Path::new(&i.path) == mod_dir)
            .expect("mod dir should be detected");
        assert_eq!(mod_item.category, CleanCategory::LeftoverMod);
        assert_eq!(mod_item.launcher, LauncherKind::Custom);
    }

    #[test]
    fn save_shield_locks_item_and_disables_default_selection() {
        let tmp = TempDir::new().unwrap();
        let lib = tmp.path().join("SteamLibrary");
        let common = lib.join("steamapps/common");
        let orphan = common.join("OrphanWithSaves");
        fs::create_dir_all(orphan.join("saves")).unwrap();
        write_file(&orphan.join("saves/slot1.sav"), "save");
        write_file(&orphan.join("game.bin"), "x");

        let roots = ScanRoots {
            steam_libraries: vec![SteamLibrary {
                path: lib.clone(),
                manifests: vec![],
            }],
            epic_installs: vec![],
            gog_installs: vec![],
            dodi_roots: vec![],
            custom_folders: vec![],
            ..ScanRoots::default()
        };

        // Use a fixed "now" close to file creation so recent-mod also applies, but the key is save detection.
        let now = SystemTime::now();
        let items = scan_with_roots(&roots, now);
        let item = items
            .iter()
            .find(|i| Path::new(&i.path) == orphan)
            .expect("orphan should be detected");

        assert!(item.save_shield.locked);
        assert_eq!(item.save_shield.badge.as_deref(), Some("Contains Save Files"));
        assert!(!item.selected_by_default);
        assert!(!item.save_shield.reasons.is_empty());
    }

    #[test]
    fn clean_old_folder_is_not_shielded_and_selected_by_default() {
        let tmp = TempDir::new().unwrap();
        let lib = tmp.path().join("SteamLibrary");
        let common = lib.join("steamapps/common");
        let orphan = common.join("CleanOrphan");
        fs::create_dir_all(&orphan).unwrap();
        write_file(&orphan.join("game.bin"), "x");

        let roots = ScanRoots {
            steam_libraries: vec![SteamLibrary {
                path: lib.clone(),
                manifests: vec![],
            }],
            epic_installs: vec![],
            gog_installs: vec![],
            dodi_roots: vec![],
            custom_folders: vec![],
            ..ScanRoots::default()
        };

        // Far future now so the file is not "recent"
        let now = SystemTime::now() + std::time::Duration::from_secs(30 * 24 * 60 * 60);
        let items = scan_with_roots(&roots, now);
        let item = items
            .iter()
            .find(|i| Path::new(&i.path) == orphan)
            .expect("orphan should be detected");

        assert!(!item.save_shield.locked);
        assert!(item.save_shield.badge.is_none());
        assert!(item.selected_by_default);
    }

    #[test]
    fn cross_library_steam_caches_are_not_flagged() {
        let tmp = TempDir::new().unwrap();
        let lib1 = tmp.path().join("PrimaryLibrary");
        let lib2 = tmp.path().join("SecondaryLibrary");
        let shader = lib1.join("steamapps/shadercache/1245620");
        let compat = lib1.join("steamapps/compatdata/1245620");
        let workshop = lib1.join("steamapps/workshop/content/1245620");
        let active_game = lib2.join("steamapps/common/Elden Ring");
        let dead_shader = lib1.join("steamapps/shadercache/555555");
        for dir in [&shader, &compat, &workshop, &active_game, &dead_shader] {
            fs::create_dir_all(dir).unwrap();
        }
        write_file(&active_game.join("eldenring.exe"), "x");
        write_file(&dead_shader.join("cache.bin"), "x");

        let roots = ScanRoots {
            steam_libraries: vec![
                SteamLibrary {
                    path: lib1.clone(),
                    manifests: vec![],
                },
                SteamLibrary {
                    path: lib2.clone(),
                    manifests: vec![make_manifest("1245620", "Elden Ring", "ELDEN RING")],
                },
            ],
            epic_installs: vec![],
            gog_installs: vec![],
            dodi_roots: vec![],
            custom_folders: vec![],
            ..ScanRoots::default()
        };

        let now = SystemTime::now() + std::time::Duration::from_secs(30 * 24 * 60 * 60);
        let items = scan_with_roots(&roots, now);

        assert!(!items.iter().any(|i| Path::new(&i.path) == shader));
        assert!(!items.iter().any(|i| Path::new(&i.path) == compat));
        assert!(!items.iter().any(|i| Path::new(&i.path) == workshop));
        assert!(!items.iter().any(|i| Path::new(&i.path) == active_game));
        assert!(items.iter().any(|i| Path::new(&i.path) == dead_shader
            && i.category == CleanCategory::DeadShaderCache));
    }

    #[test]
    fn epic_and_gog_skip_known_launcher_runtime_folders() {
        let tmp = TempDir::new().unwrap();
        let epic_root = tmp.path().join("EpicGames");
        let installed = epic_root.join("Fortnite");
        let skipped = [
            "launcher",
            "DirectXRedist",
            "Epic Online Services",
            "!Downloads",
            ".egstore",
        ];
        let orphan = epic_root.join("AbandonedGame");
        fs::create_dir_all(&installed).unwrap();
        fs::create_dir_all(&orphan).unwrap();
        for name in skipped {
            fs::create_dir_all(epic_root.join(name)).unwrap();
        }
        write_file(&orphan.join("data.bin"), "x");

        let roots = ScanRoots {
            steam_libraries: vec![],
            epic_installs: vec![EpicInstall {
                install_location: installed.clone(),
                display_name: "Fortnite".to_string(),
            }],
            gog_installs: vec![],
            dodi_roots: vec![],
            custom_folders: vec![],
            ..ScanRoots::default()
        };

        let now = SystemTime::now() + std::time::Duration::from_secs(30 * 24 * 60 * 60);
        let items = scan_with_roots(&roots, now);

        for name in skipped {
            let path = epic_root.join(name);
            assert!(!items.iter().any(|i| Path::new(&i.path) == path), "should skip {name}");
        }
        assert!(items.iter().any(|i| Path::new(&i.path) == orphan));
    }

    #[test]
    fn dodi_repacks_detects_game_with_executables_unchecked_by_default() {
        let tmp = TempDir::new().unwrap();
        let dodi_root = tmp.path().join("DODI-Repacks");
        let game = dodi_root.join("Split Fiction");
        let leftover = dodi_root.join("EmptyLeftover");
        fs::create_dir_all(game.join("Split/Binaries/Win64")).unwrap();
        fs::create_dir_all(&leftover).unwrap();
        write_file(&game.join("Split/Binaries/Win64/SplitFiction.exe"), "bin");
        write_file(&leftover.join("readme.txt"), "old");

        let roots = ScanRoots {
            dodi_roots: vec![dodi_root],
            ..ScanRoots::default()
        };

        let now = SystemTime::now() + std::time::Duration::from_secs(30 * 24 * 60 * 60);
        let items = scan_with_roots(&roots, now);

        let split_item = items
            .iter()
            .find(|i| Path::new(&i.path) == game)
            .expect("Split Fiction should be detected in DODI-Repacks");
        assert_eq!(split_item.launcher, LauncherKind::DodiRepacks);
        assert_eq!(split_item.category, CleanCategory::OrphanedGameFolder);
        assert!(!split_item.save_shield.locked);
        assert!(!split_item.selected_by_default);

        let empty_item = items
            .iter()
            .find(|i| Path::new(&i.path) == leftover)
            .expect("leftover folder without executables should be detected");
        assert_eq!(empty_item.launcher, LauncherKind::DodiRepacks);
        assert!(empty_item.selected_by_default);
    }

    #[test]
    fn dodi_repacks_respects_save_shield_when_saves_or_recent_exist() {
        let tmp = TempDir::new().unwrap();
        let dodi_root = tmp.path().join("DODI-Repacks");
        let game = dodi_root.join("Split Fiction");
        fs::create_dir_all(game.join("saves")).unwrap();
        write_file(&game.join("SplitFiction.exe"), "bin");
        write_file(&game.join("saves/slot1.sav"), "save");

        let roots = ScanRoots {
            dodi_roots: vec![dodi_root],
            ..ScanRoots::default()
        };

        let now = SystemTime::now();
        let items = scan_with_roots(&roots, now);
        let split_item = items
            .iter()
            .find(|i| Path::new(&i.path) == game)
            .expect("Split Fiction should be detected");
        assert!(split_item.save_shield.locked);
        assert_eq!(split_item.save_shield.badge.as_deref(), Some("Contains Save Files"));
        assert!(!split_item.selected_by_default);
    }

    #[test]
    fn dodi_repacks_skips_runtime_folders_and_deduplicates_with_custom_folder() {
        let tmp = TempDir::new().unwrap();
        let dodi_root = tmp.path().join("DODI-Repacks");
        let game = dodi_root.join("Split Fiction");
        let redist = dodi_root.join("_Redist");
        fs::create_dir_all(&game).unwrap();
        fs::create_dir_all(&redist).unwrap();
        write_file(&game.join("SplitFiction.exe"), "bin");
        write_file(&redist.join("vcredist_x64.exe"), "bin");

        let roots = ScanRoots {
            dodi_roots: vec![dodi_root.clone()],
            custom_folders: vec![dodi_root],
            ..ScanRoots::default()
        };

        let now = SystemTime::now() + std::time::Duration::from_secs(30 * 24 * 60 * 60);
        let items = scan_with_roots(&roots, now);

        let matches: Vec<_> = items
            .iter()
            .filter(|i| Path::new(&i.path) == game)
            .collect();
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].launcher, LauncherKind::DodiRepacks);
        assert!(!items.iter().any(|i| Path::new(&i.path) == redist));
    }

    #[test]
    fn fitgirl_and_uninstall_registry_cross_reference() {
        let tmp = TempDir::new().unwrap();
        let fg_root = tmp.path().join("FitGirl Repacks");
        let registered = fg_root.join("Cyberpunk 2077");
        let orphan = fg_root.join("UninstalledLeftover");
        fs::create_dir_all(&registered).unwrap();
        fs::create_dir_all(&orphan).unwrap();
        write_file(&registered.join("data.bin"), "x");
        write_file(&orphan.join("readme.txt"), "old");

        let mut reg_paths = BTreeSet::new();
        reg_paths.insert(normalize_key(&registered));

        let roots = ScanRoots {
            fitgirl_roots: vec![fg_root],
            windows_uninstall_paths: reg_paths,
            ..ScanRoots::default()
        };

        let now = SystemTime::now() + std::time::Duration::from_secs(30 * 24 * 60 * 60);
        let items = scan_with_roots(&roots, now);

        let reg_item = items
            .iter()
            .find(|i| Path::new(&i.path) == registered)
            .expect("registered FitGirl game should appear");
        assert_eq!(reg_item.launcher, LauncherKind::FitGirl);
        assert!(!reg_item.selected_by_default);
        assert!(reg_item.reason.contains("Windows Uninstall registry"));

        let orphan_item = items
            .iter()
            .find(|i| Path::new(&i.path) == orphan)
            .expect("unregistered leftover without executables should appear");
        assert_eq!(orphan_item.launcher, LauncherKind::FitGirl);
        assert!(orphan_item.selected_by_default);
    }

    #[test]
    fn opt_in_gpu_and_crash_caches_only_scan_when_enabled() {
        let tmp = TempDir::new().unwrap();
        let dxcache = tmp.path().join("NVIDIA/DXCache");
        fs::create_dir_all(&dxcache).unwrap();
        write_file(&dxcache.join("shader.bin"), "12345");

        let now = SystemTime::now() + std::time::Duration::from_secs(30 * 24 * 60 * 60);

        let disabled = ScanRoots {
            include_gpu_caches: false,
            gpu_cache_roots: vec![dxcache.clone()],
            ..ScanRoots::default()
        };
        assert!(scan_with_roots(&disabled, now).is_empty());

        let enabled = ScanRoots {
            include_gpu_caches: true,
            gpu_cache_roots: vec![dxcache.clone()],
            ..ScanRoots::default()
        };
        let items = scan_with_roots(&enabled, now);
        let cache_item = items
            .iter()
            .find(|i| Path::new(&i.path) == dxcache)
            .expect("opt-in DXCache should be detected");
        assert_eq!(cache_item.category, CleanCategory::DeadShaderCache);
        assert!(!cache_item.selected_by_default);
    }

    #[test]
    fn duplicate_redistributables_detected_inside_installed_steam_game() {
        let tmp = TempDir::new().unwrap();
        let lib = tmp.path().join("SteamLibrary");
        let game = lib.join("steamapps/common/Elden Ring");
        let redist = game.join("_CommonRedist");
        fs::create_dir_all(&redist).unwrap();
        write_file(&game.join("eldenring.exe"), "bin");
        write_file(&redist.join("vcredist_x64.exe"), "installer");

        let roots = ScanRoots {
            steam_libraries: vec![SteamLibrary {
                path: lib.clone(),
                manifests: vec![make_manifest("1245620", "Elden Ring", "ELDEN RING")],
            }],
            ..ScanRoots::default()
        };

        let now = SystemTime::now() + std::time::Duration::from_secs(30 * 24 * 60 * 60);
        let items = scan_with_roots(&roots, now);

        assert!(!items.iter().any(|i| Path::new(&i.path) == game));
        let redist_item = items
            .iter()
            .find(|i| Path::new(&i.path) == redist)
            .expect("_CommonRedist should be flagged as Redistributable");
        assert_eq!(redist_item.category, CleanCategory::Redistributable);
        assert_eq!(redist_item.launcher, LauncherKind::Steam);
    }
}
