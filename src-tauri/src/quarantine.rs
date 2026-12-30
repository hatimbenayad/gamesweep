use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};


use chrono::Utc;
use uuid::Uuid;
use walkdir::WalkDir;

use crate::models::{
    CleanMode, CleanRequest, CleanResult, CleanFailure, QuarantineEntry, QuarantineStatus,
    RestoreResult,
};

const MANIFEST_FILE: &str = "manifest.json";
const MANIFEST_TMP_FILE: &str = "manifest.json.tmp";
const ITEMS_DIR: &str = "items";

pub fn default_quarantine_root() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")))
        .join("GameSweep")
        .join("quarantine")
}

fn manifest_path(root: &Path) -> PathBuf {
    root.join(MANIFEST_FILE)
}

fn items_root(root: &Path) -> PathBuf {
    root.join(ITEMS_DIR)
}

fn ensure_root(root: &Path) -> Result<(), String> {
    fs::create_dir_all(items_root(root))
        .map_err(|e| format!("Failed to create quarantine directory '{}': {}", root.display(), e))
}

fn load_manifest(root: &Path) -> Result<Vec<QuarantineEntry>, String> {
    let path = manifest_path(root);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let data = fs::read(&path)
        .map_err(|e| format!("Failed to read quarantine manifest '{}': {}", path.display(), e))?;
    if data.is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_slice(&data)
        .map_err(|e| format!("Failed to parse quarantine manifest '{}': {}", path.display(), e))
}

fn save_manifest(root: &Path, entries: &[QuarantineEntry]) -> Result<(), String> {
    ensure_root(root)?;
    let path = manifest_path(root);
    let tmp = root.join(MANIFEST_TMP_FILE);
    let data = serde_json::to_vec_pretty(entries)
        .map_err(|e| format!("Failed to serialize quarantine manifest: {}", e))?;
    fs::write(&tmp, data)
        .map_err(|e| format!("Failed to write temp manifest '{}': {}", tmp.display(), e))?;
    // On Windows, rename fails if destination exists. Replace atomically-ish.
    if path.exists() {
        fs::remove_file(&path)
            .map_err(|e| format!("Failed to replace manifest '{}': {}", path.display(), e))?;
    }
    fs::rename(&tmp, &path)
        .map_err(|e| format!("Failed to finalize manifest '{}': {}", path.display(), e))?;
    Ok(())
}

fn is_cross_device(err: &io::Error) -> bool {
    if err.kind() == io::ErrorKind::CrossesDevices {
        return true;
    }
    // Windows ERROR_NOT_SAME_DEVICE
    matches!(err.raw_os_error(), Some(17))
}

fn path_file_name_or_fallback(path: &Path, fallback: &str) -> OsString {
    path.file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_else(|| OsString::from(sanitize_fallback_name(fallback)))
}

fn sanitize_fallback_name(name: &str) -> String {
    let sanitized: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == ' ' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = sanitized.trim().trim_matches('.').trim();
    if trimmed.is_empty() {
        "item".to_string()
    } else {
        trimmed.to_string()
    }
}

fn compute_size_bytes(path: &Path) -> u64 {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return 0,
    };
    let ft = meta.file_type();
    if ft.is_file() {
        return meta.len();
    }
    if ft.is_symlink() {
        return 0;
    }
    let mut total: u64 = 0;
    for entry in WalkDir::new(path).follow_links(false).into_iter().filter_map(Result::ok) {
        let p = entry.path();
        let m = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        if m.file_type().is_file() {
            total = total.saturating_add(m.len());
        } else if m.file_type().is_symlink() {
            // do not follow; ignore size
            let _ = p;
        }
    }
    total
}

