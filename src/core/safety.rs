use std::ffi::OsStr;
use std::path::{Component, Path};
use std::time::{Duration, SystemTime};

use walkdir::WalkDir;

use crate::models::SaveShieldInfo;

const SAVE_EXTENSIONS: &[&str] = &[
    ".sav", ".ess", ".skse", ".sl2", ".co2", ".rpgsave", ".save", ".srm", ".mcr", ".dsv",
];

const SAVE_DIR_NAMES: &[&str] = &["saves", "savegames", "savedata", "save_data", "saved", "save"];

const MAX_MATCHED_FILES: usize = 10;
const MAX_DEPTH: usize = 8;

pub fn inspect_save_shield(path: &Path) -> SaveShieldInfo {
    inspect_save_shield_at(path, SystemTime::now(), 14)
}

pub fn inspect_save_shield_at(path: &Path, now: SystemTime, recent_days: u64) -> SaveShieldInfo {
    let mut reasons: Vec<String> = Vec::new();
    let mut matched_files: Vec<String> = Vec::new();
    let mut recent_files: Vec<String> = Vec::new();
    let mut saw_save_ext = false;
    let mut saw_save_dir = false;
    let mut saw_recent = false;
    let recent_window = Duration::from_secs(recent_days.saturating_mul(24 * 60 * 60));

    if !path.exists() {
        return SaveShieldInfo {
            locked: false,
            badge: None,
            reasons: Vec::new(),
            matched_files: Vec::new(),
        };
    }

    for entry in WalkDir::new(path)
        .follow_links(false)
        .max_depth(MAX_DEPTH)
        .into_iter()
        .filter_map(Result::ok)
    {
        let entry_path = entry.path();
        let rel = entry_path
            .strip_prefix(path)
            .unwrap_or(entry_path)
            .to_string_lossy()
            .replace('\\', "/");
        let rel_display = if rel.is_empty() { ".".to_string() } else { rel };

        if entry.file_type().is_dir() {
            if is_save_dir_name(entry.file_name()) {
                saw_save_dir = true;
                push_unique(&mut matched_files, format!("{}/", rel_display));
            }
            continue;
        }

        if !entry.file_type().is_file() {
            continue;
        }

        if has_save_extension(entry_path) {
            saw_save_ext = true;
            push_unique(&mut matched_files, rel_display.clone());
        }

        if let Ok(meta) = entry.metadata() {
            if let Ok(modified) = meta.modified() {
                if is_recent(modified, now, recent_window) {
                    saw_recent = true;
                    // Keep recent evidence separate so save-related matches take priority.
                    push_unique(&mut recent_files, rel_display.clone());
                }
            }
        }
    }

    if saw_save_ext {
        reasons.push("Contains save-file extensions (.sav/.ess/.skse/.sl2 etc.)".to_string());
    }
    if saw_save_dir {
        reasons.push("Contains a save directory (saves/savegames/savedata)".to_string());
    }
    if saw_recent {
        reasons.push(format!(
            "Contains files modified within the last {} days",
            recent_days
        ));
    }

    // Fill remaining slots with recently modified files, capped at 10 total.
    for file in recent_files {
        if matched_files.len() >= MAX_MATCHED_FILES {
            break;
        }
        push_unique(&mut matched_files, file);
    }

    let locked = saw_save_ext || saw_save_dir || saw_recent;
    SaveShieldInfo {
        locked,
        badge: if locked {
            Some("Contains Save Files".to_string())
        } else {
            None
        },
        reasons,
        matched_files,
    }
}

fn push_unique(list: &mut Vec<String>, value: String) {
    if list.len() >= MAX_MATCHED_FILES {
        return;
    }
    if !list.iter().any(|v| v == &value) {
        list.push(value);
    }
}

fn has_save_extension(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(OsStr::to_str) else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    SAVE_EXTENSIONS.iter().any(|ext| lower.ends_with(ext))
}

fn is_save_dir_name(name: &OsStr) -> bool {
    let Some(name) = name.to_str() else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    SAVE_DIR_NAMES.iter().any(|n| *n == lower)
}

fn is_recent(modified: SystemTime, now: SystemTime, window: Duration) -> bool {
    match now.duration_since(modified) {
        Ok(age) => age <= window,
        Err(_) => {
            // Modified in the future relative to `now` (clock skew) - treat as recent.
            true
        }
    }
}

