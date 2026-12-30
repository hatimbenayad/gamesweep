use crate::ui::badge::{Badge, BadgeSize, BadgeVariant};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::dialog::{Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle};
use crate::ui::progress::Progress;
use dioxus::prelude::*;
use icons::{
    ArchiveRestore, ChevronLeft, ChevronRight, FolderOpen, Gamepad2, HardDrive, Layers, Lock,
    ShieldCheck, Sparkles,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct OnboardingState {
    completed: bool,
}

fn onboarding_state_path() -> Option<PathBuf> {
    dirs::config_dir().map(|dir| dir.join("gamesweep").join("onboarding.json"))
}

pub fn should_show_onboarding() -> bool {
    match onboarding_state_path() {
        Some(path) => should_show_onboarding_at(&path),
        None => false,
    }
}

pub fn mark_onboarding_completed() {
    if let Some(path) = onboarding_state_path() {
        let _ = mark_onboarding_completed_at(&path);
    }
}

fn should_show_onboarding_at(path: &Path) -> bool {
    let Ok(content) = fs::read_to_string(path) else {
        return true;
    };
    match serde_json::from_str::<OnboardingState>(&content) {
        Ok(state) => !state.completed,
        Err(_) => true,
    }
}

fn mark_onboarding_completed_at(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(&OnboardingState { completed: true })
        .map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

const TOTAL_STEPS: usize = 4;

#[component]
pub fn OnboardingDialog(open: bool, on_close: EventHandler<()>) -> Element {
    let mut step = use_signal(|| 0usize);
    let current = (*step.read()).min(TOTAL_STEPS - 1);
    let progress_pct = (((current + 1) as f64 / TOTAL_STEPS as f64) * 100.0).round() as u32;

    let close_and_reset = move |_| {
        step.set(0);
        on_close.call(());
    };

    rsx! {
        Dialog {
            open,
            on_open_change: move |next: bool| {
                if !next {
                    step.set(0);
                    on_close.call(());
                }
            },
            close_on_backdrop_click: true,
            class: Some("sm:max-w-xl".to_string()),
            DialogHeader { class: "gap-2",
                div { class: "flex items-center gap-2",
                    Badge { variant: BadgeVariant::Secondary, size: BadgeSize::Sm, class: Some("mono-num".to_string()),
                        "Step {current + 1} of {TOTAL_STEPS}"
                    }
                    Badge { variant: BadgeVariant::Outline, size: BadgeSize::Sm,
                        Lock { class: Some("size-2.5".to_string()) }
                        "100% Local-First"
                    }
                }
                DialogTitle { class: "flex items-center gap-2 text-lg",
                    match current {
                        0 => rsx! {
                            Gamepad2 { class: Some("size-5 text-emerald-400".to_string()) }
                            "Welcome to GameSweep"
                        },
                        1 => rsx! {
                            HardDrive { class: Some("size-5 text-cyan-400".to_string()) }
                            "Launchers, Custom Folders & Caches"
                        },
                        2 => rsx! {
                            Layers { class: Some("size-5 text-violet-400".to_string()) }
                            "Visual Treemap & Candidate Table"
                        },
                        _ => rsx! {
                            ShieldCheck { class: Some("size-5 text-amber-400".to_string()) }
                            "Safety First: Save Shield & Quarantine"
                        },
                    }
                }
                DialogDescription {
                    match current {
                        0 => "Reclaim gigabytes of leftover game data on PC and Steam Deck without risking your saves.",
                        1 => "Everything starts in the Launchers & Scan Roots bar at the top of the dashboard.",
                        2 => "Inspect what is using space visually, filter by category, and navigate with mouse or gamepad.",
                        _ => "GameSweep never permanently deletes files by default — everything is guarded and reversible.",
                    }
                }
            }

            Progress {
                value: Some(progress_pct),
                max: 100,
                class: Some("h-1.5 bg-secondary/80".to_string()),
            }

            div { class: "space-y-3 py-1",
                match current {
                    0 => rsx! {
                        div { class: "grid grid-cols-1 gap-2.5 sm:grid-cols-2",
                            div { class: "rounded-lg border border-border bg-background/60 p-3 space-y-1",
                                div { class: "flex items-center gap-2 text-xs font-semibold text-foreground",
                                    Sparkles { class: Some("size-3.5 text-emerald-400".to_string()) }
                                    "What it finds"
                                }
                                p { class: "text-xs leading-relaxed text-muted-foreground",
                                    "Orphaned game folders, leftover mods, dead shader caches, abandoned Proton compatdata, and redundant redistributables."
                                }
                            }
                            div { class: "rounded-lg border border-border bg-background/60 p-3 space-y-1",
                                div { class: "flex items-center gap-2 text-xs font-semibold text-foreground",
                                    Lock { class: Some("size-3.5 text-amber-400".to_string()) }
                                    "Zero telemetry"
                                }
                                p { class: "text-xs leading-relaxed text-muted-foreground",
                                    "All scanning and cleanup run locally in Rust on your machine — no accounts, no cloud uploads, no background services."
                                }
                            }
                        }
                    },
                    1 => rsx! {
                        div { class: "space-y-2.5 text-xs",
                            div { class: "flex items-start gap-2.5 rounded-lg border border-border bg-background/60 p-3",
                                HardDrive { class: Some("mt-0.5 size-4 shrink-0 text-cyan-400".to_string()) }
                                div { class: "space-y-0.5",
                                    div { class: "font-semibold text-foreground", "Auto-Detected Libraries" }
                                    p { class: "leading-relaxed text-muted-foreground",
                                        "Steam, Epic, GOG, DODI-Repacks, FitGirl, Xbox/Game Pass, EA, Ubisoft, and Battle.net are detected automatically on launch."
                                    }
                                }
                            }
                            div { class: "flex items-start gap-2.5 rounded-lg border border-border bg-background/60 p-3",
                                FolderOpen { class: Some("mt-0.5 size-4 shrink-0 text-emerald-400".to_string()) }
                                div { class: "space-y-0.5",
                                    div { class: "font-semibold text-foreground", "Custom Folders & Opt-In GPU Caches" }
                                    p { class: "leading-relaxed text-muted-foreground",
                                        "Use '+ Browse Folder' or 'Paste path...' to scan any drive, or toggle 'GPU & Crash Caches' for NVIDIA/AMD shader caches and CrashDumps."
                                    }
                                }
                            }
                        }
                    },
                    2 => rsx! {
                        div { class: "space-y-2.5 text-xs",
                            div { class: "flex items-start gap-2.5 rounded-lg border border-border bg-background/60 p-3",
                                Layers { class: Some("mt-0.5 size-4 shrink-0 text-violet-400".to_string()) }
                                div { class: "space-y-0.5",
                                    div { class: "font-semibold text-foreground", "Interactive Storage Treemap" }
                                    p { class: "leading-relaxed text-muted-foreground",
                                        "Larger tiles represent bigger folders. Click any safe tile to toggle selection, or click a category on the right rail to filter the table."
                                    }
                                }
                            }
                            div { class: "flex items-start gap-2.5 rounded-lg border border-border bg-background/60 p-3",
                                Gamepad2 { class: Some("mt-0.5 size-4 shrink-0 text-emerald-400".to_string()) }
                                div { class: "space-y-0.5",
                                    div { class: "font-semibold text-foreground", "Inspect Rows & Steam Deck Controls" }
                                    p { class: "leading-relaxed text-muted-foreground",
                                        "Expand any row to see its exact path and match reason. Use ↑/↓ to navigate, Space to select, and Enter to expand details."
                                    }
                                }
                            }
                        }
                    },
                    _ => rsx! {
                        div { class: "space-y-2.5 text-xs",
                            div { class: "flex items-start gap-2.5 rounded-lg border border-amber-500/30 bg-amber-500/10 p-3",
                                ShieldCheck { class: Some("mt-0.5 size-4 shrink-0 text-amber-400".to_string()) }
                                div { class: "space-y-0.5",
                                    div { class: "font-semibold text-amber-200", "Save-File Shield" }
                                    p { class: "leading-relaxed text-amber-100/80",
                                        "Folders with save files or edits within 14 days are locked with an amber badge and never auto-selected unless you explicitly unlock them."
                                    }
                                }
                            }
                            div { class: "flex items-start gap-2.5 rounded-lg border border-emerald-500/30 bg-emerald-500/10 p-3",
                                ArchiveRestore { class: Some("mt-0.5 size-4 shrink-0 text-emerald-400".to_string()) }
                                div { class: "space-y-0.5",
                                    div { class: "font-semibold text-emerald-200", "Quarantine Vault (Top-Right)" }
                                    p { class: "leading-relaxed text-emerald-100/80",
                                        "Cleaned items move into Quarantine by default so you can restore anything to its exact original folder in one click, or purge permanently later."
                                    }
                                }
                            }
                        }
                    },
                }
            }

            // Step dots
            div { class: "flex items-center justify-center gap-1.5",
                for idx in 0..TOTAL_STEPS {
                    button {
                        key: "{idx}",
                        r#type: "button",
                        "aria-label": "Go to step {idx + 1}",
                        class: if idx == current {
                            "h-1.5 w-6 rounded-full bg-primary transition-all cursor-pointer"
                        } else {
                            "h-1.5 w-1.5 rounded-full bg-muted-foreground/40 hover:bg-muted-foreground/70 transition-all cursor-pointer"
                        },
                        onclick: move |_| step.set(idx),
                    }
                }
            }

            DialogFooter { class: "sm:justify-between pt-1",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: close_and_reset,
                    "Skip Guide"
                }
                div { class: "flex items-center gap-2",
                    if current > 0 {
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| step.set(current.saturating_sub(1)),
                            ChevronLeft { class: Some("size-3.5".to_string()) }
                            "Back"
                        }
                    }
                    if current + 1 < TOTAL_STEPS {
                        Button {
                            variant: ButtonVariant::Default,
                            size: ButtonSize::Sm,
                            onclick: move |_| step.set((current + 1).min(TOTAL_STEPS - 1)),
                            "Next"
                            ChevronRight { class: Some("size-3.5".to_string()) }
                        }
                    } else {
                        Button {
                            variant: ButtonVariant::Success,
                            size: ButtonSize::Sm,
                            onclick: close_and_reset,
                            Sparkles { class: Some("size-3.5".to_string()) }
                            "Start Sweeping"
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn onboarding_shows_on_first_run_and_persists_completion() {
        let tmp = TempDir::new().unwrap();
        let state_file = tmp.path().join("gamesweep/onboarding.json");

        assert!(should_show_onboarding_at(&state_file));
        mark_onboarding_completed_at(&state_file).unwrap();
        assert!(!should_show_onboarding_at(&state_file));
    }
}
