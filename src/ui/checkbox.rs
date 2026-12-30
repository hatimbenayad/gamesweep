use dioxus::prelude::*;
use icons::Check;
use tw_merge::tw_merge;

#[component]
pub fn Checkbox(
    #[props(default)] checked: bool,
    #[props(default)] disabled: bool,
    on_checked_change: Option<EventHandler<bool>>,
    aria_label: Option<String>,
    class: Option<String>,
) -> Element {
    let classes = tw_merge!(
        "peer inline-flex items-center justify-center align-middle size-4 shrink-0 rounded-[4px] border border-input shadow-xs transition-colors outline-none cursor-pointer focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50",
        if checked { "bg-primary border-primary" } else { "bg-transparent" },
        class.as_deref().unwrap_or("")
    );

    rsx! {
        button {
            r#type: "button",
            role: "checkbox",
            "data-slot": "checkbox",
            "data-state": if checked { "checked" } else { "unchecked" },
            "aria-checked": "{checked}",
            "aria-label": aria_label.as_deref().unwrap_or(""),
            class: "{classes}",
            disabled,
            onclick: move |_| {
                if !disabled {
                    if let Some(handler) = on_checked_change {
                        handler.call(!checked);
                    }
                }
            },
            if checked {
                Check { class: Some("size-3.5 text-primary-foreground stroke-[3]".to_string()) }
            }
        }
    }
}
