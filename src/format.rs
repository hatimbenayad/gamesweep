use crate::core::models::{CandidateItem, CleanCategory, LauncherKind};

const KB: f64 = 1024.0;
const MB: f64 = 1024.0 * 1024.0;
const GB: f64 = 1024.0 * 1024.0 * 1024.0;
const TB: f64 = 1024.0 * 1024.0 * 1024.0 * 1024.0;

const MINUTE_SECS: u64 = 60;
const DAY_SECS: u64 = 86_400;
const WEEK_SECS: u64 = 7 * DAY_SECS;
const MONTH_SECS: u64 = 30 * DAY_SECS;
const YEAR_SECS: u64 = 365 * DAY_SECS;

pub fn format_bytes(bytes: u64) -> String {
    let value = bytes as f64;
    if value < KB {
        format!("{bytes} B")
    } else if value < MB {
        format!("{:.1} KB", value / KB)
    } else if value < GB {
        format!("{:.1} MB", value / MB)
    } else if value < TB {
        format!("{:.1} GB", value / GB)
    } else {
        format!("{:.2} TB", value / TB)
    }
}

pub fn format_gb_parts(bytes: u64) -> (String, &'static str) {
    let value = bytes as f64;
    if value >= GB {
        (format!("{:.2}", value / GB), "GB")
    } else if value >= MB {
        (format!("{:.0}", value / MB), "MB")
    } else if value >= KB {
        (format!("{:.0}", value / KB), "KB")
    } else {
        (format!("{bytes}"), "B")
    }
}

pub fn format_relative_time(epoch_secs: u64, now_secs: u64) -> String {
    let diff = now_secs.saturating_sub(epoch_secs);
    if diff < MINUTE_SECS {
        "Just now".to_string()
    } else if diff < DAY_SECS {
        "Today".to_string()
    } else if diff < WEEK_SECS {
        format!("{}d ago", diff / DAY_SECS)
    } else if diff < MONTH_SECS {
        format!("{}w ago", diff / WEEK_SECS)
    } else if diff < YEAR_SECS {
        format!("{}mo ago", diff / MONTH_SECS)
    } else {
        format!("{}y ago", diff / YEAR_SECS)
    }
}

pub fn now_epoch_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn item_age_label(last_modified_epoch_ms: Option<u64>) -> String {
    match last_modified_epoch_ms {
        Some(ms) => format_relative_time(ms / 1000, now_epoch_secs()),
        None => "Unknown age".to_string(),
    }
}

pub fn quarantine_time_summary(iso: &str) -> String {
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(iso) {
        let rel = format_relative_time(dt.timestamp().max(0) as u64, now_epoch_secs());
        return format!("{rel} · {}", dt.format("%Y-%m-%d %H:%M"));
    }
    for fmt in ["%Y-%m-%dT%H:%M:%S%.f", "%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M:%S"] {
        if let Ok(ndt) = chrono::NaiveDateTime::parse_from_str(iso, fmt) {
            let ts = ndt.and_utc().timestamp().max(0) as u64;
            let rel = format_relative_time(ts, now_epoch_secs());
            return format!("{rel} · {}", ndt.format("%Y-%m-%d %H:%M"));
        }
    }
    iso.to_string()
}

pub fn candidate_has_save_files(item: &CandidateItem) -> bool {
    item.save_shield.locked
        || item.save_shield.badge.is_some()
        || !item.save_shield.reasons.is_empty()
        || !item.save_shield.matched_files.is_empty()
}

pub fn is_item_locked(item: &CandidateItem, unlocked_ids: &[String]) -> bool {
    candidate_has_save_files(item) && !unlocked_ids.iter().any(|id| id == &item.id)
}

pub fn category_label(category: &CleanCategory) -> &'static str {
    match category {
        CleanCategory::OrphanedGameFolder => "Orphaned Game Folders",
        CleanCategory::LeftoverMod => "Leftover Mods",
        CleanCategory::DeadShaderCache => "Dead Shader Caches",
        CleanCategory::OrphanedCompatdata => "Orphaned Compatdata",
        CleanCategory::Redistributable => "Redistributables",
    }
}

pub fn category_short_label(category: &CleanCategory) -> &'static str {
    match category {
        CleanCategory::OrphanedGameFolder => "Orphaned Games",
        CleanCategory::LeftoverMod => "Leftover Mods",
        CleanCategory::DeadShaderCache => "Shader Caches",
        CleanCategory::OrphanedCompatdata => "Compatdata",
        CleanCategory::Redistributable => "Redistributables",
    }
}