fn count_files(path: &Path) -> Result<u64, String> {
    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("Failed to stat '{}': {}", path.display(), e))?;
    let ft = meta.file_type();
    if ft.is_file() {
        return Ok(1);
    }
    if ft.is_symlink() {
        return Err(format!("Refusing to count symlink '{}'", path.display()));
    }
    let mut count: u64 = 0;
    for entry in WalkDir::new(path).follow_links(false).into_iter() {
        let entry = entry.map_err(|e| format!("Failed to walk '{}': {}", path.display(), e))?;
        let ft = entry.file_type();
        if ft.is_file() {
            count += 1;
        } else if ft.is_symlink() {
            return Err(format!(
                "Refusing to copy symlink encountered at '{}'",
                entry.path().display()
            ));
        }
    }
    Ok(count)
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    let src_meta = fs::symlink_metadata(src)
        .map_err(|e| format!("Failed to stat source '{}': {}", src.display(), e))?;
    let src_ft = src_meta.file_type();
    if src_ft.is_symlink() {
        return Err(format!("Refusing to copy symlink '{}'", src.display()));
    }
    if src_ft.is_file() {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create '{}': {}", parent.display(), e))?;
        }
        fs::copy(src, dst).map_err(|e| {
            format!(
                "Failed to copy file '{}' to '{}': {}",
                src.display(),
                dst.display(),
                e
            )
        })?;
        return Ok(());
    }
    if !src_ft.is_dir() {
        return Err(format!("Unsupported source type '{}'", src.display()));
    }

    fs::create_dir_all(dst)
        .map_err(|e| format!("Failed to create destination '{}': {}", dst.display(), e))?;

    for entry in WalkDir::new(src).follow_links(false).into_iter() {
        let entry = entry.map_err(|e| format!("Failed to walk '{}': {}", src.display(), e))?;
        let entry_path = entry.path();
        let rel = entry_path
            .strip_prefix(src)
            .map_err(|e| format!("Failed to compute relative path: {}", e))?;
        let target = dst.join(rel);
        let ft = entry.file_type();
        if ft.is_dir() {
            fs::create_dir_all(&target)
                .map_err(|e| format!("Failed to create directory '{}': {}", target.display(), e))?;
        } else if ft.is_file() {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create directory '{}': {}", parent.display(), e))?;
            }
            fs::copy(entry_path, &target).map_err(|e| {
                format!(
                    "Failed to copy '{}' to '{}': {}",
                    entry_path.display(),
                    target.display(),
                    e
                )
            })?;
        } else if ft.is_symlink() {
            return Err(format!(
                "Refusing to copy symlink encountered at '{}'",
                entry_path.display()
            ));
        }
    }
    Ok(())
}

fn move_path(src: &Path, dst: &Path) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create destination parent '{}': {}", parent.display(), e))?;
    }

    match fs::rename(src, dst) {
        Ok(()) => Ok(()),
        Err(err) if is_cross_device(&err) => {
            // Cross-volume: copy then verify then remove source.
            let src_count = count_files(src)?;
            copy_dir_recursive(src, dst)?;
            let dst_count = count_files(dst)?;
            if src_count != dst_count {
                // Best-effort cleanup of partial destination.
                let _ = remove_path(dst);
                return Err(format!(
                    "Cross-volume copy verification failed for '{}': copied {} files but expected {}",
                    src.display(),
                    dst_count,
                    src_count
                ));
            }
            remove_path(src)?;
            Ok(())
        }
        Err(err) => Err(format!(
            "Failed to move '{}' to '{}': {}",
            src.display(),
            dst.display(),
            err
        )),
    }
}

fn remove_path(path: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("Failed to stat '{}': {}", path.display(), e))?;
    if meta.file_type().is_dir() {
        fs::remove_dir_all(path)
            .map_err(|e| format!("Failed to remove directory '{}': {}", path.display(), e))
    } else {
        fs::remove_file(path)
            .map_err(|e| format!("Failed to remove file '{}': {}", path.display(), e))
    }
}

fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

fn strip_windows_verbatim_prefix(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{}", rest));
    }
    if let Some(rest) = s.strip_prefix(r"\\?\") {
        return PathBuf::from(rest);
    }
    path.to_path_buf()
}