pub fn is_safe_candidate_path(path: &Path) -> bool {
    if path.as_os_str().is_empty() {
        return false;
    }

    // Reject root-like paths (e.g. "/" or "C:\")
    let components: Vec<Component<'_>> = path.components().collect();
    let is_root = matches!(
        components.as_slice(),
        [Component::RootDir] | [Component::Prefix(_)] | [Component::Prefix(_), Component::RootDir]
    );
    if is_root {
        return false;
    }

    let normalized = normalize_for_compare(path);
    let (forbidden_subtrees, forbidden_exact) = forbidden_paths();

    // Exact-only container roots (including home root): only the directory itself is rejected,
    // so nested game/cache folders under Program Files etc. remain scannable.
    if forbidden_exact.iter().any(|p| p == &normalized) {
        return false;
    }

    // OS system trees: reject exact path and any descendant.
    for subtree in &forbidden_subtrees {
        let descendant_prefix = format!("{subtree}\\");
        if normalized == *subtree || normalized.starts_with(&descendant_prefix) {
            return false;
        }
    }

    true
}

fn normalize_for_compare(path: &Path) -> String {
    // Best-effort normalization without filesystem access.
    // On Windows, compare case-insensitively and normalize slashes.
    let mut s = path.to_string_lossy().replace('/', "\\");
    // Strip Windows verbatim prefixes so \\?\C:\... compares like C:\...
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        s = format!(r"\\{}", rest);
    } else if let Some(rest) = s.strip_prefix(r"\\?\") {
        s = rest.to_string();
    }
    let trimmed = s.trim_end_matches('\\').to_string();
    if cfg!(windows) {
        trimmed.to_ascii_lowercase()
    } else {
        trimmed
    }
}