pub fn category_accent_hex(category: &CleanCategory) -> &'static str {
    match category {
        CleanCategory::OrphanedGameFolder => "#f59e0b",
        CleanCategory::LeftoverMod => "#8b5cf6",
        CleanCategory::DeadShaderCache => "#06b6d4",
        CleanCategory::OrphanedCompatdata => "#10b981",
        CleanCategory::Redistributable => "#f43f5e",
    }
}

pub fn category_badge_class(category: &CleanCategory) -> &'static str {
    match category {
        CleanCategory::OrphanedGameFolder => "border-amber-500/30 bg-amber-500/10 text-amber-300",
        CleanCategory::LeftoverMod => "border-violet-500/30 bg-violet-500/10 text-violet-300",
        CleanCategory::DeadShaderCache => "border-cyan-500/30 bg-cyan-500/10 text-cyan-300",
        CleanCategory::OrphanedCompatdata => "border-emerald-500/30 bg-emerald-500/10 text-emerald-300",
        CleanCategory::Redistributable => "border-rose-500/30 bg-rose-500/10 text-rose-300",
    }
}

pub fn category_dot_class(category: &CleanCategory) -> &'static str {
    match category {
        CleanCategory::OrphanedGameFolder => "bg-amber-500",
        CleanCategory::LeftoverMod => "bg-violet-500",
        CleanCategory::DeadShaderCache => "bg-cyan-500",
        CleanCategory::OrphanedCompatdata => "bg-emerald-500",
        CleanCategory::Redistributable => "bg-rose-500",
    }
}

pub fn category_progress_class(category: &CleanCategory) -> &'static str {
    match category {
        CleanCategory::OrphanedGameFolder => "bg-amber-500",
        CleanCategory::LeftoverMod => "bg-violet-500",
        CleanCategory::DeadShaderCache => "bg-cyan-500",
        CleanCategory::OrphanedCompatdata => "bg-emerald-500",
        CleanCategory::Redistributable => "bg-rose-500",
    }
}

pub fn category_tile_class(category: &CleanCategory) -> &'static str {
    match category {
        CleanCategory::OrphanedGameFolder => {
            "bg-amber-500/15 hover:bg-amber-500/25 border-amber-500/35 text-amber-100"
        }
        CleanCategory::LeftoverMod => {
            "bg-violet-500/15 hover:bg-violet-500/25 border-violet-500/35 text-violet-100"
        }
        CleanCategory::DeadShaderCache => {
            "bg-cyan-500/15 hover:bg-cyan-500/25 border-cyan-500/35 text-cyan-100"
        }
        CleanCategory::OrphanedCompatdata => {
            "bg-emerald-500/15 hover:bg-emerald-500/25 border-emerald-500/35 text-emerald-100"
        }
        CleanCategory::Redistributable => {
            "bg-rose-500/15 hover:bg-rose-500/25 border-rose-500/35 text-rose-100"
        }
    }
}

pub fn category_tab_value(category: &CleanCategory) -> &'static str {
    match category {
        CleanCategory::OrphanedGameFolder => "games",
        CleanCategory::LeftoverMod => "mods",
        CleanCategory::DeadShaderCache => "shaders",
        CleanCategory::OrphanedCompatdata => "compatdata",
        CleanCategory::Redistributable => "redist",
    }
}

pub fn category_for_tab(tab: &str) -> Option<CleanCategory> {
    match tab {
        "games" => Some(CleanCategory::OrphanedGameFolder),
        "mods" => Some(CleanCategory::LeftoverMod),
        "shaders" => Some(CleanCategory::DeadShaderCache),
        "compatdata" => Some(CleanCategory::OrphanedCompatdata),
        "redist" => Some(CleanCategory::Redistributable),
        _ => None,
    }
}