fn normalize_existing_path(path: &Path) -> Result<PathBuf, String> {
    // We don't canonicalize the full path on missing targets; for existing src we canonicalize
    // to get a stable absolute path, then fall back to absolute-ish join.
    if path.exists() {
        fs::canonicalize(path)
            .map(|p| strip_windows_verbatim_prefix(&p))
            .or_else(|_| absolutize(path))
    } else {
        absolutize(path)
    }
}

fn absolutize(path: &Path) -> Result<PathBuf, String> {
    if path.is_absolute() {
        return Ok(normalize_lexical(path));
    }
    let cwd = std::env::current_dir().map_err(|e| format!("Failed to get current dir: {}", e))?;
    Ok(normalize_lexical(&cwd.join(path)))
}

fn normalize_lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn path_is_within(path: &Path, root: &Path) -> bool {
    let p = normalize_lexical(path);
    let r = normalize_lexical(root);
    p.starts_with(&r)
}

fn total_quarantine_bytes(entries: &[QuarantineEntry]) -> u64 {
    entries.iter().fold(0u64, |acc, e| acc.saturating_add(e.size_bytes))
}

fn validate_clean_target(item: &crate::models::CleanTargetInput) -> Result<PathBuf, String> {
    let raw = PathBuf::from(&item.path);
    if raw.as_os_str().is_empty() {
        return Err("Empty path".to_string());
    }
    if !crate::safety::is_safe_candidate_path(&raw) {
        return Err("Path is not allowed by safety policy".to_string());
    }

    let meta = fs::symlink_metadata(&raw)
        .map_err(|e| format!("Failed to access '{}': {}", raw.display(), e))?;
    let ft = meta.file_type();
    if ft.is_symlink() {
        return Err("Refusing to clean a symlink target".to_string());
    }
    if !ft.is_dir() && !ft.is_file() {
        return Err("Target is not a regular file or directory".to_string());
    }

    let shield = crate::safety::inspect_save_shield(&raw);
    if shield.locked && !item.allow_save_override {
        return Err("Blocked by Save-File Shield: unlock item explicitly to clean".to_string());
    }

    // Return a normalized absolute path for operations/manifest.
    normalize_existing_path(&raw)
}

