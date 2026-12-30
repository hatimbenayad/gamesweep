use crate::components::candidate_list::CandidateList;
use crate::components::confirm_dialog::ConfirmDialog;
use crate::components::onboarding_dialog::{
    mark_onboarding_completed, should_show_onboarding, OnboardingDialog,
};
use crate::components::quarantine_sheet::QuarantineSheet;
use crate::components::treemap::StorageBreakdown;
use crate::core::models::{
    CandidateItem, CleanMode, CleanRequest, CleanTargetInput, DetectedLauncher, LauncherKind,
    QuarantineStatus, ScanRequest, ScanSummary,
};
use crate::core::quarantine::{
    clean_items_default, list_quarantine_default, purge_quarantine_default, restore_quarantine_default,
};
use crate::core::scanner::{detect_launchers_async, scan_storage_async};
use crate::format::{
    candidate_has_save_files, category_for_tab, category_label, category_tab_value,
    format_bytes, format_gb_parts, is_item_locked, launcher_label,
};
use crate::ui::alert::{Alert, AlertDescription, AlertTitle, AlertVariant};
use crate::ui::badge::{Badge, BadgeSize, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::{Card, CardAction, CardContent, CardHeader};
use crate::ui::input::Input;
use dioxus::prelude::*;
use icons::{
    ArchiveRestore, Check, FolderOpen, FolderSearch2, Gamepad2, HardDrive, Info,
    LoaderCircle, Lock, OctagonAlert, Plus, RefreshCw, Shield, ShieldAlert, ShieldCheck, Sparkles,
    Trash2, TriangleAlert, X,
};

const TAILWIND_CSS: &str = include_str!("../assets/tailwind.css");

#[derive(Clone, PartialEq)]
struct StatusNotice {
    variant: AlertVariant,
    title: String,
    message: String,
    open_vault_action: bool,
}

#[derive(Clone, Copy)]
struct AppSignals {
    launchers: Signal<Vec<DetectedLauncher>>,
    scan_summary: Signal<Option<ScanSummary>>,
    quarantine_status: Signal<Option<QuarantineStatus>>,
    quarantine_loading: Signal<bool>,
    scanning: Signal<bool>,
    custom_folders: Signal<Vec<String>>,
    include_gpu_caches: Signal<bool>,
    manual_rescan: Signal<u64>,
    scan_gen: Signal<u64>,
    selected_ids: Signal<Vec<String>>,
    unlocked_ids: Signal<Vec<String>>,
    candidate_tab: Signal<String>,
    clean_mode: Signal<CleanMode>,
    confirm_open: Signal<bool>,
    cleaning: Signal<bool>,
    quarantine_open: Signal<bool>,
    quarantine_busy_id: Signal<Option<String>>,
    quarantine_busy_kind: Signal<Option<String>>,
    reveal_request: Signal<Option<(String, u64)>>,
    status_notice: Signal<Option<StatusNotice>>,
    reclaimed_target: Signal<u64>,
    reclaimed_display: Signal<u64>,
    reclaim_anim_gen: Signal<u64>,
}

fn animate_reclaimed(mut s: AppSignals) {
    let gen = s.reclaim_anim_gen.peek().saturating_add(1);
    s.reclaim_anim_gen.set(gen);
    let target = *s.reclaimed_target.peek();
    let start_val = *s.reclaimed_display.peek();
    if start_val == target {
        return;
    }

    spawn(async move {
        let mut s = s;
        const STEPS: u64 = 24;
        for step in 1..=STEPS {
            let _ = tokio::task::spawn_blocking(|| {
                std::thread::sleep(std::time::Duration::from_millis(25));
            })
            .await;
            if *s.reclaim_anim_gen.peek() != gen {
                return;
            }
            let t = step as f64 / STEPS as f64;
            let eased = 1.0 - (1.0 - t).powi(3);
            let val = (start_val as f64 + (target as f64 - start_val as f64) * eased)
                .max(0.0)
                .round() as u64;
            s.reclaimed_display.set(val);
        }
        if *s.reclaim_anim_gen.peek() == gen {
            s.reclaimed_display.set(target);
        }
    });
}

fn trigger_rescan(mut s: AppSignals) {
    let next = s.manual_rescan.peek().saturating_add(1);
    s.manual_rescan.set(next);
}

async fn refresh_quarantine_only(mut s: AppSignals) {
    s.quarantine_loading.set(true);
    let res = list_quarantine_default().await;
    s.quarantine_loading.set(false);
    if let Ok(status) = res {
        s.quarantine_status.set(Some(status));
    }
}

async fn run_full_scan(folders: Vec<String>, include_gpu_caches: bool, mut s: AppSignals) {
    let gen = s.scan_gen.peek().saturating_add(1);
    s.scan_gen.set(gen);
    s.scanning.set(true);

    let det_res = detect_launchers_async().await;
    let req = ScanRequest {
        custom_folders: folders,
        include_gpu_caches: Some(include_gpu_caches),
        ..ScanRequest::default()
    };
    let scan_res = scan_storage_async(req).await;
    let q_res = list_quarantine_default().await;

    if *s.scan_gen.peek() != gen {
        return;
    }

    s.scanning.set(false);
    s.quarantine_loading.set(false);

    match q_res {
        Ok(qs) => s.quarantine_status.set(Some(qs)),
        Err(err) => {
            s.status_notice.set(Some(StatusNotice {
                variant: AlertVariant::Warning,
                title: "Could not load Quarantine Vault".to_string(),
                message: err,
                open_vault_action: false,
            }));
        }
    }

    match scan_res {
        Ok(summary) => {
            if let Ok(detected) = det_res {
                if !detected.is_empty() {
                    s.launchers.set(detected);
                } else {
                    s.launchers.set(summary.launchers.clone());
                }
            } else if !summary.launchers.is_empty() {
                s.launchers.set(summary.launchers.clone());
            }

            let first_scan = s.scan_summary.peek().is_none();
            if first_scan {
                let initial_selected: Vec<String> = summary
                    .items
                    .iter()
                    .filter(|it| it.selected_by_default && !candidate_has_save_files(it))
                    .map(|it| it.id.clone())
                    .collect();
                s.selected_ids.set(initial_selected);
                s.unlocked_ids.set(Vec::new());
            } else {
                let valid_unlocked: Vec<String> = s
                    .unlocked_ids
                    .peek()
                    .iter()
                    .filter(|uid| {
                        summary
                            .items
                            .iter()
                            .any(|it| &it.id == *uid && candidate_has_save_files(it))
                    })
                    .cloned()
                    .collect();
                let valid_selected: Vec<String> = s
                    .selected_ids
                    .peek()
                    .iter()
                    .filter(|sid| {
                        summary.items.iter().any(|it| {
                            &it.id == *sid && !is_item_locked(it, &valid_unlocked)
                        })
                    })
                    .cloned()
                    .collect();
                s.unlocked_ids.set(valid_unlocked);
                s.selected_ids.set(valid_selected);
            }

            s.scan_summary.set(Some(summary));
        }
        Err(err) => {
            s.status_notice.set(Some(StatusNotice {
                variant: AlertVariant::Destructive,
                title: "Storage scan failed".to_string(),
                message: err,
                open_vault_action: false,
            }));
        }
    }
}

fn add_custom_folder(raw: &str, mut s: AppSignals) {
    let trimmed = raw.trim().trim_matches('"').trim().to_string();
    if trimmed.is_empty() {
        return;
    }
    if s
        .custom_folders
        .peek()
        .iter()
        .any(|p| p.eq_ignore_ascii_case(&trimmed))
    {
        return;
    }
    let mut next = s.custom_folders.peek().clone();
    next.push(trimmed);
    s.custom_folders.set(next);
}

fn remove_custom_folder(path: &str, mut s: AppSignals) {
    let next: Vec<String> = s
        .custom_folders
        .peek()
        .iter()
        .filter(|p| p.as_str() != path)
        .cloned()
        .collect();
    s.custom_folders.set(next);
}

async fn handle_restore(id: String, mut s: AppSignals) {
    if s.quarantine_busy_id.peek().is_some() {
        return;
    }
    s.quarantine_busy_id.set(Some(id.clone()));
    s.quarantine_busy_kind.set(Some("restore".to_string()));

    let res = restore_quarantine_default(id).await;

    s.quarantine_busy_id.set(None);
    s.quarantine_busy_kind.set(None);

    match res {
        Ok(restored) => {
            let new_target = s.reclaimed_target.peek().saturating_sub(restored.size_bytes);
            s.reclaimed_target.set(new_target);
            animate_reclaimed(s);

            s.status_notice.set(Some(StatusNotice {
                variant: AlertVariant::Success,
                title: format!("Restored \"{}\" ({})", restored.name, format_bytes(restored.size_bytes)),
                message: format!("Returned to original location: {}", restored.restored_path),
                open_vault_action: false,
            }));
            refresh_quarantine_only(s).await;
            trigger_rescan(s);
        }
        Err(err) => {
            s.status_notice.set(Some(StatusNotice {
                variant: AlertVariant::Destructive,
                title: "Restore failed".to_string(),
                message: err,
                open_vault_action: false,
            }));
        }
    }
}

async fn handle_purge(id: String, mut s: AppSignals) {
    if s.quarantine_busy_id.peek().is_some() {
        return;
    }
    let known_size = s
        .quarantine_status
        .peek()
        .as_ref()
        .and_then(|q| q.entries.iter().find(|e| e.id == id))
        .map(|e| e.size_bytes)
        .unwrap_or(0);

    s.quarantine_busy_id.set(Some(id.clone()));
    s.quarantine_busy_kind.set(Some("purge".to_string()));

    let res = purge_quarantine_default(id).await;

    s.quarantine_busy_id.set(None);
    s.quarantine_busy_kind.set(None);

    match res {
        Ok(freed) => {
            let shown = if freed > 0 { freed } else { known_size };
            s.status_notice.set(Some(StatusNotice {
                variant: AlertVariant::Success,
                title: "Purged from Quarantine Vault".to_string(),
                message: format!("Permanently deleted ({}) — cannot be restored.", format_bytes(shown)),
                open_vault_action: false,
            }));
            refresh_quarantine_only(s).await;
            trigger_rescan(s);
        }
        Err(err) => {
            s.status_notice.set(Some(StatusNotice {
                variant: AlertVariant::Destructive,
                title: "Purge failed".to_string(),
                message: err,
                open_vault_action: false,
            }));
        }
    }
}

#[component]
pub fn App() -> Element {
    let s = AppSignals {
        launchers: use_signal(Vec::new),
        scan_summary: use_signal(|| None),
        quarantine_status: use_signal(|| None),
        quarantine_loading: use_signal(|| true),
        scanning: use_signal(|| true),
        custom_folders: use_signal(Vec::new),
        include_gpu_caches: use_signal(|| false),
        manual_rescan: use_signal(|| 0),
        scan_gen: use_signal(|| 0),
        selected_ids: use_signal(Vec::new),
        unlocked_ids: use_signal(Vec::new),
        candidate_tab: use_signal(|| "all".to_string()),
        clean_mode: use_signal(CleanMode::default),
        confirm_open: use_signal(|| false),
        cleaning: use_signal(|| false),
        quarantine_open: use_signal(|| false),
        quarantine_busy_id: use_signal(|| None),
        quarantine_busy_kind: use_signal(|| None),
        reveal_request: use_signal(|| None),
        status_notice: use_signal(|| None),
        reclaimed_target: use_signal(|| 0),
        reclaimed_display: use_signal(|| 0),
        reclaim_anim_gen: use_signal(|| 0),
    };

    use_effect(move || {
        let folders = s.custom_folders.read().clone();
        let include_gpu = *s.include_gpu_caches.read();
        let _manual_tick = *s.manual_rescan.read();
        spawn(run_full_scan(folders, include_gpu, s));
    });

    let mut show_paste = use_signal(|| false);
    let mut paste_value = use_signal(String::new);
    let mut onboarding_open = use_signal(should_show_onboarding);

    let scanning = *s.scanning.read();
    let candidate_tab = s.candidate_tab.read().clone();
    let selected_ids = s.selected_ids.read().clone();
    let unlocked_ids = s.unlocked_ids.read().clone();
    let custom_folders = s.custom_folders.read().clone();
    let include_gpu_caches = *s.include_gpu_caches.read();
    let clean_mode = s.clean_mode.read().clone();
    let confirm_open = *s.confirm_open.read();
    let cleaning = *s.cleaning.read();
    let quarantine_open = *s.quarantine_open.read();
    let quarantine_status = s.quarantine_status.read().clone();
    let quarantine_loading = *s.quarantine_loading.read();
    let quarantine_busy_id = s.quarantine_busy_id.read().clone();
    let quarantine_busy_kind = s.quarantine_busy_kind.read().clone();
    let status_notice = s.status_notice.read().clone();
    let launchers_list = s.launchers.read().clone();
    let summary_opt = s.scan_summary.read().clone();

    let empty_vec = Vec::new();
    let items: &[CandidateItem] = summary_opt
        .as_ref()
        .map(|sum| sum.items.as_slice())
        .unwrap_or(&empty_vec);

    let total_reclaimable_bytes = summary_opt
        .as_ref()
        .map(|sum| sum.total_reclaimable_bytes)
        .unwrap_or(0);
    let safe_bytes = summary_opt
        .as_ref()
        .map(|sum| sum.safe_to_clean_bytes)
        .unwrap_or(0);
    let shielded_count = summary_opt
        .as_ref()
        .map(|sum| sum.shielded_item_count)
        .unwrap_or(0);
    let shielded_bytes: u64 = items
        .iter()
        .filter(|it| candidate_has_save_files(it))
        .map(|it| it.size_bytes)
        .sum();

    let selected_items: Vec<CandidateItem> = items
        .iter()
        .filter(|it| selected_ids.iter().any(|id| id == &it.id) && !is_item_locked(it, &unlocked_ids))
        .cloned()
        .collect();
    let selected_bytes: u64 = selected_items.iter().map(|it| it.size_bytes).sum();

    let vault_count = quarantine_status
        .as_ref()
        .map(|q| q.entries.len())
        .unwrap_or(0);

    let (reclaim_num, reclaim_unit) = format_gb_parts(total_reclaimable_bytes);
    let (sel_num, sel_unit) = format_gb_parts(selected_bytes);
    let (reclaimed_now_num, reclaimed_now_unit) = format_gb_parts(*s.reclaimed_display.read());

    // Launchers: always show Steam, Epic, GOG, and DODI-Repacks plus any additional detected kinds.
    let merged_launchers: Vec<DetectedLauncher> = if launchers_list.is_empty() {
        summary_opt
            .as_ref()
            .map(|sum| sum.launchers.clone())
            .unwrap_or_default()
    } else {
        launchers_list.clone()
    };
    let mut launcher_order: Vec<LauncherKind> = vec![
        LauncherKind::Steam,
        LauncherKind::Epic,
        LauncherKind::Gog,
        LauncherKind::DodiRepacks,
    ];
    for l in &merged_launchers {
        if l.detected && !launcher_order.contains(&l.kind) {
            launcher_order.push(l.kind.clone());
        }
    }

    let last_scan_label = summary_opt
        .as_ref()
        .map(|sum| format!("Scanned in {} ms", sum.duration_ms));

    let active_filter_category = category_for_tab(&candidate_tab);

    rsx! {
        style { dangerous_inner_html: TAILWIND_CSS }
        div { class: "dark min-h-screen bg-background text-foreground antialiased",
            // Top Header Bar
            header { class: "sticky top-0 z-30 border-b border-border bg-background/90 backdrop-blur",
                div { class: "mx-auto flex max-w-[1600px] flex-wrap items-center justify-between gap-3 px-5 py-3",
                    div { class: "flex items-center gap-3",
                        div { class: "flex size-9 items-center justify-center rounded-lg bg-primary text-primary-foreground shadow-xs",
                            Gamepad2 { class: Some("size-5".to_string()) }
                        }
                        div { class: "flex flex-col gap-0.5",
                            div { class: "flex items-center gap-2",
                                h1 { class: "text-base font-semibold leading-none tracking-tight", "GameSweep" }
                                Badge { variant: BadgeVariant::Outline, size: BadgeSize::Sm,
                                    Lock { class: Some("size-2.5".to_string()) }
                                    "Local-First"
                                }
                            }
                            p { class: "text-[11px] text-muted-foreground", "Orphaned games, mods, shader & compatdata cleanup" }
                        }
                        div { class: "ml-2 hidden items-center gap-2 sm:flex",
                            if scanning {
                                Badge { variant: BadgeVariant::Info, size: BadgeSize::Sm,
                                    LoaderCircle { class: Some("size-3 animate-spin".to_string()) }
                                    "Scanning..."
                                }
                            } else {
                                Badge { variant: BadgeVariant::Success, size: BadgeSize::Sm,
                                    Sparkles { class: Some("size-3".to_string()) }
                                    "Ready"
                                }
                            }
                            if let Some(label) = &last_scan_label {
                                span { class: "mono-num text-[11px] text-muted-foreground", "{label}" }
                            }
                        }
                    }

                    div { class: "flex items-center gap-2",
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            title: Some("Open the quick-start guide".to_string()),
                            onclick: move |_| onboarding_open.set(true),
                            Info { class: Some("size-4".to_string()) }
                            "Guide"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Default,
                            onclick: move |_| {
                                let mut s = s;
                                s.quarantine_open.set(true);
                            },
                            ArchiveRestore { class: Some("size-4".to_string()) }
                            "Quarantine Vault"
                            Badge { variant: BadgeVariant::Secondary, size: BadgeSize::Sm, class: Some("mono-num ml-0.5".to_string()),
                                "{vault_count}"
                            }
                        }
                        Button {
                            variant: ButtonVariant::Default,
                            disabled: scanning,
                            title: Some("Rescan launchers, libraries, and custom folders".to_string()),
                            onclick: move |_| trigger_rescan(s),
                            if scanning {
                                RefreshCw { class: Some("size-4 animate-spin".to_string()) }
                                "Scanning..."
                            } else {
                                RefreshCw { class: Some("size-4".to_string()) }
                                "Rescan"
                            }
                        }
                    }
                }
            }

            main { class: "mx-auto max-w-[1600px] space-y-4 px-5 py-4",
                // Dismissible status alert
                if let Some(notice) = status_notice.clone() {
                    Alert {
                        variant: notice.variant,
                        class: Some("pr-12".to_string()),
                        match notice.variant {
                            AlertVariant::Success => rsx! { Check { class: Some("size-4 text-success-dark".to_string()) } },
                            AlertVariant::Warning => rsx! { TriangleAlert { class: Some("size-4 text-amber-400".to_string()) } },
                            AlertVariant::Destructive => rsx! { OctagonAlert { class: Some("size-4".to_string()) } },
                            AlertVariant::Default => rsx! { Shield { class: Some("size-4".to_string()) } },
                        },
                        AlertTitle { "{notice.title}" }
                        AlertDescription {
                            div { class: "flex flex-wrap items-center justify-between gap-3",
                                p { class: "break-all text-xs leading-relaxed", "{notice.message}" }
                                if notice.open_vault_action {
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                        class: Some("bg-background".to_string()),
                                        onclick: move |_| {
                                            let mut s = s;
                                            s.quarantine_open.set(true);
                                            s.status_notice.set(None);
                                        },
                                        ArchiveRestore { class: Some("size-3.5".to_string()) }
                                        "Open Quarantine"
                                    }
                                }
                            }
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconXs,
                            class: Some("absolute right-2.5 top-2.5 opacity-70 hover:opacity-100".to_string()),
                            aria_label: Some("Dismiss notification".to_string()),
                            onclick: move |_| {
                                let mut s = s;
                                s.status_notice.set(None);
                            },
                            X { class: Some("size-3.5".to_string()) }
                        }
                    }
                }

                // Launcher & Custom Folders Strip
                Card { class: "rounded-xl",
                    CardContent { class: "space-y-3 py-4",
                        div { class: "flex flex-wrap items-center justify-between gap-2",
                            div { class: "flex items-center gap-2 text-xs font-semibold uppercase tracking-wider text-muted-foreground",
                                HardDrive { class: Some("size-3.5".to_string()) }
                                "Launchers & Scan Roots"
                            }
                            span { class: "text-[11px] text-muted-foreground",
                                "Auto-detected libraries plus any custom folders you add"
                            }
                        }

                        div { class: "grid grid-cols-1 gap-2.5 sm:grid-cols-3 xl:grid-cols-4",
                            for kind in launcher_order.iter() {
                                {
                                    let det = merged_launchers.iter().find(|l| &l.kind == kind);
                                    let (name, detected_flag, installed, path_summary, tooltip) = match det {
                                        Some(l) => {
                                            let paths = if l.library_paths.is_empty() {
                                                l.root_path.clone()
                                            } else {
                                                l.library_paths.join("\n")
                                            };
                                            (
                                                launcher_label(&l.kind),
                                                l.detected,
                                                l.installed_count,
                                                l.root_path.clone(),
                                                format!("{} · {}\n{}", l.label, l.root_path, paths),
                                            )
                                        }
                                        None => (
                                            launcher_label(kind),
                                            false,
                                            0usize,
                                            "Not detected on this PC".to_string(),
                                            format!("{} was not auto-detected. You can add its folders via Custom Folders.", launcher_label(kind)),
                                        ),
                                    };
                                    let candidate_count = items.iter().filter(|it| &it.launcher == kind).count();

                                    rsx! {
                                        div {
                                            key: "{name}",
                                            title: "{tooltip}",
                                            class: "flex flex-col gap-1 rounded-lg border border-border bg-background/50 px-3 py-2.5",
                                            div { class: "flex items-center justify-between gap-2",
                                                div { class: "flex items-center gap-2",
                                                    span {
                                                        class: if detected_flag {
                                                            "size-2 rounded-full bg-emerald-500"
                                                        } else {
                                                            "size-2 rounded-full bg-muted-foreground/40"
                                                        }
                                                    }
                                                    span { class: "text-xs font-semibold text-foreground", "{name}" }
                                                }
                                                if detected_flag {
                                                    Badge { variant: BadgeVariant::Secondary, size: BadgeSize::Sm, class: Some("mono-num".to_string()),
                                                        "{installed} games"
                                                    }
                                                } else {
                                                    Badge { variant: BadgeVariant::Muted, size: BadgeSize::Sm, "Not detected" }
                                                }
                                            }
                                            div { class: "flex items-center justify-between gap-2 text-[11px] text-muted-foreground",
                                                span { class: "truncate mono-num", "{path_summary}" }
                                                span { class: "mono-num shrink-0", "{candidate_count} found" }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        div { class: "flex flex-wrap items-center gap-2 border-t border-border/60 pt-3",
                            span { class: "mr-1 flex items-center gap-1.5 text-xs font-medium text-muted-foreground",
                                FolderOpen { class: Some("size-3.5".to_string()) }
                                "Custom Folders:"
                            }
                            if custom_folders.is_empty() {
                                span { class: "text-xs text-muted-foreground/80", "None added" }
                            } else {
                                for folder in custom_folders.iter() {
                                    {
                                        let folder_path = folder.clone();
                                        rsx! {
                                            Badge {
                                                key: "{folder}",
                                                variant: BadgeVariant::Secondary,
                                                class: Some("gap-1.5 pl-2 pr-1 py-1 font-normal".to_string()),
                                                FolderOpen { class: Some("size-3 text-muted-foreground".to_string()) }
                                                span { class: "max-w-[240px] truncate mono-num text-[11px]", title: "{folder}", "{folder}" }
                                                button {
                                                    r#type: "button",
                                                    class: "ml-0.5 rounded p-0.5 text-muted-foreground transition-colors hover:bg-background/60 hover:text-foreground cursor-pointer",
                                                    title: "Remove custom folder",
                                                    "aria-label": "Remove {folder}",
                                                    onclick: move |_| remove_custom_folder(&folder_path, s),
                                                    X { class: Some("size-3".to_string()) }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            div { class: "ml-auto flex flex-wrap items-center gap-2",
                                Button {
                                    variant: if include_gpu_caches { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                    size: ButtonSize::Sm,
                                    title: Some("Opt-in scan of NVIDIA/AMD shader caches and CrashDumps".to_string()),
                                    onclick: move |_| {
                                        let mut sig = s.include_gpu_caches;
                                        let next = !*sig.peek();
                                        sig.set(next);
                                    },
                                    Sparkles { class: Some("size-3.5".to_string()) }
                                    if include_gpu_caches { "GPU & Crash Caches: On" } else { "GPU & Crash Caches: Off" }
                                }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    title: Some("Pick a folder natively to scan".to_string()),
                                    onclick: move |_| {
                                        spawn(async move {
                                            let picked = tokio::task::spawn_blocking(|| {
                                                rfd::FileDialog::new()
                                                    .set_title("Select folder to scan")
                                                    .pick_folder()
                                            })
                                            .await
                                            .ok()
                                            .flatten();
                                            if let Some(path) = picked {
                                                add_custom_folder(&path.to_string_lossy(), s);
                                            }
                                        });
                                    },
                                    "+ Browse Folder"
                                }
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| {
                                        let next = !*show_paste.peek();
                                        show_paste.set(next);
                                    },
                                    Plus { class: Some("size-3.5".to_string()) }
                                    "Paste path..."
                                }
                            }
                        }

                        if show_paste() {
                            div { class: "flex flex-wrap items-center gap-2 rounded-lg border border-border bg-background/50 p-2.5",
                                FolderSearch2 { class: Some("size-4 text-muted-foreground".to_string()) }
                                Input {
                                    placeholder: Some("Paste full folder path, e.g. D:\\SteamLibrary\\steamapps\\common\\OldGame".to_string()),
                                    value: Some(paste_value()),
                                    class: Some("h-8 max-w-md flex-1 mono-num text-xs".to_string()),
                                    oninput: move |event: FormEvent| paste_value.set(event.value()),
                                    onkeydown: move |event: KeyboardEvent| {
                                        if event.key() == Key::Enter {
                                            let val = paste_value.peek().clone();
                                            add_custom_folder(&val, s);
                                            paste_value.set(String::new());
                                        }
                                    },
                                }
                                Button {
                                    variant: ButtonVariant::Secondary,
                                    size: ButtonSize::Sm,
                                    disabled: paste_value.read().trim().is_empty(),
                                    onclick: move |_| {
                                        let val = paste_value.peek().clone();
                                        add_custom_folder(&val, s);
                                        paste_value.set(String::new());
                                    },
                                    "Add Folder"
                                }
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| {
                                        paste_value.set(String::new());
                                        show_paste.set(false);
                                    },
                                    "Cancel"
                                }
                                span { class: "text-[11px] text-muted-foreground", "Adding or removing a folder triggers an automatic rescan." }
                            }
                        }
                    }
                }

                // Hero Metrics Bento Row
                div { class: "grid grid-cols-1 gap-3.5 sm:grid-cols-2 lg:grid-cols-4",
                    // 1. Reclaimable Space
                    Card { size: crate::ui::card::CardSize::Sm,
                        CardHeader { class: "pb-2",
                            div { class: "flex items-center gap-2 text-xs font-medium text-muted-foreground",
                                HardDrive { class: Some("size-3.5".to_string()) }
                                "Reclaimable Space"
                            }
                        }
                        CardContent { class: "space-y-2.5",
                            div { class: "flex items-baseline gap-1.5",
                                span { class: "mono-num text-3xl font-semibold tracking-tight", "{reclaim_num}" }
                                span { class: "text-sm font-medium text-muted-foreground", "{reclaim_unit}" }
                            }
                            div { class: "flex flex-wrap items-center gap-x-3 gap-y-1 text-[11px]",
                                span { class: "flex items-center gap-1 text-emerald-300/90",
                                    ShieldCheck { class: Some("size-3".to_string()) }
                                    span { class: "mono-num", "Safe: {format_bytes(safe_bytes)}" }
                                }
                                span { class: "flex items-center gap-1 text-amber-300/90",
                                    ShieldAlert { class: Some("size-3".to_string()) }
                                    span { class: "mono-num", "Shielded: {format_bytes(shielded_bytes)}" }
                                }
                            }
                        }
                    }

                    // 2. Selected for Cleanup
                    Card { size: crate::ui::card::CardSize::Sm, class: Some("border-primary/25".to_string()),
                        CardHeader { class: "pb-2",
                            div { class: "flex items-center gap-2 text-xs font-medium text-muted-foreground",
                                Trash2 { class: Some("size-3.5".to_string()) }
                                "Selected for Cleanup"
                            }
                            CardAction {
                                Badge { variant: BadgeVariant::Secondary, size: BadgeSize::Sm, class: Some("mono-num".to_string()),
                                    "{selected_items.len()}"
                                }
                            }
                        }
                        CardContent { class: "space-y-2.5",
                            div { class: "flex items-baseline gap-1.5",
                                span { class: "mono-num text-3xl font-semibold tracking-tight", "{sel_num}" }
                                span { class: "text-sm font-medium text-muted-foreground", "{sel_unit}" }
                                span { class: "ml-auto text-[11px] text-muted-foreground", "{format_bytes(selected_bytes)}" }
                            }

                            div { class: "grid grid-cols-2 gap-0.5 rounded-md border border-border bg-background p-0.5",
                                button {
                                    r#type: "button",
                                    class: if clean_mode == CleanMode::Quarantine {
                                        "flex items-center justify-center gap-1 rounded px-2 py-1 text-[11px] font-medium bg-secondary text-foreground shadow-xs cursor-pointer"
                                    } else {
                                        "flex items-center justify-center gap-1 rounded px-2 py-1 text-[11px] font-medium text-muted-foreground hover:text-foreground cursor-pointer"
                                    },
                                    title: "Move into GameSweep vault for 1-click restore",
                                    onclick: move |_| {
                                        let mut s = s;
                                        s.clean_mode.set(CleanMode::Quarantine);
                                    },
                                    ShieldCheck { class: Some("size-3".to_string()) }
                                    "Quarantine"
                                }
                                button {
                                    r#type: "button",
                                    class: if clean_mode == CleanMode::RecycleBin {
                                        "flex items-center justify-center gap-1 rounded px-2 py-1 text-[11px] font-medium bg-secondary text-foreground shadow-xs cursor-pointer"
                                    } else {
                                        "flex items-center justify-center gap-1 rounded px-2 py-1 text-[11px] font-medium text-muted-foreground hover:text-foreground cursor-pointer"
                                    },
                                    title: "Move to the OS Recycle Bin",
                                    onclick: move |_| {
                                        let mut s = s;
                                        s.clean_mode.set(CleanMode::RecycleBin);
                                    },
                                    Trash2 { class: Some("size-3".to_string()) }
                                    "Recycle Bin"
                                }
                            }

                            Button {
                                variant: ButtonVariant::Default,
                                size: ButtonSize::Sm,
                                class: Some("w-full".to_string()),
                                disabled: selected_items.is_empty() || cleaning,
                                onclick: move |_| {
                                    let mut s = s;
                                    s.confirm_open.set(true);
                                },
                                if cleaning {
                                    LoaderCircle { class: Some("size-3.5 animate-spin".to_string()) }
                                    "Cleaning..."
                                } else {
                                    Trash2 { class: Some("size-3.5".to_string()) }
                                    "Clean Selected"
                                }
                            }
                        }
                    }

                    // 3. Save-File Shield
                    Card { size: crate::ui::card::CardSize::Sm,
                        CardHeader { class: "pb-2",
                            div { class: "flex items-center gap-2 text-xs font-medium text-muted-foreground",
                                Shield { class: Some("size-3.5 text-amber-400".to_string()) }
                                "Save-File Shield"
                            }
                            CardAction {
                                Badge { variant: BadgeVariant::Success, size: BadgeSize::Sm,
                                    ShieldCheck { class: Some("size-3".to_string()) }
                                    "Active"
                                }
                            }
                        }
                        CardContent { class: "space-y-2.5",
                            div { class: "flex items-baseline gap-2",
                                span { class: "mono-num text-3xl font-semibold tracking-tight", "{shielded_count}" }
                                span { class: "text-xs text-muted-foreground",
                                    if shielded_count == 1 { "protected folder" } else { "protected folders" }
                                }
                            }
                            div { class: "space-y-1 text-[11px] text-muted-foreground",
                                p { class: "mono-num text-amber-300/90", "Shielding {format_bytes(shielded_bytes)}" }
                                p { "Locked & unchecked until you explicitly unlock." }
                            }
                        }
                    }

                    // 4. Space Reclaimed
                    Card { size: crate::ui::card::CardSize::Sm,
                        CardHeader { class: "pb-2",
                            div { class: "flex items-center gap-2 text-xs font-medium text-muted-foreground",
                                Sparkles { class: Some("size-3.5 text-emerald-400".to_string()) }
                                "Space Reclaimed"
                            }
                            CardAction {
                                Badge { variant: BadgeVariant::Outline, size: BadgeSize::Sm, "Session" }
                            }
                        }
                        CardContent { class: "space-y-2.5",
                            div { class: "flex items-baseline gap-1.5",
                                span { class: "mono-num text-3xl font-semibold tracking-tight text-emerald-300", "{reclaimed_now_num}" }
                                span { class: "text-sm font-medium text-emerald-300/70", "{reclaimed_now_unit}" }
                            }
                            p { class: "text-[11px] text-muted-foreground", "Net live counter — updates on clean & restore" }
                        }
                    }
                }

                // Visual Storage Breakdown
                StorageBreakdown {
                    items: items.to_vec(),
                    total_reclaimable_bytes,
                    filter_category: active_filter_category.clone(),
                    selected_ids: selected_ids.clone(),
                    unlocked_ids: unlocked_ids.clone(),
                    on_toggle_select: move |id: String| {
                        let mut s = s;
                        let mut next = s.selected_ids.peek().clone();
                        if let Some(pos) = next.iter().position(|x| x == &id) {
                            next.remove(pos);
                        } else {
                            next.push(id);
                        }
                        s.selected_ids.set(next);
                    },
                    on_category_filter: move |cat: Option<crate::core::models::CleanCategory>| {
                        let mut s = s;
                        match cat {
                            Some(c) => s.candidate_tab.set(category_tab_value(&c).to_string()),
                            None => s.candidate_tab.set("all".to_string()),
                        }
                    },
                    on_reveal_candidate: move |id: String| {
                        let mut s = s;
                        s.candidate_tab.set("all".to_string());
                        let nonce = s
                            .reveal_request
                            .peek()
                            .as_ref()
                            .map(|(_, n)| n.saturating_add(1))
                            .unwrap_or(1);
                        s.reveal_request.set(Some((id, nonce)));
                    },
                }

                // Candidate List
                CandidateList {
                    items: items.to_vec(),
                    active_tab: candidate_tab.clone(),
                    on_tab_change: move |tab: String| {
                        let mut sig = s.candidate_tab;
                        sig.set(tab);
                    },
                    selected_ids: selected_ids.clone(),
                    on_selected_ids_change: move |ids: Vec<String>| {
                        let mut sig = s.selected_ids;
                        sig.set(ids);
                    },
                    unlocked_ids: unlocked_ids.clone(),
                    on_unlocked_ids_change: move |ids: Vec<String>| {
                        let mut sig = s.unlocked_ids;
                        sig.set(ids);
                    },
                    reveal_request: s.reveal_request.read().clone(),
                }

                footer { class: "flex flex-wrap items-center justify-between gap-2 pt-1 pb-2 text-[11px] text-muted-foreground",
                    span { "GameSweep · Local-first desktop cleanup · No telemetry" }
                    span {
                        if let Some(cat) = active_filter_category {
                            "Treemap view: {category_label(&cat)}"
                        } else {
                            "Treemap view: All categories"
                        }
                    }
                }
            }

            ConfirmDialog {
                open: confirm_open,
                on_open_change: move |next: bool| {
                    let mut sig = s.confirm_open;
                    sig.set(next);
                },
                items: selected_items,
                mode: clean_mode,
                busy: cleaning,
                on_confirm: move |_| {
                    let mut s = s;
                    if *s.cleaning.peek() {
                        return;
                    }
                    let current_mode = s.clean_mode.peek().clone();
                    let current_unlocked = s.unlocked_ids.peek().clone();
                    let selected_now = s.selected_ids.peek().clone();
                    let targets_items: Vec<CandidateItem> = s
                        .scan_summary
                        .peek()
                        .as_ref()
                        .map(|sum| {
                            sum.items
                                .iter()
                                .filter(|it| {
                                    selected_now.iter().any(|id| id == &it.id)
                                        && !is_item_locked(it, &current_unlocked)
                                })
                                .cloned()
                                .collect()
                        })
                        .unwrap_or_default();

                    if targets_items.is_empty() {
                        s.confirm_open.set(false);
                        return;
                    }

                    s.cleaning.set(true);
                    spawn(async move {
                        let mut s = s;
                        let req_items: Vec<CleanTargetInput> = targets_items
                            .iter()
                            .map(|it| CleanTargetInput {
                                id: it.id.clone(),
                                name: it.name.clone(),
                                path: it.path.clone(),
                                launcher: it.launcher.clone(),
                                category: it.category.clone(),
                                size_bytes: it.size_bytes,
                                allow_save_override: candidate_has_save_files(it)
                                    && current_unlocked.iter().any(|u| u == &it.id),
                            })
                            .collect();
                        let req = CleanRequest {
                            items: req_items,
                            mode: current_mode.clone(),
                        };
                        let res = clean_items_default(req).await;
                        s.cleaning.set(false);

                        match res {
                            Ok(result) => {
                                s.confirm_open.set(false);
                                let new_target = s
                                    .reclaimed_target
                                    .peek()
                                    .saturating_add(result.reclaimed_bytes);
                                s.reclaimed_target.set(new_target);
                                animate_reclaimed(s);

                                let mut next_sel = s.selected_ids.peek().clone();
                                next_sel.retain(|id| {
                                    targets_items
                                        .iter()
                                        .find(|it| &it.id == id)
                                        .map(|it| result.failures.iter().any(|f| f.path == it.path))
                                        .unwrap_or(false)
                                });
                                s.selected_ids.set(next_sel);

                                if !result.failures.is_empty() {
                                    let total_attempted =
                                        result.cleaned_count + result.failures.len();
                                    s.status_notice.set(Some(StatusNotice {
                                        variant: if result.cleaned_count > 0 {
                                            AlertVariant::Warning
                                        } else {
                                            AlertVariant::Destructive
                                        },
                                        title: format!(
                                            "Cleaned {} of {} items ({} failed)",
                                            result.cleaned_count,
                                            total_attempted,
                                            result.failures.len()
                                        ),
                                        message: format!(
                                            "Reclaimed {}. First error on \"{}\": {}",
                                            format_bytes(result.reclaimed_bytes),
                                            result.failures[0].name,
                                            result.failures[0].error
                                        ),
                                        open_vault_action: current_mode == CleanMode::Quarantine
                                            && !result.quarantined_items.is_empty(),
                                    }));
                                } else {
                                    s.status_notice.set(Some(StatusNotice {
                                        variant: AlertVariant::Success,
                                        title: format!(
                                            "Cleaned {} items · {} reclaimed",
                                            result.cleaned_count,
                                            format_bytes(result.reclaimed_bytes)
                                        ),
                                        message: match current_mode {
                                            CleanMode::Quarantine => format!(
                                                "Moved {} items into Quarantine Vault. Use 1-click restore below until you purge.",
                                                result.quarantined_items.len()
                                            ),
                                            CleanMode::RecycleBin => format!(
                                                "Moved {} items to the OS Recycle Bin.",
                                                result.cleaned_count
                                            ),
                                        },
                                        open_vault_action: current_mode == CleanMode::Quarantine
                                            && !result.quarantined_items.is_empty(),
                                    }));
                                }

                                refresh_quarantine_only(s).await;
                                trigger_rescan(s);
                            }
                            Err(err) => {
                                s.status_notice.set(Some(StatusNotice {
                                    variant: AlertVariant::Destructive,
                                    title: "Cleanup failed".to_string(),
                                    message: err,
                                    open_vault_action: false,
                                }));
                            }
                        }
                    });
                },
            }

            QuarantineSheet {
                open: quarantine_open,
                on_open_change: move |next: bool| {
                    let mut s = s;
                    s.quarantine_open.set(next);
                    if next {
                        spawn(refresh_quarantine_only(s));
                    }
                },
                status: quarantine_status,
                loading: quarantine_loading,
                busy_entry_id: quarantine_busy_id,
                busy_kind: quarantine_busy_kind,
                on_restore: move |id: String| {
                    spawn(handle_restore(id, s));
                },
                on_purge: move |id: String| {
                    spawn(handle_purge(id, s));
                },
            }

            OnboardingDialog {
                open: onboarding_open(),
                on_close: move |_| {
                    mark_onboarding_completed();
                    onboarding_open.set(false);
                },
            }
        }
    }
}
