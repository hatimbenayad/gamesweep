use dioxus::prelude::*;
use icons::X;
use tw_merge::tw_merge;

#[component]
pub fn Dialog(
    open: bool,
    on_open_change: EventHandler<bool>,
    #[props(default = true)] close_on_backdrop_click: bool,
    class: Option<String>,
    children: Element,
) -> Element {
    if !open {
        return VNode::empty();
    }
    let classes = tw_merge!(
        "relative z-10 grid w-full max-w-[calc(100%-2rem)] gap-4 rounded-xl border border-border bg-popover p-6 text-popover-foreground shadow-2xl sm:max-w-lg",
        class.as_deref().unwrap_or("")
    );

    rsx! {
        div {
            "data-slot": "dialog-overlay",
            class: "fixed inset-0 z-50 flex items-center justify-center p-4",
            div {
                "data-slot": "dialog-backdrop",
                class: "fixed inset-0 bg-black/70 backdrop-blur-[2px]",
                onclick: move |_| {
                    if close_on_backdrop_click {
                        on_open_change.call(false);
                    }
                },
            }
            div {
                "data-slot": "dialog-content",
                role: "dialog",
                "aria-modal": "true",
                class: "{classes}",
                button {
                    r#type: "button",
                    "aria-label": "Close",
                    class: "absolute top-4 right-4 rounded-sm p-1 text-muted-foreground opacity-70 transition-opacity hover:opacity-100 focus-visible:ring-[3px] focus-visible:ring-ring/50 outline-none cursor-pointer",
                    onclick: move |_| on_open_change.call(false),
                    X { class: Some("size-4".to_string()) }
                }
                {children}
            }
        }
    }
}

#[component]
pub fn DialogHeader(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!("flex flex-col gap-2 text-center sm:text-left", class.as_deref().unwrap_or(""));

    rsx! {
        div { "data-slot": "dialog-header", class: "{classes}", {children} }
    }
}

#[component]
pub fn DialogTitle(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!(
        "text-lg font-semibold leading-none tracking-tight",
        class.as_deref().unwrap_or("")
    );

    rsx! {
        h2 { "data-slot": "dialog-title", class: "{classes}", {children} }
    }
}

#[component]
pub fn DialogDescription(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!("text-sm text-muted-foreground", class.as_deref().unwrap_or(""));

    rsx! {
        p { "data-slot": "dialog-description", class: "{classes}", {children} }
    }
}

#[component]
pub fn DialogFooter(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!(
        "flex flex-col-reverse gap-2 sm:flex-row sm:justify-end",
        class.as_deref().unwrap_or("")
    );

    rsx! {
        div { "data-slot": "dialog-footer", class: "{classes}", {children} }
    }
}