pub fn clean_items_with_root(quarantine_root: &Path, request: CleanRequest) -> Result<CleanResult, String> {
    ensure_root(quarantine_root)?;
    let mut entries = load_manifest(quarantine_root)?;
    let mut quarantined_items: Vec<QuarantineEntry> = Vec::new();
    let mut failures: Vec<CleanFailure> = Vec::new();
    let mut cleaned_count: usize = 0;
    let mut reclaimed_bytes: u64 = 0;

    for item in &request.items {
        let src = match validate_clean_target(item) {
            Ok(p) => p,
            Err(err) => {
                failures.push(CleanFailure {
                    path: item.path.clone(),
                    name: item.name.clone(),
                    error: err,
                });
                continue;
            }
        };

        // Recompute actual size for accuracy (and to avoid trusting caller).
        let actual_size = compute_size_bytes(&src);
        let size_bytes = if actual_size > 0 { actual_size } else { item.size_bytes };

        match request.mode {
            CleanMode::RecycleBin => {
                match trash::delete(&src) {
                    Ok(()) => {
                        cleaned_count += 1;
                        reclaimed_bytes = reclaimed_bytes.saturating_add(size_bytes);
                    }
                    Err(err) => {
                        failures.push(CleanFailure {
                            path: src.to_string_lossy().to_string(),
                            name: item.name.clone(),
                            error: format!("Failed to move to Recycle Bin: {}", err),
                        });
                    }
                }
            }
            CleanMode::Quarantine => {
                let entry_id = Uuid::new_v4().to_string();
                let folder_name = path_file_name_or_fallback(&src, &item.name);
                let dest = items_root(quarantine_root).join(&entry_id).join(&folder_name);

                // Guard: never overwrite an existing destination.
                if dest.exists() {
                    failures.push(CleanFailure {
                        path: src.to_string_lossy().to_string(),
                        name: item.name.clone(),
                        error: format!("Quarantine destination already exists: {}", dest.display()),
                    });
                    continue;
                }

                // Record shield state at time of clean (for audit/UX).
                let shield_locked = crate::safety::inspect_save_shield(&src).locked;

                match move_path(&src, &dest) {
                    Ok(()) => {
                        let entry = QuarantineEntry {
                            id: entry_id.clone(),
                            item_id: item.id.clone(),
                            name: item.name.clone(),
                            original_path: src.to_string_lossy().to_string(),
                            quarantine_path: dest.to_string_lossy().to_string(),
                            launcher: item.launcher.clone(),
                            category: item.category.clone(),
                            size_bytes,
                            quarantined_at: now_rfc3339(),
                            save_shield_locked: shield_locked,
                        };
                        entries.push(entry.clone());
                        // Persist manifest after each successful quarantine so we never lose track.
                        if let Err(err) = save_manifest(quarantine_root, &entries) {
                            // Attempt rollback: move back.
                            let _ = move_path(&dest, &src);
                            entries.pop();
                            // Try to clean up empty container.
                            let _ = fs::remove_dir(items_root(quarantine_root).join(&entry_id));
                            failures.push(CleanFailure {
                                path: src.to_string_lossy().to_string(),
                                name: item.name.clone(),
                                error: err,
                            });
                            continue;
                        }
                        // Clean up empty container dir is not needed (dest's parent is <id>).
                        cleaned_count += 1;
                        reclaimed_bytes = reclaimed_bytes.saturating_add(size_bytes);
                        quarantined_items.push(entry);
                    }
                    Err(err) => {
                        // Best-effort cleanup of partial destination.
                        if dest.exists() {
                            let _ = remove_path(&dest);
                        }
                        let _ = fs::remove_dir(items_root(quarantine_root).join(&entry_id));
                        failures.push(CleanFailure {
                            path: src.to_string_lossy().to_string(),
                            name: item.name.clone(),
                            error: err,
                        });
                    }
                }
            }
        }
    }

    // For recycle-bin mode we did not touch manifest; total is current manifest total.
    let total_quarantine_bytes = total_quarantine_bytes(&entries);

    Ok(CleanResult {
        mode: request.mode,
        cleaned_count,
        reclaimed_bytes,
        quarantined_items,
        failures,
        total_quarantine_bytes,
    })
}

pub fn list_quarantine_with_root(quarantine_root: &Path) -> Result<QuarantineStatus, String> {
    ensure_root(quarantine_root)?;
    let mut entries = load_manifest(quarantine_root)?;
    // Newest-first for the Restore panel.
    entries.sort_by(|a, b| b.quarantined_at.cmp(&a.quarantined_at));
    Ok(QuarantineStatus {
        quarantine_dir: quarantine_root.to_string_lossy().to_string(),
        total_bytes: total_quarantine_bytes(&entries),
        entries,
    })
}

pub fn restore_quarantine_with_root(quarantine_root: &Path, id: &str) -> Result<RestoreResult, String> {
    ensure_root(quarantine_root)?;
    let mut entries = load_manifest(quarantine_root)?;
    let idx = entries
        .iter()
        .position(|e| e.id == id)
        .ok_or_else(|| format!("Quarantine entry '{}' not found", id))?;
    let entry = entries[idx].clone();

    let quarantine_path = PathBuf::from(&entry.quarantine_path);
    let original_path = PathBuf::from(&entry.original_path);

    if !path_is_within(&quarantine_path, &items_root(quarantine_root)) {
        return Err("Quarantine entry points outside the quarantine directory".to_string());
    }
    if !quarantine_path.exists() {
        return Err(format!(
            "Quarantined payload is missing: {}",
            quarantine_path.display()
        ));
    }
    if original_path.exists() {
        return Err(format!(
            "Restore destination already exists: {}",
            original_path.display()
        ));
    }
    if !crate::safety::is_safe_candidate_path(&original_path) {
        return Err("Original path is not allowed by safety policy".to_string());
    }

    if let Some(parent) = original_path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            format!(
                "Failed to create restore parent directory '{}': {}",
                parent.display(),
                e
            )
        })?;
    }

    move_path(&quarantine_path, &original_path)?;

    // Remove empty container (<items>/<id>)
    let container = items_root(quarantine_root).join(&entry.id);
    if container.exists() {
        // Only remove if empty or contains nothing but leftover empty dirs; be safe.
        if fs::remove_dir(&container).is_err() {
            // If not empty, attempt recursive removal ONLY if it is within quarantine root and empty of files.
            // To be safe, leave it if not empty.
        }
    }

    entries.remove(idx);
    save_manifest(quarantine_root, &entries)?;

    let restored_size = compute_size_bytes(&original_path);
    let size_bytes = if restored_size == 0 { entry.size_bytes } else { restored_size };

    Ok(RestoreResult {
        id: entry.id,
        name: entry.name,
        restored_path: original_path.to_string_lossy().to_string(),
        size_bytes,
    })
}

