use crate::core::models::{QuarantineEntry, QuarantineStatus};
use crate::format::{
    category_badge_class, category_short_label, format_bytes, launcher_label, quarantine_time_summary,
};
use crate::ui::badge::{Badge, BadgeSize, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::empty::{Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle};
use crate::ui::separator::Separator;
use crate::ui::sheet::{Sheet, SheetDescription, SheetHeader, SheetTitle};
use dioxus::prelude::*;
use icons::{Archive, ArchiveRestore, LoaderCircle, Lock, RotateCcw, Trash2};

#[component]
pub fn QuarantineSheet(
    open: bool,
    on_open_change: EventHandler<bool>,
    status: Option<QuarantineStatus>,
    loading: bool,
    busy_entry_id: Option<String>,
    busy_kind: Option<String>,
    on_restore: EventHandler<String>,
    on_purge: EventHandler<String>,
) -> Element {
    let mut confirm_purge_id = use_signal(|| None::<String>);

    let mut entries: Vec<QuarantineEntry> = status
        .as_ref()
        .map(|s| s.entries.clone())
        .unwrap_or_default();
    entries.sort_by(|a, b| b.quarantined_at.cmp(&a.quarantined_at));

    let pending_purge = confirm_purge_id.peek().clone();
    if let Some(pid) = pending_purge {
        let still_exists = entries.iter().any(|e| e.id == pid);
        if !still_exists {
            confirm_purge_id.set(None);
        }
    }

    let total_count = entries.len();
    let total_bytes: u64 = entries.iter().map(|e| e.size_bytes).sum();
    let quarantine_dir = status
        .as_ref()
        .map(|s| s.quarantine_dir.clone())
        .unwrap_or_default();

    rsx! {
        Sheet {
            open,
            on_open_change: move |next: bool| {
                if !next {
                    confirm_purge_id.set(None);
                }
                on_open_change.call(next);
            },
            class: Some("max-w-lg sm:max-w-xl overflow-hidden p-0".to_string()),
            div { class: "flex flex-col gap-3 border-b border-border px-6 pb-4 pt-5 pr-12",
                SheetHeader { class: "gap-1.5",
                    SheetTitle { class: "flex items-center gap-2",
                        Archive { class: Some("size-4 text-muted-foreground".to_string()) }
                        "Quarantine Vault"
                    }
                    SheetDescription { class: "text-xs",
                        "Restore any item to its original path in one click, or purge permanently."
                    }
                }
                div { class: "grid grid-cols-2 gap-2.5 pt-1",
                    div { class: "rounded-lg border border-border bg-background/50 px-3 py-2",
                        div { class: "text-[11px] text-muted-foreground", "Quarantined Items" }
                        div { class: "mono-num text-lg font-semibold", "{total_count}" }
                    }
                    div { class: "rounded-lg border border-border bg-background/50 px-3 py-2",
                        div { class: "text-[11px] text-muted-foreground", "Vault Size" }
                        div { class: "mono-num text-lg font-semibold", "{format_bytes(total_bytes)}" }
                    }
                }
                if !quarantine_dir.is_empty() {
                    div { class: "mono-num truncate text-[11px] text-muted-foreground", title: "{quarantine_dir}",
                        "Vault location: {quarantine_dir}"
                    }
                }
            }

            div { class: "min-h-0 flex-1 space-y-2.5 overflow-y-auto px-6 py-4",
                if loading && status.is_none() {
                    div { class: "flex items-center justify-center gap-2 py-12 text-sm text-muted-foreground",
                        LoaderCircle { class: Some("size-4 animate-spin".to_string()) }
                        "Loading quarantine vault..."
                    }
                } else if entries.is_empty() {
                    Empty { class: "min-h-[320px] rounded-lg border border-dashed border-border bg-background/30",
                        EmptyHeader {
                            EmptyMedia { variant: crate::ui::empty::EmptyMediaVariant::Muted,
                                ArchiveRestore { class: Some("size-5".to_string()) }
                            }
                            EmptyTitle { class: "text-base", "Quarantine vault is empty" }
                            EmptyDescription { class: "text-xs",
                                "Clean items in Quarantine mode and they will appear here ready for 1-click restore."
                            }
                        }
                    }
                } else {
                    for entry in entries.iter() {
                        {
                            let id = entry.id.clone();
                            let is_busy = busy_entry_id.as_deref() == Some(id.as_str());
                            let busy_restore = is_busy && busy_kind.as_deref() == Some("restore");
                            let busy_purge = is_busy && busy_kind.as_deref() == Some("purge");
                            let is_confirming_purge = confirm_purge_id.read().as_deref() == Some(id.as_str());

                            let restore_id = id.clone();
                            let purge_id = id.clone();

                            rsx! {
                                div {
                                    key: "{id}",
                                    class: "space-y-2.5 rounded-lg border border-border bg-card/70 p-3.5",
                                    div { class: "flex items-start justify-between gap-3",
                                        div { class: "min-w-0 flex-1 space-y-1.5",
                                            div { class: "truncate text-sm font-semibold text-foreground", title: "{entry.name}", "{entry.name}" }
                                            div { class: "flex flex-wrap items-center gap-1.5",
                                                Badge { variant: BadgeVariant::Outline, size: BadgeSize::Sm,
                                                    "{launcher_label(&entry.launcher)}"
                                                }
                                                Badge {
                                                    variant: BadgeVariant::Outline,
                                                    size: BadgeSize::Sm,
                                                    class: Some(category_badge_class(&entry.category).to_string()),
                                                    "{category_short_label(&entry.category)}"
                                                }
                                                if entry.save_shield_locked {
                                                    Badge { variant: BadgeVariant::Warning, size: BadgeSize::Sm,
                                                        Lock { class: Some("size-2.5".to_string()) }
                                                        "Save Shield"
                                                    }
                                                }
                                            }
                                        }
                                        span { class: "mono-num shrink-0 text-sm font-semibold", "{format_bytes(entry.size_bytes)}" }
                                    }

                                    div { class: "mono-num truncate text-[11px] text-muted-foreground", title: "{entry.original_path}",
                                        "{entry.original_path}"
                                    }

                                    div { class: "text-[11px] text-muted-foreground",
                                        "Quarantined: {quarantine_time_summary(&entry.quarantined_at)}"
                                    }

                                    Separator { class: "bg-border/60" }

                                    div { class: "flex flex-wrap items-center justify-between gap-2",
                                        div { class: "text-[11px] text-muted-foreground",
                                            if entry.save_shield_locked {
                                                "Protected saves · still 1-click restorable"
                                            } else {
                                                "Original location preserved on restore"
                                            }
                                        }
                                        div { class: "flex items-center gap-1.5",
                                            Button {
                                                variant: ButtonVariant::Success,
                                                size: ButtonSize::Sm,
                                                disabled: busy_entry_id.is_some(),
                                                title: Some("Restore to original path".to_string()),
                                                onclick: move |_| on_restore.call(restore_id.clone()),
                                                if busy_restore {
                                                    LoaderCircle { class: Some("size-3.5 animate-spin".to_string()) }
                                                    "Restoring..."
                                                } else {
                                                    RotateCcw { class: Some("size-3.5".to_string()) }
                                                    "Restore"
                                                }
                                            }

                                            if is_confirming_purge {
                                                Button {
                                                    variant: ButtonVariant::Destructive,
                                                    size: ButtonSize::Sm,
                                                    disabled: busy_entry_id.is_some(),
                                                    onclick: move |_| {
                                                        on_purge.call(purge_id.clone());
                                                    },
                                                    if busy_purge {
                                                        LoaderCircle { class: Some("size-3.5 animate-spin".to_string()) }
                                                    }
                                                    "Confirm Purge"
                                                }
                                                Button {
                                                    variant: ButtonVariant::Ghost,
                                                    size: ButtonSize::Sm,
                                                    disabled: busy_entry_id.is_some(),
                                                    onclick: move |_| confirm_purge_id.set(None),
                                                    "Cancel"
                                                }
                                            } else {
                                                Button {
                                                    variant: ButtonVariant::Ghost,
                                                    size: ButtonSize::Sm,
                                                    class: Some("text-destructive hover:bg-destructive/10 hover:text-destructive".to_string()),
                                                    disabled: busy_entry_id.is_some(),
                                                    title: Some("Permanently delete from vault".to_string()),
                                                    onclick: move |_| confirm_purge_id.set(Some(id.clone())),
                                                    Trash2 { class: Some("size-3.5".to_string()) }
                                                    "Purge"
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
