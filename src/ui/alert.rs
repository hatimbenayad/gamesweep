use dioxus::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertVariant {
    #[default]
    Default,
    Destructive,
    Success,
    Warning,
}

#[component]
pub fn Alert(
    #[props(default)] variant: AlertVariant,
    class: Option<String>,
    children: Element,
) -> Element {
    let variant_class = match variant {
        AlertVariant::Default => "border-border bg-card text-card-foreground",
        AlertVariant::Destructive => "border-destructive/40 bg-destructive/10 text-destructive",
        AlertVariant::Success => "border-success/30 bg-success-light text-success-dark",
        AlertVariant::Warning => "border-warning/30 bg-warning-light text-warning-dark",
    };
    let classes = tw_merge!(
        "relative flex w-full flex-col gap-2 rounded-lg border px-4 py-3 text-sm [&>svg]:size-4 [&>svg]:shrink-0",
        variant_class,
        class.as_deref().unwrap_or("")
    );

    rsx! {
        div { "data-slot": "alert", role: "alert", class: "{classes}", {children} }
    }
}

#[component]
pub fn AlertTitle(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!(
        "font-medium leading-none tracking-tight",
        class.as_deref().unwrap_or("")
    );

    rsx! {
        div { "data-slot": "alert-title", class: "{classes}", {children} }
    }
}

#[component]
pub fn AlertDescription(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!("text-sm leading-relaxed opacity-90", class.as_deref().unwrap_or(""));

    rsx! {
        div { "data-slot": "alert-description", class: "{classes}", {children} }
    }
}
