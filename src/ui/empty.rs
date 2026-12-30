use dioxus::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmptyMediaVariant {
    #[default]
    Default,
    Icon,
    Muted,
}

#[component]
pub fn Empty(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!(
        "flex min-h-[240px] flex-col items-center justify-center gap-4 text-center",
        class.as_deref().unwrap_or("")
    );

    rsx! {
        div { "data-slot": "empty", class: "{classes}", {children} }
    }
}

#[component]
pub fn EmptyHeader(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!(
        "flex max-w-sm flex-col items-center gap-2 text-center",
        class.as_deref().unwrap_or("")
    );

    rsx! {
        div { "data-slot": "empty-header", class: "{classes}", {children} }
    }
}

#[component]
pub fn EmptyMedia(
    #[props(default)] variant: EmptyMediaVariant,
    class: Option<String>,
    children: Element,
) -> Element {
    let variant_class = match variant {
        EmptyMediaVariant::Default => {
            "flex size-12 shrink-0 items-center justify-center rounded-lg bg-muted text-muted-foreground [&>svg]:size-6"
        }
        EmptyMediaVariant::Icon => "flex size-12 items-center justify-center [&>svg]:size-8",
        EmptyMediaVariant::Muted => {
            "flex size-12 shrink-0 items-center justify-center rounded-lg bg-muted/50 text-muted-foreground [&>svg]:size-6"
        }
    };
    let classes = tw_merge!(variant_class, class.as_deref().unwrap_or(""));

    rsx! {
        div { "data-slot": "empty-media", class: "{classes}", {children} }
    }
}

#[component]
pub fn EmptyTitle(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!("text-lg font-semibold tracking-tight", class.as_deref().unwrap_or(""));

    rsx! {
        div { "data-slot": "empty-title", class: "{classes}", {children} }
    }
}

#[component]
pub fn EmptyDescription(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!("text-sm text-muted-foreground", class.as_deref().unwrap_or(""));

    rsx! {
        div { "data-slot": "empty-description", class: "{classes}", {children} }
    }
}

#[component]
pub fn EmptyContent(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!("flex items-center justify-center gap-2", class.as_deref().unwrap_or(""));

    rsx! {
        div { "data-slot": "empty-content", class: "{classes}", {children} }
    }
}