pub fn purge_quarantine_with_root(quarantine_root: &Path, id: &str) -> Result<u64, String> {
    ensure_root(quarantine_root)?;
    let mut entries = load_manifest(quarantine_root)?;
    let idx = entries
        .iter()
        .position(|e| e.id == id)
        .ok_or_else(|| format!("Quarantine entry '{}' not found", id))?;
    let entry = entries[idx].clone();

    let quarantine_path = PathBuf::from(&entry.quarantine_path);
    let items_dir = items_root(quarantine_root);
    if !path_is_within(&quarantine_path, &items_dir) {
        return Err("Quarantine entry points outside the quarantine directory".to_string());
    }

    let size_bytes = if quarantine_path.exists() {
        compute_size_bytes(&quarantine_path).max(entry.size_bytes)
    } else {
        entry.size_bytes
    };

    if quarantine_path.exists() {
        remove_path(&quarantine_path)?;
    }

    // Remove container dir if present.
    let container = items_dir.join(&entry.id);
    if container.exists() {
        // remove_dir_all is safe here because container is within items_dir (we checked).
        if path_is_within(&container, &items_dir) {
            let _ = fs::remove_dir_all(&container);
        }
    }

    entries.remove(idx);
    save_manifest(quarantine_root, &entries)?;

    Ok(size_bytes)
}

// Tauri command wrappers
#[tauri::command(rename = "clean_items")]
pub async fn clean_items_command(request: CleanRequest) -> Result<CleanResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = default_quarantine_root();
        clean_items_with_root(&root, request)
    })
    .await
    .map_err(|e| format!("Clean task failed: {}", e))?
}

#[tauri::command(rename = "list_quarantine")]
pub async fn list_quarantine_command() -> Result<QuarantineStatus, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = default_quarantine_root();
        list_quarantine_with_root(&root)
    })
    .await
    .map_err(|e| format!("List quarantine task failed: {}", e))?
}

#[tauri::command(rename = "restore_quarantine_item")]
pub async fn restore_quarantine_item_command(id: String) -> Result<RestoreResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = default_quarantine_root();
        restore_quarantine_with_root(&root, &id)
    })
    .await
    .map_err(|e| format!("Restore task failed: {}", e))?
}

