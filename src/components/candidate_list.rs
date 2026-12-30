use crate::core::models::CandidateItem;
use crate::format::{
    candidate_has_save_files, category_badge_class, category_for_tab, category_short_label,
    format_bytes, is_item_locked, item_age_label, launcher_label,
};
use crate::ui::alert::{Alert, AlertDescription, AlertTitle, AlertVariant};
use crate::ui::badge::{Badge, BadgeSize, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::card::{Card, CardAction, CardContent, CardDescription, CardHeader, CardTitle};
use crate::ui::checkbox::Checkbox;
use crate::ui::empty::{Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle};
use crate::ui::input::Input;
use crate::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow, TableWrapper};
use crate::ui::tabs::{Tabs, TabsList, TabsTrigger};
use dioxus::document;
use dioxus::prelude::*;
use icons::{
    ArrowDownWideNarrow, ChevronDown, ChevronRight, Lock, LockOpen, Search, SearchX,
    ShieldAlert, ShieldCheck,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SortMode {
    Size,
    Name,
    Age,
}

impl SortMode {
    fn next(self) -> Self {
        match self {
            SortMode::Size => SortMode::Name,
            SortMode::Name => SortMode::Age,
            SortMode::Age => SortMode::Size,
        }
    }

    fn label(self) -> &'static str {
        match self {
            SortMode::Size => "Size",
            SortMode::Name => "Name",
            SortMode::Age => "Age",
        }
    }
}

fn matches_tab(item: &CandidateItem, tab: &str) -> bool {
    category_for_tab(tab)
        .map(|cat| item.category == cat)
        .unwrap_or(true)
}

fn matches_search(item: &CandidateItem, query: &str) -> bool {
    if query.trim().is_empty() {
        return true;
    }
    let q = query.trim().to_lowercase();
    item.name.to_lowercase().contains(&q)
        || item.path.to_lowercase().contains(&q)
        || item.reason.to_lowercase().contains(&q)
        || item
            .app_id
            .as_deref()
            .map(|id| id.to_lowercase().contains(&q))
            .unwrap_or(false)
}

fn sort_candidates(list: &mut [CandidateItem], mode: SortMode) {
    match mode {
        SortMode::Size => list.sort_by(|a, b| {
            b.size_bytes
                .cmp(&a.size_bytes)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        }),
        SortMode::Name => list.sort_by_key(|a| a.name.to_lowercase()),
        SortMode::Age => list.sort_by(|a, b| {
            a.last_modified_epoch_ms
                .unwrap_or(u64::MAX)
                .cmp(&b.last_modified_epoch_ms.unwrap_or(u64::MAX))
                .then_with(|| b.size_bytes.cmp(&a.size_bytes))
        }),
    }
}

const TAB_DEFS: [(&str, &str); 6] = [
    ("all", "All"),
    ("games", "Orphaned Games"),
    ("mods", "Leftover Mods"),
    ("shaders", "Shader Caches"),
    ("compatdata", "Compatdata"),
    ("redist", "Redistributables"),
];

