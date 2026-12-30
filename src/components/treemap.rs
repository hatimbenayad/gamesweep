use crate::core::models::{CandidateItem, CleanCategory};
use crate::format::{
    category_accent_hex, category_badge_class, category_label, category_progress_class,
    category_short_label, category_tile_class, compute_squarified_treemap, format_bytes,
    is_item_locked, launcher_label, TreemapInput,
};
use crate::ui::badge::{Badge, BadgeSize, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::progress::Progress;
use dioxus::prelude::*;
use icons::{Filter, Info, Layers, Lock, SearchX, ShieldAlert, X};
use tw_merge::tw_merge;

const CATEGORIES: [CleanCategory; 5] = [
    CleanCategory::OrphanedGameFolder,
    CleanCategory::LeftoverMod,
    CleanCategory::DeadShaderCache,
    CleanCategory::OrphanedCompatdata,
    CleanCategory::Redistributable,
];

#[component]
pub fn StorageBreakdown(
    items: Vec<CandidateItem>,
    total_reclaimable_bytes: u64,
    filter_category: Option<CleanCategory>,
    selected_ids: Vec<String>,
    unlocked_ids: Vec<String>,
    on_toggle_select: EventHandler<String>,
    on_category_filter: EventHandler<Option<CleanCategory>>,
    on_reveal_candidate: EventHandler<String>,
) -> Element {
    let mut hovered_id = use_signal(|| None::<String>);
    let mut focused_id = use_signal(|| None::<String>);
    let mut hint = use_signal(|| None::<String>);

    let filtered_items: Vec<&CandidateItem> = items
        .iter()
        .filter(|item| {
            filter_category
                .as_ref()
                .map(|cat| item.category == *cat)
                .unwrap_or(true)
        })
        .collect();

    let treemap_inputs: Vec<TreemapInput> = filtered_items
        .iter()
        .map(|item| TreemapInput {
            id: item.id.clone(),
            label: item.name.clone(),
            bytes: item.size_bytes,
            category: item.category.clone(),
            has_save_files: crate::format::candidate_has_save_files(item),
            launcher: item.launcher.clone(),
        })
        .collect();

    let rects = compute_squarified_treemap(&treemap_inputs, 900.0, 300.0);

    let all_bytes: u64 = items.iter().map(|i| i.size_bytes).sum();
    let denom = all_bytes.max(1) as f64;

    let active_detail_id = hovered_id.read().clone().or_else(|| focused_id.read().clone());
    let detail_item = active_detail_id
        .as_ref()
        .and_then(|id| items.iter().find(|i| &i.id == id))
        .cloned();

    let filter_label = filter_category
        .as_ref()
        .map(category_label)
        .unwrap_or("All Categories");

    rsx! {
        Card {
            CardHeader { class: "pb-3",
                div { class: "flex flex-wrap items-center gap-2.5",
                    CardTitle { class: "flex items-center gap-2 text-sm",
                        Layers { class: Some("size-4 text-muted-foreground".to_string()) }
                        "Visual Storage Breakdown"
                    }
                    Badge { variant: BadgeVariant::Outline, size: BadgeSize::Sm,
                        Filter { class: Some("size-3".to_string()) }
                        "{filter_label}"
                    }
                    if filter_category.is_some() {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconXs,
                            title: Some("Clear treemap filter".to_string()),
                            onclick: move |_| on_category_filter.call(None),
                            X { class: Some("size-3".to_string()) }
                        }
                    }
                    if let Some(h) = &detail_item {
                        div { class: "flex max-w-[320px] items-center gap-1.5 rounded-full border border-border bg-background/80 px-2.5 py-0.5 text-xs",
                            span {
                                class: "size-2 shrink-0 rounded-full",
                                style: format!("background-color: {};", category_accent_hex(&h.category)),
                            }
                            span { class: "truncate font-medium", title: "{h.name}", "{h.name}" }
                            span { class: "mono-num shrink-0 text-muted-foreground", "{format_bytes(h.size_bytes)}" }
                        }
                    }
                }
                CardDescription { class: "col-span-2 text-xs",
                    "Treemap tiles scale with reclaimable bytes. Save-shielded tiles never unlock from here."
                }
                CardAction {
                    Badge { variant: BadgeVariant::Success, size: BadgeSize::Default, class: Some("mono-num".to_string()),
                        "Total Reclaimable: {format_bytes(total_reclaimable_bytes)}"
                    }
                }
            }
            CardContent {
                div { class: "grid grid-cols-1 gap-4 lg:grid-cols-3",
                    // Left: treemap canvas + footer status bar
                    div { class: "lg:col-span-2 flex flex-col",
                        div { class: "relative w-full h-[300px] rounded-lg border border-border bg-background/70 overflow-hidden",
                            if rects.is_empty() {
                                div { class: "flex h-full w-full flex-col items-center justify-center gap-2 text-muted-foreground",
                                    SearchX { class: Some("size-7 opacity-60".to_string()) }
                                    p { class: "text-sm", "No candidates in this view" }
                                }
                            } else {
                                for rect in &rects {
                                    {
                                        let x = rect.x_pct;
                                        let y = rect.y_pct;
                                        let w = rect.w_pct;
                                        let h = rect.h_pct;
                                        let id = rect.id.clone();
                                        let name = rect.label.clone();
                                        let locked = items
                                            .iter()
                                            .find(|i| i.id == id)
                                            .map(|it| is_item_locked(it, &unlocked_ids))
                                            .unwrap_or(false);
                                        let is_selected = !locked && selected_ids.iter().any(|sid| sid == &id);
                                        let is_focused = focused_id.read().as_deref() == Some(id.as_str());
                                        let show_label = w > 10.0 && h > 14.0;
                                        let show_shield = rect.has_save_files && w > 5.0 && h > 8.0;
                                        let show_sub = w > 17.0 && h > 30.0;
                                        let tooltip = format!(
                                            "{} · {} · {} · {}",
                                            rect.label,
                                            format_bytes(rect.bytes),
                                            category_label(&rect.category),
                                            launcher_label(&rect.launcher)
                                        );
                                        let ring_class = if is_selected {
                                            "ring-2 ring-primary rounded-[6px] relative z-10"
                                        } else if is_focused {
                                            "ring-2 ring-amber-400 rounded-[6px] relative z-10"
                                        } else {
                                            ""
                                        };
                                        let inner_classes = tw_merge!(
                                            "flex h-full w-full flex-col overflow-hidden rounded-[5px] border transition-colors",
                                            category_tile_class(&rect.category),
                                            if w < 8.0 || h < 12.0 { "p-1" } else { "p-2.5 justify-between" },
                                            ring_class
                                        );
                                        let outer_classes = tw_merge!(
                                            "absolute cursor-pointer p-[2px] text-left outline-none transition-all focus-visible:z-20",
                                            if is_selected || is_focused { "z-10" } else { "z-0" }
                                        );
                                        let click_id = id.clone();
                                        let click_name = name.clone();
                                        let hover_enter_id = id.clone();
                                        let hover_leave_id = id.clone();

                                        rsx! {
                                            button {
                                                key: "{id}",
                                                r#type: "button",
                                                title: "{tooltip}",
                                                "aria-label": "{tooltip}",
                                                class: "{outer_classes}",
                                                style: "left: {x:.3}%; top: {y:.3}%; width: {w:.3}%; height: {h:.3}%;",
                                                onmouseenter: move |_| hovered_id.set(Some(hover_enter_id.clone())),
                                                onmouseleave: move |_| {
                                                    if hovered_id.read().as_deref() == Some(hover_leave_id.as_str()) {
                                                        hovered_id.set(None);
                                                    }
                                                },
                                                onclick: move |_| {
                                                    focused_id.set(Some(click_id.clone()));
                                                    if locked {
                                                        hint.set(Some(format!(
                                                            "\"{click_name}\" is protected by Save-File Shield. It was NOT selected — unlock it explicitly in the candidate list below if you are sure."
                                                        )));
                                                        on_reveal_candidate.call(click_id.clone());
                                                    } else {
                                                        hint.set(None);
                                                        on_toggle_select.call(click_id.clone());
                                                    }
                                                },
                                                div { class: "{inner_classes}",
                                                    if show_shield || is_selected {
                                                        div { class: "flex items-center justify-end gap-1",
                                                            if is_selected && (w > 12.0 || h > 20.0) {
                                                                span { class: "mr-auto rounded bg-primary/90 px-1.5 py-0.5 text-[9px] font-semibold uppercase tracking-wide text-primary-foreground",
                                                                    "Selected"
                                                                }
                                                            }
                                                            if show_shield {
                                                                div {
                                                                    class: "ml-auto flex items-center gap-1 rounded border border-amber-500/40 bg-amber-500/25 px-1 py-0.5 text-amber-200",
                                                                    title: "Contains Save Files",
                                                                    if w > 22.0 && h > 16.0 {
                                                                        span { class: "text-[9px] font-medium leading-none", "Contains Save Files" }
                                                                    }
                                                                    Lock { class: Some("size-2.5 text-amber-300".to_string()) }
                                                                    ShieldAlert { class: Some("size-3 text-amber-300".to_string()) }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    if show_label {
                                                        div { class: "min-w-0",
                                                            div { class: "truncate text-xs font-semibold leading-tight drop-shadow-sm", "{rect.label}" }
                                                            div { class: "mono-num mt-0.5 truncate text-[11px] opacity-85", "{format_bytes(rect.bytes)}" }
                                                            if show_sub {
                                                                div { class: "mt-0.5 truncate text-[10px] opacity-65", "{category_short_label(&rect.category)}" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // Footer status bar
                        div { class: "mt-2.5 flex min-h-[60px] flex-col justify-center gap-1.5 rounded-lg border border-border/70 bg-background/50 px-3 py-2 text-xs",
                            if let Some(hint_text) = hint.read().as_ref() {
                                div { class: "flex items-start gap-2 text-amber-200/90",
                                    ShieldAlert { class: Some("mt-0.5 size-3.5 shrink-0 text-amber-400".to_string()) }
                                    span { class: "flex-1 leading-snug", "{hint_text}" }
                                    Button {
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::IconXs,
                                        class: Some("size-5 text-amber-200/70".to_string()),
                                        aria_label: Some("Dismiss hint".to_string()),
                                        onclick: move |_| hint.set(None),
                                        X { class: Some("size-3".to_string()) }
                                    }
                                }
                            }
                            if let Some(item) = &detail_item {
                                div { class: "flex flex-wrap items-center gap-2",
                                    span {
                                        class: "size-2 shrink-0 rounded-full",
                                        style: format!("background-color: {};", category_accent_hex(&item.category)),
                                    }
                                    span { class: "max-w-[280px] truncate font-semibold text-foreground", title: "{item.name}", "{item.name}" }
                                    Badge { variant: BadgeVariant::Outline, size: BadgeSize::Sm, "{launcher_label(&item.launcher)}" }
                                    span { class: "text-muted-foreground", "{category_short_label(&item.category)}" }
                                    span { class: "mono-num ml-auto font-semibold text-foreground", "{format_bytes(item.size_bytes)}" }
                                }
                                div { class: "mono-num truncate text-[11px] text-muted-foreground", title: "{item.path}", "{item.path}" }
                            } else if hint.read().is_none() {
                                div { class: "flex items-center gap-2 text-muted-foreground",
                                    Info { class: Some("size-3.5 shrink-0".to_string()) }
                                    span { "Hover a tile for exact path & size · Click a safe tile to toggle selection · Click a locked shield tile to inspect" }
                                }
                            }
                        }
                    }

                    // Right rail: Category breakdown cards
                    div { class: "lg:col-span-1 flex flex-col gap-2",
                        div { class: "flex items-center justify-between px-0.5",
                            span { class: "text-xs font-semibold uppercase tracking-wider text-muted-foreground", "Category Breakdown" }
                            if filter_category.is_some() {
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::IconXs,
                                    class: Some("h-6 px-2 text-[11px] text-muted-foreground".to_string()),
                                    onclick: move |_| on_category_filter.call(None),
                                    "Show All"
                                }
                            } else {
                                span { class: "text-[11px] text-muted-foreground", "Click to filter" }
                            }
                        }
                        for cat in CATEGORIES.iter() {
                            {
                                let cat_owned = cat.clone();
                                let count = items.iter().filter(|i| i.category == cat_owned).count();
                                let cat_bytes: u64 = items
                                    .iter()
                                    .filter(|i| i.category == cat_owned)
                                    .map(|i| i.size_bytes)
                                    .sum();
                                let share = if all_bytes == 0 {
                                    0.0
                                } else {
                                    (cat_bytes as f64 / denom) * 100.0
                                };
                                let share_label = format!("{share:.1}%");
                                let per_mille = ((cat_bytes as f64 / denom) * 1000.0).round() as u32;
                                let is_active = filter_category.as_ref() == Some(cat);
                                let card_class = tw_merge!(
                                    "w-full rounded-lg border p-3 text-left transition-all cursor-pointer outline-none focus-visible:ring-2 focus-visible:ring-ring/50",
                                    if is_active {
                                        "border-primary/50 bg-accent/40 shadow-xs"
                                    } else {
                                        "border-border bg-background/50 hover:bg-accent/25"
                                    }
                                );
                                let dot_hex = category_accent_hex(cat);
                                let badge_cls = category_badge_class(cat);
                                let progress_cls = Some(category_progress_class(cat).to_string());
                                let click_cat = cat.clone();

                                rsx! {
                                    button {
                                        key: "{cat_owned:?}",
                                        r#type: "button",
                                        class: "{card_class}",
                                        onclick: move |_| on_category_filter.call(if is_active { None } else { Some(click_cat.clone()) }),
                                        div { class: "flex items-center justify-between gap-2",
                                            div { class: "flex min-w-0 items-center gap-2",
                                                span { class: "size-2.5 shrink-0 rounded-full", style: "background-color: {dot_hex};" }
                                                span { class: "truncate text-xs font-medium text-foreground", "{category_label(cat)}" }
                                            }
                                            span { class: "mono-num shrink-0 text-xs text-muted-foreground", "{share_label}" }
                                        }
                                        div { class: "mt-1.5 flex items-center justify-between gap-2",
                                            span { class: "text-[11px] text-muted-foreground", "{count} items" }
                                            div { class: "flex items-center gap-1.5",
                                                if is_active {
                                                    span { class: "size-1.5 rounded-full bg-primary" }
                                                }
                                                span { class: "mono-num text-xs font-semibold text-foreground", "{format_bytes(cat_bytes)}" }
                                            }
                                        }
                                        Progress {
                                            value: Some(per_mille),
                                            max: 1000,
                                            class: Some("mt-2 h-1 bg-secondary/70".to_string()),
                                            indicator_class: progress_cls,
                                        }
                                        if is_active {
                                            div { class: "mt-1.5 text-[10px] font-medium text-muted-foreground",
                                                Badge { variant: BadgeVariant::Outline, size: BadgeSize::Sm, class: Some(badge_cls.to_string()),
                                                    "Filtering CandidateList"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