#[tauri::command(rename = "purge_quarantine_item")]
pub async fn purge_quarantine_item_command(id: String) -> Result<u64, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = default_quarantine_root();
        purge_quarantine_with_root(&root, &id)
    })
    .await
    .map_err(|e| format!("Purge task failed: {}", e))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{CleanCategory, CleanTargetInput, LauncherKind};
    use std::io::Write;
    use tempfile::TempDir;

    fn write_file(path: &Path, contents: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let mut f = fs::File::create(path).unwrap();
        f.write_all(contents.as_bytes()).unwrap();
    }

    fn sample_target(path: &Path, allow_save_override: bool) -> CleanTargetInput {
        CleanTargetInput {
            id: "t1".to_string(),
            name: "OldGame".to_string(),
            path: path.to_string_lossy().to_string(),
            launcher: LauncherKind::Steam,
            category: CleanCategory::OrphanedGameFolder,
            size_bytes: 123,
            allow_save_override,
        }
    }

    #[test]
    fn quarantine_clean_persists_manifest_and_lists() {
        let tmp = TempDir::new().unwrap();
        let game = tmp.path().join("library").join("OldGame");
        fs::create_dir_all(&game).unwrap();
        write_file(&game.join("data.bin"), "hello");
        write_file(&game.join("nested").join("more.bin"), "world");

        let quarantine_root = tmp.path().join("qroot");
        let req = CleanRequest {
            mode: CleanMode::Quarantine,
            // allow_save_override=true to isolate quarantine behavior from recency-based shield on fresh temp files
            items: vec![sample_target(&game, true)],
        };

        let result = clean_items_with_root(&quarantine_root, req).unwrap();
        assert_eq!(result.cleaned_count, 1, "failures: {:?}", result.failures);
        assert_eq!(result.failures.len(), 0);
        assert_eq!(result.quarantined_items.len(), 1);
        assert!(!game.exists());
        assert!(quarantine_root.join("manifest.json").exists());

        let status = list_quarantine_with_root(&quarantine_root).unwrap();
        assert_eq!(status.entries.len(), 1);
        assert!(status.total_bytes > 0);
        let entry = &status.entries[0];
        assert_eq!(entry.name, "OldGame");
        assert!(PathBuf::from(&entry.quarantine_path).exists());
        let expected_original = fs::canonicalize(tmp.path().join("library").join("OldGame"))
            .unwrap_or_else(|_| tmp.path().join("library").join("OldGame"));
        // The source was moved; canonicalize may fail now, so compare against the stored absolute/normalized form.
        let stored = PathBuf::from(&entry.original_path);
        assert!(
            stored == expected_original
                || stored.to_string_lossy().replace("\\\\?\\", "") == game.to_string_lossy().replace("\\\\?\\", ""),
            "stored original_path: {:?}, expected: {:?}",
            stored,
            game
        );
    }

    #[test]
    fn restore_moves_item_back_with_nested_files() {
        let tmp = TempDir::new().unwrap();
        let game = tmp.path().join("library").join("OldGame");
        fs::create_dir_all(game.join("nested")).unwrap();
        write_file(&game.join("nested").join("a.txt"), "A");
        write_file(&game.join("b.txt"), "B");

        let quarantine_root = tmp.path().join("qroot");
        let req = CleanRequest {
            mode: CleanMode::Quarantine,
            items: vec![sample_target(&game, true)],
        };
        let result = clean_items_with_root(&quarantine_root, req).unwrap();
        assert_eq!(result.cleaned_count, 1, "failures: {:?}", result.failures);
        let entry_id = result.quarantined_items[0].id.clone();
        assert!(!game.exists());

        let restored = restore_quarantine_with_root(&quarantine_root, &entry_id).unwrap();
        assert_eq!(restored.id, entry_id);
        assert!(game.exists());
        assert_eq!(fs::read_to_string(game.join("nested").join("a.txt")).unwrap(), "A");
        assert_eq!(fs::read_to_string(game.join("b.txt")).unwrap(), "B");

        let status = list_quarantine_with_root(&quarantine_root).unwrap();
        assert!(status.entries.is_empty());
        // container should be gone
        assert!(!quarantine_root.join("items").join(&restored.id).exists());
    }

    #[test]
    fn restore_fails_when_destination_exists() {
        let tmp = TempDir::new().unwrap();
        let game = tmp.path().join("library").join("OldGame");
        fs::create_dir_all(&game).unwrap();
        write_file(&game.join("data.bin"), "hello");

        let quarantine_root = tmp.path().join("qroot");
        let req = CleanRequest {
            mode: CleanMode::Quarantine,
            items: vec![sample_target(&game, true)],
        };
        let result = clean_items_with_root(&quarantine_root, req).unwrap();
        assert_eq!(result.cleaned_count, 1, "failures: {:?}", result.failures);
        let entry = result.quarantined_items[0].clone();
        assert!(!game.exists());

        // Recreate destination
        fs::create_dir_all(&game).unwrap();
        write_file(&game.join("new.txt"), "new");

        let err = restore_quarantine_with_root(&quarantine_root, &entry.id).unwrap_err();
        assert!(err.contains("already exists"));
        // Original quarantine payload still there
        assert!(PathBuf::from(&entry.quarantine_path).exists());
        // Existing destination untouched
        assert_eq!(fs::read_to_string(game.join("new.txt")).unwrap(), "new");

        let status = list_quarantine_with_root(&quarantine_root).unwrap();
        assert_eq!(status.entries.len(), 1);
    }

    #[test]
    fn save_shield_blocks_without_override_and_allows_with_override() {
        let tmp = TempDir::new().unwrap();
        let game = tmp.path().join("library").join("SaveGame");
        fs::create_dir_all(&game).unwrap();
        // Save file should trigger shield
        write_file(&game.join("profile.sav"), "SAVE");
        // Make it not "recent" is irrelevant because .sav triggers; but keep it simple.

        let quarantine_root = tmp.path().join("qroot");

        // Blocked
        let req_blocked = CleanRequest {
            mode: CleanMode::Quarantine,
            items: vec![sample_target(&game, false)],
        };
        let result = clean_items_with_root(&quarantine_root, req_blocked).unwrap();
        assert_eq!(result.cleaned_count, 0);
        assert_eq!(result.failures.len(), 1);
        assert!(result.failures[0].error.contains("Save-File Shield"));
        assert!(game.exists());

        // Allowed with override
        let req_allowed = CleanRequest {
            mode: CleanMode::Quarantine,
            items: vec![sample_target(&game, true)],
        };
        let result2 = clean_items_with_root(&quarantine_root, req_allowed).unwrap();
        assert_eq!(result2.cleaned_count, 1);
        assert!(result2.failures.is_empty());
        assert!(!game.exists());
    }

    #[test]
    fn forbidden_path_is_rejected() {
        let tmp = TempDir::new().unwrap();
        let quarantine_root = tmp.path().join("qroot");
        let forbidden = if cfg!(windows) {
            r"C:\Windows".to_string()
        } else {
            "/".to_string()
        };
        let req = CleanRequest {
            mode: CleanMode::Quarantine,
            items: vec![CleanTargetInput {
                id: "bad".to_string(),
                name: "Windows".to_string(),
                path: forbidden,
                launcher: LauncherKind::Custom,
                category: CleanCategory::OrphanedGameFolder,
                size_bytes: 0,
                allow_save_override: true,
            }],
        };
        let result = clean_items_with_root(&quarantine_root, req).unwrap();
        assert_eq!(result.cleaned_count, 0);
        assert_eq!(result.failures.len(), 1);
        assert!(result.failures[0].error.contains("not allowed") || result.failures[0].error.contains("Failed to access") || result.failures[0].error.contains("safety"));
    }

    #[test]
    fn purge_quarantined_item_removes_payload_and_manifest_entry() {
        let tmp = TempDir::new().unwrap();
        let game = tmp.path().join("library").join("OldGame");
        fs::create_dir_all(&game).unwrap();
        write_file(&game.join("data.bin"), "hello");

        let quarantine_root = tmp.path().join("qroot");
        let req = CleanRequest {
            mode: CleanMode::Quarantine,
            items: vec![sample_target(&game, true)],
        };
        let result = clean_items_with_root(&quarantine_root, req).unwrap();
        assert_eq!(result.cleaned_count, 1, "failures: {:?}", result.failures);
        let entry = result.quarantined_items[0].clone();
        let qpath = PathBuf::from(&entry.quarantine_path);
        assert!(qpath.exists());

        let purged_bytes = purge_quarantine_with_root(&quarantine_root, &entry.id).unwrap();
        assert!(purged_bytes > 0);
        assert!(!qpath.exists());
        let status = list_quarantine_with_root(&quarantine_root).unwrap();
        assert!(status.entries.is_empty());
        assert!(!quarantine_root.join("items").join(&entry.id).exists());
    }
}