pub fn launcher_label(kind: &LauncherKind) -> &'static str {
    match kind {
        LauncherKind::Steam => "Steam",
        LauncherKind::Epic => "Epic",
        LauncherKind::Gog => "GOG",
        LauncherKind::DodiRepacks => "DODI-Repacks",
        LauncherKind::FitGirl => "FitGirl",
        LauncherKind::Xbox => "Xbox",
        LauncherKind::Ea => "EA App",
        LauncherKind::Ubisoft => "Ubisoft",
        LauncherKind::BattleNet => "Battle.net",
        LauncherKind::Custom => "Custom",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreemapInput {
    pub id: String,
    pub label: String,
    pub bytes: u64,
    pub category: CleanCategory,
    pub has_save_files: bool,
    pub launcher: LauncherKind,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TreemapRect {
    pub id: String,
    pub label: String,
    pub bytes: u64,
    pub category: CleanCategory,
    pub has_save_files: bool,
    pub launcher: LauncherKind,
    pub x_pct: f64,
    pub y_pct: f64,
    pub w_pct: f64,
    pub h_pct: f64,
}

fn worst_from_stats(sum: f64, min_a: f64, max_a: f64, side: f64) -> f64 {
    if sum <= 0.0 || min_a <= 0.0 || side <= 0.0 {
        return f64::INFINITY;
    }
    let s2 = sum * sum;
    let side2 = side * side;
    (s2 / (min_a * side2)).max((max_a * side2) / s2)
}

fn row_stats(row: &[(usize, f64)]) -> (f64, f64, f64) {
    let mut sum = 0.0;
    let mut min_a = f64::INFINITY;
    let mut max_a = 0.0_f64;
    for &(_, area) in row {
        sum += area;
        if area < min_a {
            min_a = area;
        }
        if area > max_a {
            max_a = area;
        }
    }
    (sum, min_a, max_a)
}

struct LayoutBox {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    width: f64,
    height: f64,
}

impl LayoutBox {
    fn push_rect(
        &self,
        out: &mut Vec<TreemapRect>,
        item: &TreemapInput,
        rx: f64,
        ry: f64,
        rw: f64,
        rh: f64,
    ) {
        let x_pct = (rx / self.width * 100.0).clamp(0.0, 100.0);
        let y_pct = (ry / self.height * 100.0).clamp(0.0, 100.0);
        let w_pct = (rw / self.width * 100.0).max(0.0).min(100.0 - x_pct);
        let h_pct = (rh / self.height * 100.0).max(0.0).min(100.0 - y_pct);
        out.push(TreemapRect {
            id: item.id.clone(),
            label: item.label.clone(),
            bytes: item.bytes,
            category: item.category.clone(),
            has_save_files: item.has_save_files,
            launcher: item.launcher.clone(),
            x_pct,
            y_pct,
            w_pct,
            h_pct,
        });
    }

    fn shortest_side(&self) -> f64 {
        self.w.min(self.h)
    }

    fn layout_row(
        &mut self,
        row: &[(usize, f64)],
        ordered: &[&TreemapInput],
        out: &mut Vec<TreemapRect>,
    ) {
        if row.is_empty() {
            return;
        }
        let (row_sum, _, _) = row_stats(row);
        if row_sum <= 0.0 || self.w <= 0.0 || self.h <= 0.0 {
            return;
        }
        if self.w >= self.h {
            let strip_w = (row_sum / self.h).min(self.w);
            let mut cy = self.y;
            for &(idx, area) in row {
                let item_h = (area / strip_w).max(0.0);
                self.push_rect(out, ordered[idx], self.x, cy, strip_w, item_h);
                cy += item_h;
            }
            self.x += strip_w;
            self.w = (self.w - strip_w).max(0.0);
        } else {
            let strip_h = (row_sum / self.w).min(self.h);
            let mut cx = self.x;
            for &(idx, area) in row {
                let item_w = (area / strip_h).max(0.0);
                self.push_rect(out, ordered[idx], cx, self.y, item_w, strip_h);
                cx += item_w;
            }
            self.y += strip_h;
            self.h = (self.h - strip_h).max(0.0);
        }
    }
}

pub fn compute_squarified_treemap(
    items: &[TreemapInput],
    width: f64,
    height: f64,
) -> Vec<TreemapRect> {
    if items.is_empty() || width <= 0.0 || height <= 0.0 || !width.is_finite() || !height.is_finite() {
        return Vec::new();
    }

    let mut ordered: Vec<&TreemapInput> = items.iter().collect();
    ordered.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.label.cmp(&b.label)));

    let total_bytes: f64 = ordered.iter().map(|i| i.bytes as f64).sum();
    let weights: Vec<f64> = if total_bytes <= 0.0 {
        vec![1.0; ordered.len()]
    } else {
        let floor_weight = (total_bytes * 0.0002).max(1.0);
        ordered
            .iter()
            .map(|i| if i.bytes == 0 { floor_weight } else { i.bytes as f64 })
            .collect()
    };
    let total_weight: f64 = weights.iter().sum();
    let scale = (width * height) / total_weight;
    let areas: Vec<f64> = weights.iter().map(|w| w * scale).collect();

    let mut rects: Vec<TreemapRect> = Vec::with_capacity(ordered.len());
    let mut remaining = LayoutBox {
        x: 0.0,
        y: 0.0,
        w: width,
        h: height,
        width,
        height,
    };
    let mut row: Vec<(usize, f64)> = Vec::new();
    let mut i = 0;

    while i < areas.len() || !row.is_empty() {
        if i < areas.len() {
            let side = remaining.shortest_side();
            let next_area = areas[i];
            let add_to_row = if row.is_empty() || side <= 0.0 {
                true
            } else {
                let (sum, min_a, max_a) = row_stats(&row);
                let current_worst = worst_from_stats(sum, min_a, max_a, side);
                let next_worst = worst_from_stats(
                    sum + next_area,
                    min_a.min(next_area),
                    max_a.max(next_area),
                    side,
                );
                next_worst <= current_worst
            };
            if add_to_row {
                row.push((i, next_area));
                i += 1;
                continue;
            }
        }
        remaining.layout_row(&row, &ordered, &mut rects);
        row.clear();
    }

    rects
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn format_bytes_units() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1024), "1.0 KB");
        assert_eq!(format_bytes((14.2 * 1024.0) as u64), "14.2 KB");
        assert_eq!(format_bytes((84.6 * MB) as u64), "84.6 MB");
        assert_eq!(format_bytes((12.4 * GB) as u64), "12.4 GB");
        assert_eq!(format_bytes((1.25 * TB) as u64), "1.25 TB");
    }

    #[test]
    fn format_gb_parts_units() {
        assert_eq!(format_gb_parts(0), ("0".to_string(), "B"));
        assert_eq!(format_gb_parts(768), ("768".to_string(), "B"));
        assert_eq!(format_gb_parts(8 * 1024), ("8".to_string(), "KB"));
        assert_eq!(format_gb_parts(420 * MB as u64), ("420".to_string(), "MB"));
        let (num, unit) = format_gb_parts((18.42 * GB) as u64);
        assert_eq!(unit, "GB");
        assert_eq!(num, "18.42");
    }

    #[test]
    fn relative_time_buckets() {
        let now = 1_700_000_000u64;
        assert_eq!(format_relative_time(now, now), "Just now");
        assert_eq!(format_relative_time(now + 50, now), "Just now");
        assert_eq!(format_relative_time(now - 120, now), "Today");
        assert_eq!(format_relative_time(now - 23 * 3600, now), "Today");
        assert_eq!(format_relative_time(now - 3 * DAY_SECS, now), "3d ago");
        assert_eq!(format_relative_time(now - 14 * DAY_SECS, now), "2w ago");
        assert_eq!(format_relative_time(now - 150 * DAY_SECS, now), "5mo ago");
        assert_eq!(format_relative_time(now - 400 * DAY_SECS, now), "1y ago");
    }

    fn sample_input(id: &str, bytes: u64) -> TreemapInput {
        TreemapInput {
            id: id.to_string(),
            label: format!("Item {id}"),
            bytes,
            category: CleanCategory::OrphanedGameFolder,
            has_save_files: false,
            launcher: LauncherKind::Steam,
        }
    }

    fn assert_valid_partition(rects: &[TreemapRect], expected_len: usize, width: f64, height: f64) {
        assert_eq!(rects.len(), expected_len);
        let mut area_sum = 0.0;
        let mut ids = HashSet::new();
        for r in rects {
            assert!(ids.insert(r.id.clone()), "duplicate rect id {}", r.id);
            assert!(r.x_pct >= -1e-9, "negative x_pct {}", r.x_pct);
            assert!(r.y_pct >= -1e-9, "negative y_pct {}", r.y_pct);
            assert!(r.w_pct >= 0.0, "negative w_pct");
            assert!(r.h_pct >= 0.0, "negative h_pct");
            assert!(r.x_pct + r.w_pct <= 100.0 + 1e-6, "rect exceeds right bound");
            assert!(r.y_pct + r.h_pct <= 100.0 + 1e-6, "rect exceeds bottom bound");
            area_sum += r.w_pct * r.h_pct;
        }
        assert!(
            (area_sum - 10_000.0).abs() < 1e-4,
            "expected 100% area conservation, got {area_sum}"
        );

        for i in 0..rects.len() {
            for j in (i + 1)..rects.len() {
                let a = &rects[i];
                let b = &rects[j];
                let overlap_w = (a.x_pct + a.w_pct).min(b.x_pct + b.w_pct) - a.x_pct.max(b.x_pct);
                let overlap_h = (a.y_pct + a.h_pct).min(b.y_pct + b.h_pct) - a.y_pct.max(b.y_pct);
                assert!(
                    overlap_w <= 1e-6 || overlap_h <= 1e-6,
                    "rects {} and {} overlap ({}x{}) in {width}x{height}",
                    a.id,
                    b.id,
                    overlap_w,
                    overlap_h
                );
            }
        }
    }

    #[test]
    fn treemap_empty() {
        assert!(compute_squarified_treemap(&[], 800.0, 300.0).is_empty());
    }

    #[test]
    fn treemap_single_item_fills_bounds() {
        let items = vec![sample_input("solo", 5_000_000)];
        let rects = compute_squarified_treemap(&items, 900.0, 300.0);
        assert_eq!(rects.len(), 1);
        assert_eq!(rects[0].id, "solo");
        assert!((rects[0].x_pct).abs() < 1e-9);
        assert!((rects[0].y_pct).abs() < 1e-9);
        assert!((rects[0].w_pct - 100.0).abs() < 1e-9);
        assert!((rects[0].h_pct - 100.0).abs() < 1e-9);
    }

    #[test]
    fn treemap_conserves_area_no_overlap_and_bounds() {
        let sizes = [
            50_000_000_000u64,
            30_000_000_000,
            12_500_000_000,
            8_000_000_000,
            4_200_000_000,
            3_100_000_000,
            2_000_000_000,
            1_200_000_000,
            800_000_000,
            500_000_000,
            250_000_000,
            120_000_000,
            60_000_000,
            25_000_000,
            10_000_000,
            1_000_000,
        ];
        let items: Vec<TreemapInput> = sizes
            .iter()
            .enumerate()
            .map(|(i, &s)| sample_input(&format!("id-{i}"), s))
            .collect();
        let rects = compute_squarified_treemap(&items, 1200.0, 300.0);
        assert_valid_partition(&rects, items.len(), 1200.0, 300.0);
    }

    #[test]
    fn treemap_all_zero_bytes_still_partitions() {
        let items: Vec<TreemapInput> = (0..7)
            .map(|i| sample_input(&format!("z-{i}"), 0))
            .collect();
        let rects = compute_squarified_treemap(&items, 640.0, 240.0);
        assert_valid_partition(&rects, items.len(), 640.0, 240.0);
    }

    #[test]
    fn treemap_mixed_zero_bytes_keeps_every_candidate() {
        let items = vec![
            sample_input("big", 10 * GB as u64),
            sample_input("zero", 0),
            sample_input("medium", GB as u64),
        ];
        let rects = compute_squarified_treemap(&items, 800.0, 400.0);
        assert_valid_partition(&rects, 3, 800.0, 400.0);
        let big = rects.iter().find(|r| r.id == "big").unwrap();
        assert!(big.w_pct * big.h_pct > 8_000.0);
    }

    fn candidate_with_shield(locked: bool, badge: Option<String>, reasons: Vec<String>) -> CandidateItem {
        CandidateItem {
            id: "cand-1".to_string(),
            name: "Example Game".to_string(),
            path: "C:\\Games\\ExampleGame".to_string(),
            launcher: LauncherKind::Steam,
            category: CleanCategory::OrphanedGameFolder,
            size_bytes: GB as u64,
            file_count: 12,
            last_modified_epoch_ms: None,
            reason: "Orphaned".to_string(),
            app_id: Some("12345".to_string()),
            save_shield: crate::core::models::SaveShieldInfo {
                locked,
                badge,
                reasons,
                matched_files: Vec::new(),
            },
            selected_by_default: false,
        }
    }

    #[test]
    fn save_shield_lock_requires_explicit_unlock() {
        let clean = candidate_with_shield(false, None, Vec::new());
        assert!(!candidate_has_save_files(&clean));
        assert!(!is_item_locked(&clean, &[]));

        let mut locked = candidate_with_shield(true, None, Vec::new());
        assert!(candidate_has_save_files(&locked));
        assert!(is_item_locked(&locked, &[]));
        assert!(!is_item_locked(&locked, &["cand-1".to_string()]));

        locked.save_shield.locked = false;
        locked.save_shield.badge = Some("Contains Save Files".to_string());
        assert!(candidate_has_save_files(&locked));
        assert!(is_item_locked(&locked, &[]));

        let with_reasons = candidate_with_shield(false, None, vec!["savegame.sav".to_string()]);
        assert!(candidate_has_save_files(&with_reasons));
    }

    #[test]
    fn quarantine_time_summary_formats_iso_and_fallback() {
        let summary = quarantine_time_summary("2026-12-30T10:00:00Z");
        assert!(summary.contains("·"));
        assert_eq!(quarantine_time_summary("not-a-date"), "not-a-date");
    }
}
