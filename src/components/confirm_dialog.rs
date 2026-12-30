use crate::core::models::{CandidateItem, CleanMode};
use crate::format::{
    candidate_has_save_files, category_dot_class, format_bytes, format_gb_parts, launcher_label,
};
use crate::ui::alert::{Alert, AlertDescription, AlertTitle, AlertVariant};
use crate::ui::badge::{Badge, BadgeSize, BadgeVariant};
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::dialog::{
    Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
};
use dioxus::prelude::*;
use icons::{LoaderCircle, ShieldAlert, ShieldCheck, Trash2, TriangleAlert};

#[component]
pub fn ConfirmDialog(
    open: bool,
    on_open_change: EventHandler<bool>,
    items: Vec<CandidateItem>,
    mode: CleanMode,
    #[props(default)] busy: bool,
    on_confirm: EventHandler<()>,
) -> Element {
    let total_count = items.len();
    let total_bytes: u64 = items.iter().map(|i| i.size_bytes).sum();
    let protected_names: Vec<String> = items
        .iter()
        .filter(|i| candidate_has_save_files(i))
        .map(|i| i.name.clone())
        .collect();

    let mode_badge_text = match mode {
        CleanMode::Quarantine => "Quarantine (1-Click Restore)",
        CleanMode::RecycleBin => "OS Recycle Bin",
    };

    let (num_part, unit_part) = format_gb_parts(total_bytes);
    let confirm_label = format!("Clean {num_part} {unit_part}");

    rsx! {
        Dialog {
            open,
            on_open_change: move |next: bool| {
                if !busy || next {
                    on_open_change.call(next);
                }
            },
            close_on_backdrop_click: !busy,
            class: Some("sm:max-w-xl".to_string()),
            DialogHeader {
                DialogTitle { class: "flex items-center gap-2",
                    Trash2 { class: Some("size-4 text-muted-foreground".to_string()) }
                    "Confirm Cleanup"
                }
                DialogDescription {
                    "Review the selected folders and clean mode before proceeding."
                }
            }

            div { class: "flex flex-wrap items-center gap-2",
                Badge { variant: if mode == CleanMode::Quarantine { BadgeVariant::Success } else { BadgeVariant::Warning },
                    if mode == CleanMode::Quarantine {
                        ShieldCheck { class: Some("size-3".to_string()) }
                    } else {
                        Trash2 { class: Some("size-3".to_string()) }
                    }
                    "{mode_badge_text}"
                }
                Badge { variant: BadgeVariant::Secondary, size: BadgeSize::Default, class: Some("mono-num".to_string()),
                    "{total_count} items"
                }
                Badge { variant: BadgeVariant::Outline, size: BadgeSize::Default, class: Some("mono-num".to_string()),
                    "{format_bytes(total_bytes)}"
                }
            }

            if !protected_names.is_empty() {
                Alert { variant: AlertVariant::Warning,
                    ShieldAlert { class: Some("size-4 text-amber-400".to_string()) }
                    AlertTitle { class: "text-warning-dark", "Unlocked save-protected folders included" }
                    AlertDescription { class: "space-y-2 text-warning-dark/90",
                        p { class: "text-xs leading-relaxed",
                            "You explicitly unlocked Save-File Shield for the following folders. Their save files will be removed from their current location:"
                        }
                        div { class: "flex flex-wrap gap-1.5",
                            for name in protected_names.iter() {
                                span {
                                    key: "{name}",
                                    class: "rounded border border-warning/30 bg-background/50 px-2 py-0.5 text-xs font-semibold text-foreground",
                                    "{name}"
                                }
                            }
                        }
                    }
                }
            }

            div { class: "space-y-1.5",
                div { class: "flex items-center justify-between text-xs font-medium text-muted-foreground",
                    span { "Items to clean ({total_count})" }
                    span { class: "mono-num", "{format_bytes(total_bytes)}" }
                }
                div { class: "max-h-56 divide-y divide-border/60 overflow-y-auto rounded-lg border border-border bg-background/50",
                    for item in items.iter() {
                        div { key: "{item.id}", class: "flex items-center gap-2.5 px-3 py-2 text-xs",
                            span { class: "size-2 shrink-0 rounded-full {category_dot_class(&item.category)}" }
                            div { class: "flex min-w-0 flex-1 flex-col",
                                div { class: "flex items-center gap-1.5",
                                    span { class: "truncate font-medium text-foreground", title: "{item.name}", "{item.name}" }
                                    if candidate_has_save_files(item) {
                                        ShieldAlert { class: Some("size-3 shrink-0 text-amber-400".to_string()) }
                                    }
                                }
                                span { class: "truncate text-[11px] text-muted-foreground", "{launcher_label(&item.launcher)} · {item.path}" }
                            }
                            span { class: "mono-num shrink-0 font-medium text-foreground", "{format_bytes(item.size_bytes)}" }
                        }
                    }
                }
            }

            if mode == CleanMode::RecycleBin {
                div { class: "flex items-center gap-2 rounded-md border border-border bg-background/40 px-3 py-2 text-xs text-muted-foreground",
                    TriangleAlert { class: Some("size-3.5 shrink-0 text-amber-400".to_string()) }
                    span { "Recycle Bin items bypass the GameSweep vault; restore them from your OS Recycle Bin." }
                }
            }

            DialogFooter {
                Button {
                    variant: ButtonVariant::Outline,
                    disabled: busy,
                    onclick: move |_| on_open_change.call(false),
                    "Cancel"
                }
                Button {
                    variant: if mode == CleanMode::Quarantine { ButtonVariant::Default } else { ButtonVariant::Destructive },
                    disabled: busy || items.is_empty(),
                    onclick: move |_| on_confirm.call(()),
                    if busy {
                        LoaderCircle { class: Some("size-4 animate-spin".to_string()) }
                        "Cleaning..."
                    } else {
                        Trash2 { class: Some("size-4".to_string()) }
                        "{confirm_label}"
                    }
                }
            }
        }
    }
}