fn forbidden_paths() -> (Vec<String>, Vec<String>) {
    let (subtree_raw, exact_raw): (&[&str], &[&str]) = if cfg!(windows) {
        (
            &[
                r"C:\Windows",
                r"C:\$Recycle.Bin",
                r"C:\System Volume Information",
            ],
            &[
                r"C:\Program Files",
                r"C:\Program Files (x86)",
                r"C:\ProgramData",
                r"C:\Users",
            ],
        )
    } else {
        (
            &[
                "/usr", "/etc", "/bin", "/sbin", "/lib", "/lib64", "/var", "/boot", "/System",
                "/Library", "/private", "/dev", "/proc", "/sys",
            ],
            &["/Applications", "/run", "/media", "/mnt"],
        )
    };

    let mut forbidden_subtrees: Vec<String> = subtree_raw
        .iter()
        .map(|raw| normalize_for_compare(Path::new(raw)))
        .collect();
    let mut forbidden_exact: Vec<String> = exact_raw
        .iter()
        .map(|raw| normalize_for_compare(Path::new(raw)))
        .collect();

    if cfg!(windows) {
        if let Ok(windir) = std::env::var("WINDIR") {
            if !windir.trim().is_empty() {
                forbidden_subtrees.push(normalize_for_compare(Path::new(&windir)));
            }
        }
        for key in ["ProgramFiles", "ProgramFiles(x86)", "ProgramData"] {
            if let Ok(dir) = std::env::var(key) {
                if !dir.trim().is_empty() {
                    forbidden_exact.push(normalize_for_compare(Path::new(&dir)));
                }
            }
        }
    }
    if let Some(home) = dirs::home_dir() {
        forbidden_exact.push(normalize_for_compare(&home));
    }

    forbidden_subtrees.retain(|s| !s.is_empty());
    forbidden_exact.retain(|s| !s.is_empty());
    forbidden_subtrees.sort();
    forbidden_subtrees.dedup();
    forbidden_exact.sort();
    forbidden_exact.dedup();
    (forbidden_subtrees, forbidden_exact)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use std::time::{Duration, SystemTime};
    use tempfile::TempDir;

    fn write_file(path: &Path, contents: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let mut f = fs::File::create(path).unwrap();
        f.write_all(contents.as_bytes()).unwrap();
    }

    #[test]
    fn detects_sav_extension() {
        let dir = TempDir::new().unwrap();
        write_file(&dir.path().join("profile.sav"), "data");
        let info = inspect_save_shield_at(dir.path(), SystemTime::now(), 0);
        assert!(info.locked);
        assert_eq!(info.badge.as_deref(), Some("Contains Save Files"));
        assert!(info.reasons.iter().any(|r| r.contains("save-file extensions")));
        assert!(info.matched_files.iter().any(|f| f.ends_with("profile.sav")));
    }

    #[test]
    fn detects_ess_extension() {
        let dir = TempDir::new().unwrap();
        write_file(&dir.path().join("Autosave.ess"), "data");
        let info = inspect_save_shield_at(dir.path(), SystemTime::now(), 0);
        assert!(info.locked);
        assert!(info.matched_files.iter().any(|f| f.to_lowercase().ends_with("autosave.ess")));
    }

    #[test]
    fn detects_skse_extension() {
        let dir = TempDir::new().unwrap();
        write_file(&dir.path().join("slot1.skse"), "data");
        let info = inspect_save_shield_at(dir.path(), SystemTime::now(), 0);
        assert!(info.locked);
        assert!(info.matched_files.iter().any(|f| f.ends_with("slot1.skse")));
    }

    #[test]
    fn detects_saves_directory() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("Saves")).unwrap();
        let info = inspect_save_shield_at(dir.path(), SystemTime::now(), 0);
        assert!(info.locked);
        assert!(info.reasons.iter().any(|r| r.contains("save directory")));
        assert!(info.matched_files.iter().any(|f| f.to_lowercase().contains("saves")));
    }

    #[test]
    fn detects_recent_modification() {
        let dir = TempDir::new().unwrap();
        let file_path = dir.path().join("readme.txt");
        write_file(&file_path, "hello");
        // The file was just created, so it should be recent relative to now.
        let info = inspect_save_shield_at(dir.path(), SystemTime::now(), 14);
        assert!(info.locked);
        assert!(info.reasons.iter().any(|r| r.contains("modified within the last")));
    }

    #[test]
    fn clean_folder_old_timestamps_not_locked() {
        let dir = TempDir::new().unwrap();
        let file_path = dir.path().join("old.txt");
        write_file(&file_path, "old");
        // Set "now" far in the future so the file is not recent.
        let future_now = SystemTime::now() + Duration::from_secs(30 * 24 * 60 * 60);
        let info = inspect_save_shield_at(dir.path(), future_now, 14);
        assert!(!info.locked);
        assert!(info.badge.is_none());
        assert!(info.reasons.is_empty());
    }

    #[test]
    fn rejects_empty_and_root_paths() {
        assert!(!is_safe_candidate_path(Path::new("")));
        if cfg!(windows) {
            assert!(!is_safe_candidate_path(Path::new(r"C:\")));
            assert!(!is_safe_candidate_path(Path::new(r"C:\Windows")));
            assert!(!is_safe_candidate_path(Path::new(r"C:\Program Files")));
        } else {
            assert!(!is_safe_candidate_path(Path::new("/")));
            assert!(!is_safe_candidate_path(Path::new("/usr")));
            assert!(!is_safe_candidate_path(Path::new("/etc")));
        }
    }

    #[test]
    fn allows_normal_game_folder() {
        let dir = TempDir::new().unwrap();
        let game = dir.path().join("SteamLibrary").join("steamapps").join("common").join("SomeGame");
        fs::create_dir_all(&game).unwrap();
        assert!(is_safe_candidate_path(&game));
    }

    #[test]
    fn allows_nested_game_paths_under_program_files() {
        if cfg!(windows) {
            assert!(is_safe_candidate_path(Path::new(
                r"C:\Program Files (x86)\Steam\steamapps\common\OrphanGame"
            )));
            assert!(is_safe_candidate_path(Path::new(
                r"C:\Program Files\Epic Games\OrphanGame"
            )));
            assert!(is_safe_candidate_path(Path::new(
                "c:/program files (x86)/Steam/steamapps/common/OrphanGame"
            )));

            assert!(!is_safe_candidate_path(Path::new(r"C:\Program Files (x86)")));
            assert!(!is_safe_candidate_path(Path::new(r"C:\Program Files")));
            assert!(!is_safe_candidate_path(Path::new(r"C:\ProgramData")));
            assert!(!is_safe_candidate_path(Path::new(r"C:\Windows\System32")));
            assert!(!is_safe_candidate_path(Path::new("c:/windows/system32")));
        } else {
            assert!(is_safe_candidate_path(Path::new("/home/deck/Games/OrphanGame")));
            assert!(!is_safe_candidate_path(Path::new("/usr/lib")));
            assert!(!is_safe_candidate_path(Path::new("/etc/passwd")));
            assert!(!is_safe_candidate_path(Path::new("/Applications")));
        }
    }

    #[test]
    fn rejects_windows_verbatim_forbidden_paths() {
        if cfg!(windows) {
            assert!(!is_safe_candidate_path(Path::new(r"\\?\C:\Windows")));
            assert!(!is_safe_candidate_path(Path::new(r"\\?\C:\Windows\System32")));
        }
    }
}