#[component]
pub fn CandidateList(
    items: Vec<CandidateItem>,
    active_tab: String,
    on_tab_change: EventHandler<String>,
    selected_ids: Vec<String>,
    on_selected_ids_change: EventHandler<Vec<String>>,
    unlocked_ids: Vec<String>,
    on_unlocked_ids_change: EventHandler<Vec<String>>,
    reveal_request: Option<(String, u64)>,
) -> Element {
    let mut search = use_signal(String::new);
    let mut sort_mode = use_signal(|| SortMode::Size);
    let mut expanded_ids = use_signal(Vec::<String>::new);
    let mut highlighted_id = use_signal(|| None::<String>);
    let mut last_reveal_nonce = use_signal(|| 0u64);
    let mut focused_index = use_signal(|| None::<usize>);

    if let Some((ref id, nonce)) = reveal_request {
        if nonce != *last_reveal_nonce.peek() {
            last_reveal_nonce.set(nonce);
            let mut expanded = expanded_ids.peek().clone();
            if !expanded.iter().any(|e| e == id) {
                expanded.push(id.clone());
            }
            expanded_ids.set(expanded);
            highlighted_id.set(Some(id.clone()));
            search.set(String::new());
            let target_id = id.clone();
            spawn(async move {
                tokio::task::yield_now().await;
                let dom_id = format!("candidate-{target_id}");
                let js_id = serde_json::to_string(&dom_id).unwrap_or_default();
                document::eval(&format!(
                    "document.getElementById({js_id})?.scrollIntoView({{ behavior: 'smooth', block: 'center' }});"
                ));
            });
        }
    }

    let query = search.read().clone();
    let current_sort = *sort_mode.read();

    let mut filtered: Vec<CandidateItem> = items
        .iter()
        .filter(|item| matches_tab(item, &active_tab) && matches_search(item, &query))
        .cloned()
        .collect();
    sort_candidates(&mut filtered, current_sort);

    let safe_filtered_ids: Vec<String> = filtered
        .iter()
        .filter(|item| !is_item_locked(item, &unlocked_ids))
        .map(|item| item.id.clone())
        .collect();

    let tab_counts = |tab: &str| -> usize { items.iter().filter(|i| matches_tab(i, tab)).count() };

    let select_all_safe = {
        let safe_ids = safe_filtered_ids.clone();
        let current_selected = selected_ids.clone();
        let all_items = items.clone();
        let unlocked = unlocked_ids.clone();
        move |_| {
            let mut next: Vec<String> = current_selected
                .iter()
                .filter(|id| {
                    all_items
                        .iter()
                        .any(|it| &it.id == *id && !is_item_locked(it, &unlocked))
                })
                .cloned()
                .collect();
            for id in &safe_ids {
                if !next.iter().any(|existing| existing == id) {
                    next.push(id.clone());
                }
            }
            on_selected_ids_change.call(next);
        }
    };

    let has_active_search = !query.trim().is_empty();

    rsx! {
        Card {
            CardHeader { class: "pb-3",
                CardTitle { class: "text-sm", "Cleanup Candidates" }
                CardDescription { class: "col-span-2 text-xs",
                    "Locked save-shield folders are never auto-selected. Expand a row to inspect why it matched."
                }
                CardAction {
                    Badge { variant: BadgeVariant::Outline, size: BadgeSize::Sm, class: Some("mono-num".to_string()),
                        "{selected_ids.len()} selected"
                    }
                }
            }
            CardContent { class: "space-y-3",
                Tabs {
                    value: Some(active_tab.clone()),
                    on_value_change: move |val: String| on_tab_change.call(val),
                    class: "gap-3",
                    div { class: "flex flex-wrap items-center justify-between gap-2",
                        TabsList { class: "h-auto w-fit flex-wrap gap-0.5",
                            for (tab_val, tab_label) in TAB_DEFS.iter() {
                                TabsTrigger {
                                    key: "{tab_val}",
                                    value: tab_val.to_string(),
                                    class: "px-2.5 text-xs",
                                    span { "{tab_label}" }
                                    Badge {
                                        variant: BadgeVariant::Secondary,
                                        size: BadgeSize::Sm,
                                        class: Some("mono-num".to_string()),
                                        "{tab_counts(tab_val)}"
                                    }
                                }
                            }
                        }

                        div { class: "flex flex-wrap items-center gap-2",
                            Button {
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Sm,
                                disabled: safe_filtered_ids.is_empty(),
                                title: Some("Selects only unlocked, non-save-shield items in the current filter".to_string()),
                                onclick: select_all_safe,
                                ShieldCheck { class: Some("size-3.5".to_string()) }
                                "Select All Safe"
                            }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                disabled: selected_ids.is_empty(),
                                onclick: move |_| on_selected_ids_change.call(Vec::new()),
                                "Clear"
                            }
                        }
                    }

                    div { class: "flex flex-wrap items-center justify-between gap-2",
                        div { class: "relative min-w-[220px] flex-1 max-w-md",
                            div { class: "pointer-events-none absolute inset-y-0 left-0 flex items-center pl-3 text-muted-foreground",
                                Search { class: Some("size-3.5".to_string()) }
                            }
                            Input {
                                placeholder: Some("Filter by name, path, or reason...".to_string()),
                                value: Some(query.clone()),
                                class: Some("h-8 pl-8 text-xs".to_string()),
                                oninput: move |event: FormEvent| search.set(event.value()),
                            }
                        }
                        div { class: "flex items-center gap-3",
                            span { class: "mono-num text-xs text-muted-foreground",
                                "Showing {filtered.len()} of {items.len()}"
                            }
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                title: Some("Cycle sort order".to_string()),
                                onclick: move |_| sort_mode.set(current_sort.next()),
                                ArrowDownWideNarrow { class: Some("size-3.5".to_string()) }
                                "Sort: {current_sort.label()}"
                            }
                        }
                    }
                }

                if filtered.is_empty() {
                    div { class: "rounded-lg border border-border/70 bg-background/30",
                        Empty { class: "min-h-[200px] py-8",
                            EmptyHeader {
                                EmptyMedia { variant: crate::ui::empty::EmptyMediaVariant::Muted,
                                    SearchX { class: Some("size-5".to_string()) }
                                }
                                EmptyTitle { class: "text-sm", "No matching candidates" }
                                EmptyDescription { class: "text-xs",
                                    if has_active_search {
                                        "Try a different search term or switch to another category tab."
                                    } else {
                                        "No leftover candidates were found in this category."
                                    }
                                }
                            }
                        }
                    }
                } else {
                    {
                        let nav_items = filtered.clone();
                        let nav_selected = selected_ids.clone();
                        let nav_unlocked = unlocked_ids.clone();
                        rsx! {
                            div {
                                tabindex: 0,
                                class: "outline-none focus-visible:ring-2 focus-visible:ring-ring/50 rounded-lg",
                                onkeydown: move |event: KeyboardEvent| {
                                    if nav_items.is_empty() {
                                        return;
                                    }
                                    match event.key() {
                                        Key::ArrowDown => {
                                            event.prevent_default();
                                            let next = (*focused_index.peek())
                                                .map(|i| (i + 1).min(nav_items.len() - 1))
                                                .unwrap_or(0);
                                            focused_index.set(Some(next));
                                            let dom_id = format!("candidate-{}", nav_items[next].id);
                                            let js_id = serde_json::to_string(&dom_id).unwrap_or_default();
                                            document::eval(&format!(
                                                "document.getElementById({js_id})?.scrollIntoView({{ behavior: 'smooth', block: 'nearest' }});"
                                            ));
                                        }
                                        Key::ArrowUp => {
                                            event.prevent_default();
                                            let next = (*focused_index.peek())
                                                .map(|i| i.saturating_sub(1))
                                                .unwrap_or(0);
                                            focused_index.set(Some(next));
                                            let dom_id = format!("candidate-{}", nav_items[next].id);
                                            let js_id = serde_json::to_string(&dom_id).unwrap_or_default();
                                            document::eval(&format!(
                                                "document.getElementById({js_id})?.scrollIntoView({{ behavior: 'smooth', block: 'nearest' }});"
                                            ));
                                        }
                                        Key::Character(ref ch) if ch == " " => {
                                            if let Some(idx) = *focused_index.peek() {
                                                if let Some(item) = nav_items.get(idx) {
                                                    event.prevent_default();
                                                    if !is_item_locked(item, &nav_unlocked) {
                                                        let mut next = nav_selected.clone();
                                                        if let Some(pos) = next.iter().position(|s| s == &item.id) {
                                                            next.remove(pos);
                                                        } else {
                                                            next.push(item.id.clone());
                                                        }
                                                        on_selected_ids_change.call(next);
                                                    }
                                                }
                                            }
                                        }
                                        Key::Enter => {
                                            if let Some(idx) = *focused_index.peek() {
                                                if let Some(item) = nav_items.get(idx) {
                                                    event.prevent_default();
                                                    let mut next = expanded_ids.peek().clone();
                                                    if let Some(pos) = next.iter().position(|e| e == &item.id) {
                                                        next.remove(pos);
                                                    } else {
                                                        next.push(item.id.clone());
                                                    }
                                                    expanded_ids.set(next);
                                                }
                                            }
                                        }
                                        _ => {}
                                    }
                                },
                                TableWrapper { class: "max-h-[440px] overflow-auto",
                                    Table {
                                        TableHeader { class: "sticky top-0 z-10 [&_th]:bg-card [&_tr]:bg-card",
                                            TableRow {
                                                TableHead { class: "w-10" }
                                                TableHead { "Candidate" }
                                                TableHead { "Category" }
                                                TableHead { "Launcher" }
                                                TableHead { class: "text-right", "Size" }
                                                TableHead { "Modified" }
                                                TableHead { class: "text-right", "Save Shield" }
                                            }
                                        }
                                        TableBody {
                                            for (row_idx, item) in filtered.iter().enumerate() {
                                                {
                                                    let id = item.id.clone();
                                                    let locked = is_item_locked(item, &unlocked_ids);
                                                    let has_saves = candidate_has_save_files(item);
                                                    let is_unlocked = unlocked_ids.iter().any(|u| u == &id);
                                                    let is_selected = !locked && selected_ids.iter().any(|s| s == &id);
                                                    let is_expanded = expanded_ids.read().iter().any(|e| e == &id);
                                                    let is_highlighted = highlighted_id.read().as_deref() == Some(id.as_str());
                                                    let is_kb_focused = *focused_index.read() == Some(row_idx);

                                        let chevron_id = id.clone();
                                        let checkbox_id = id.clone();
                                        let row_unlock_id = id.clone();
                                        let detail_unlock_id = id.clone();

                                        let current_selected_for_check = selected_ids.clone();
                                        let current_selected_for_unlock = selected_ids.clone();
                                        let current_unlocked_for_unlock = unlocked_ids.clone();
                                        let detail_selected_snapshot = selected_ids.clone();
                                        let detail_unlocked_snapshot = unlocked_ids.clone();

                                        let main_row_class = if is_kb_focused {
                                            "ring-1 ring-inset ring-primary/60 bg-accent/35"
                                        } else if is_highlighted {
                                            "bg-amber-500/10 hover:bg-amber-500/15"
                                        } else if locked {
                                            "bg-amber-500/[0.03]"
                                        } else {
                                            ""
                                        };

                                        let row_id_dom = format!("candidate-{id}");

                                        rsx! {
                                            TableRow {
                                                key: "{id}",
                                                selected: is_selected,
                                                class: "{main_row_class}",
                                                TableCell { class: "w-10 pr-0",
                                                    Checkbox {
                                                        checked: is_selected,
                                                        disabled: locked,
                                                        aria_label: Some(format!("Select {}", item.name)),
                                                        on_checked_change: move |_| {
                                                            if locked {
                                                                return;
                                                            }
                                                            let mut next = current_selected_for_check.clone();
                                                            if let Some(pos) = next.iter().position(|s| s == &checkbox_id) {
                                                                next.remove(pos);
                                                            } else {
                                                                next.push(checkbox_id.clone());
                                                            }
                                                            on_selected_ids_change.call(next);
                                                        },
                                                    }
                                                }
                                                TableCell { class: "max-w-[380px]",
                                                    div { class: "flex items-center gap-1.5 min-w-0", id: "{row_id_dom}",
                                                        Button {
                                                            variant: ButtonVariant::Ghost,
                                                            size: ButtonSize::IconXs,
                                                            class: Some("size-6 shrink-0 text-muted-foreground".to_string()),
                                                            aria_label: Some("Toggle details".to_string()),
                                                            onclick: move |_| {
                                                                let mut next = expanded_ids.peek().clone();
                                                                if let Some(pos) = next.iter().position(|e| e == &chevron_id) {
                                                                    next.remove(pos);
                                                                } else {
                                                                    next.push(chevron_id.clone());
                                                                }
                                                                expanded_ids.set(next);
                                                            },
                                                            if is_expanded {
                                                                ChevronDown { class: Some("size-3.5".to_string()) }
                                                            } else {
                                                                ChevronRight { class: Some("size-3.5".to_string()) }
                                                            }
                                                        }
                                                        div { class: "flex min-w-0 flex-col gap-1",
                                                            div { class: "flex flex-wrap items-center gap-2",
                                                                span { class: "truncate text-xs font-medium text-foreground", title: "{item.name}", "{item.name}" }
                                                                if has_saves {
                                                                    Badge { variant: BadgeVariant::Warning, size: BadgeSize::Sm,
                                                                        ShieldAlert { class: Some("size-3".to_string()) }
                                                                        "Contains Save Files"
                                                                    }
                                                                }
                                                            }
                                                            span { class: "truncate text-[11px] text-muted-foreground", title: "{item.reason}", "{item.reason}" }
                                                        }
                                                    }
                                                }
                                                TableCell {
                                                    Badge { variant: BadgeVariant::Outline, size: BadgeSize::Sm, class: Some(category_badge_class(&item.category).to_string()),
                                                        "{category_short_label(&item.category)}"
                                                    }
                                                }
                                                TableCell { class: "text-xs text-muted-foreground", "{launcher_label(&item.launcher)}" }
                                                TableCell { class: "mono-num text-right text-xs font-semibold", "{format_bytes(item.size_bytes)}" }
                                                TableCell { class: "text-xs text-muted-foreground whitespace-nowrap", "{item_age_label(item.last_modified_epoch_ms)}" }
                                                TableCell { class: "text-right",
                                                    if has_saves {
                                                        Button {
                                                            variant: if is_unlocked { ButtonVariant::Outline } else { ButtonVariant::Ghost },
                                                            size: ButtonSize::Sm,
                                                            class: Some(
                                                                if is_unlocked {
                                                                    "h-7 gap-1.5 border-amber-500/40 text-xs text-amber-300 hover:bg-amber-500/10"
                                                                } else {
                                                                    "h-7 gap-1.5 text-xs text-amber-200/80 hover:text-amber-200"
                                                                }
                                                                .to_string(),
                                                            ),
                                                            title: Some(
                                                                if is_unlocked {
                                                                    "Re-lock Save-File Shield for this folder"
                                                                } else {
                                                                    "Explicitly unlock this save-shielded folder"
                                                                }
                                                                .to_string(),
                                                            ),
                                                            onclick: move |_| {
                                                                let mut next_unlocked = current_unlocked_for_unlock.clone();
                                                                if let Some(pos) = next_unlocked.iter().position(|u| u == &row_unlock_id) {
                                                                    next_unlocked.remove(pos);
                                                                    let mut next_sel = current_selected_for_unlock.clone();
                                                                    next_sel.retain(|s| s != &row_unlock_id);
                                                                    if next_sel.len() != current_selected_for_unlock.len() {
                                                                        on_selected_ids_change.call(next_sel);
                                                                    }
                                                                } else {
                                                                    next_unlocked.push(row_unlock_id.clone());
                                                                }
                                                                on_unlocked_ids_change.call(next_unlocked);
                                                            },
                                                            if is_unlocked {
                                                                LockOpen { class: Some("size-3".to_string()) }
                                                                "Re-lock"
                                                            } else {
                                                                Lock { class: Some("size-3".to_string()) }
                                                                "Unlock"
                                                            }
                                                        }
                                                    } else {
                                                        Badge { variant: BadgeVariant::Muted, size: BadgeSize::Sm, "Safe" }
                                                    }
                                                }
                                            }
                                            if is_expanded {
                                                TableRow { class: "bg-muted/20 hover:bg-muted/20",
                                                    TableCell { colspan: Some(7), class: "px-4 py-3",
                                                        div { class: "space-y-3",
                                                            div { class: "grid grid-cols-1 gap-3 text-xs md:grid-cols-3",
                                                                div { class: "md:col-span-3",
                                                                    div { class: "text-[11px] font-medium uppercase tracking-wider text-muted-foreground", "Full Path" }
                                                                    div { class: "mono-num mt-0.5 break-all text-foreground", "{item.path}" }
                                                                }
                                                                div { class: "md:col-span-2",
                                                                    div { class: "text-[11px] font-medium uppercase tracking-wider text-muted-foreground", "Detection Reason" }
                                                                    div { class: "mt-0.5 text-foreground/90", "{item.reason}" }
                                                                }
                                                                div { class: "flex flex-wrap gap-x-6 gap-y-1 text-xs text-muted-foreground",
                                                                    if let Some(app_id) = &item.app_id {
                                                                        span { "App ID: " span { class: "mono-num text-foreground", "{app_id}" } }
                                                                    }
                                                                    span { "Items: " span { class: "mono-num text-foreground", "{item.file_count} items" } }
                                                                    span { "Age: " span { class: "text-foreground", "{item_age_label(item.last_modified_epoch_ms)}" } }
                                                                }
                                                            }
                                                            if has_saves {
                                                                Alert { variant: AlertVariant::Warning, class: "py-2.5",
                                                                    ShieldAlert { class: Some("size-4 text-amber-400".to_string()) }
                                                                    AlertTitle { class: "text-xs text-warning-dark", "Save-File Shield Details" }
                                                                    AlertDescription { class: "space-y-2 text-xs text-warning-dark/90",
                                                                        if item.save_shield.reasons.is_empty() {
                                                                            p { "Save-game signatures were detected inside this folder." }
                                                                        } else {
                                                                            ul { class: "list-inside list-disc space-y-0.5",
                                                                                for reason in item.save_shield.reasons.iter() {
                                                                                    li { key: "{reason}", "{reason}" }
                                                                                }
                                                                            }
                                                                        }
                                                                        if !item.save_shield.matched_files.is_empty() {
                                                                            div { class: "flex flex-wrap items-center gap-1.5 pt-1",
                                                                                span { class: "text-[11px] font-medium opacity-80", "Matched files:" }
                                                                                for file in item.save_shield.matched_files.iter().take(10) {
                                                                                    span { key: "{file}", class: "mono-num rounded border border-warning/20 bg-background/50 px-1.5 py-0.5 text-[10px]", "{file}" }
                                                                                }
                                                                                if item.save_shield.matched_files.len() > 10 {
                                                                                    span { class: "text-[10px] opacity-80", "+{item.save_shield.matched_files.len() - 10} more" }
                                                                                }
                                                                            }
                                                                        }
                                                                        div { class: "pt-1",
                                                                            Button {
                                                                                variant: if is_unlocked { ButtonVariant::Outline } else { ButtonVariant::Warning },
                                                                                size: ButtonSize::Sm,
                                                                                onclick: move |_| {
                                                                                    let mut next_unlocked = detail_unlocked_snapshot.clone();
                                                                                    if let Some(pos) = next_unlocked.iter().position(|u| u == &detail_unlock_id) {
                                                                                        next_unlocked.remove(pos);
                                                                                        let mut next_sel = detail_selected_snapshot.clone();
                                                                                        next_sel.retain(|s| s != &detail_unlock_id);
                                                                                        on_selected_ids_change.call(next_sel);
                                                                                    } else {
                                                                                        next_unlocked.push(detail_unlock_id.clone());
                                                                                    }
                                                                                    on_unlocked_ids_change.call(next_unlocked);
                                                                                },
                                                                                if is_unlocked {
                                                                                    Lock { class: Some("size-3".to_string()) }
                                                                                    "Re-lock Save-File Shield"
                                                                                } else {
                                                                                    LockOpen { class: Some("size-3".to_string()) }
                                                                                    "Unlock Save-File Shield"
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
                            }
                        }
                    }
                            }
                        }
                    }
                }

                div { class: "flex flex-wrap items-center justify-between gap-2 text-[11px] text-muted-foreground",
                    div { class: "flex flex-wrap items-center gap-3",
                        for (tab_val, tab_label) in TAB_DEFS.iter().skip(1) {
                            span { key: "{tab_val}", "{tab_label}: {tab_counts(tab_val)}" }
                        }
                    }
                    div { class: "flex flex-wrap items-center gap-3",
                        span { class: "text-muted-foreground/80", "↑/↓ Navigate · Space Select · Enter Details" }
                        span { class: "mono-num",
                            "Unlocked safe in view: {safe_filtered_ids.len()}"
                        }
                    }
                }
            }
        }
    }
}
