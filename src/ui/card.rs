use dioxus::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardSize {
    #[default]
    Default,
    Sm,
    Lg,
}

#[derive(Clone, Copy)]
struct CardContext {
    size: CardSize,
}

fn padding_x(size: CardSize) -> &'static str {
    match size {
        CardSize::Sm => "px-4",
        CardSize::Default => "px-6",
        CardSize::Lg => "px-8",
    }
}

fn padding_y(size: CardSize) -> &'static str {
    match size {
        CardSize::Sm => "py-3",
        CardSize::Default => "py-5",
        CardSize::Lg => "py-7",
    }
}

#[component]
pub fn Card(#[props(default)] size: CardSize, class: Option<String>, children: Element) -> Element {
    let _ctx = use_context_provider(|| CardContext { size });
    let base = match size {
        CardSize::Sm => "rounded-lg border border-border bg-card text-card-foreground shadow-xs",
        CardSize::Default => "rounded-xl border border-border bg-card text-card-foreground shadow-sm",
        CardSize::Lg => "rounded-2xl border border-border bg-card text-card-foreground shadow-md",
    };
    let classes = tw_merge!(base, class.as_deref().unwrap_or(""));

    rsx! {
        div { "data-slot": "card", class: "{classes}", {children} }
    }
}

#[component]
pub fn CardHeader(class: Option<String>, children: Element) -> Element {
    let ctx = use_context::<CardContext>();
    let classes = tw_merge!(
        "grid grid-cols-[1fr_auto] items-start gap-1.5",
        padding_x(ctx.size),
        padding_y(ctx.size),
        class.as_deref().unwrap_or("")
    );

    rsx! {
        div { "data-slot": "card-header", class: "{classes}", {children} }
    }
}

#[component]
pub fn CardTitle(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!(
        "text-base leading-none font-semibold tracking-tight",
        class.as_deref().unwrap_or("")
    );

    rsx! {
        div { "data-slot": "card-title", class: "{classes}", {children} }
    }
}

#[component]
pub fn CardDescription(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!("text-sm text-muted-foreground", class.as_deref().unwrap_or(""));

    rsx! {
        div { "data-slot": "card-description", class: "{classes}", {children} }
    }
}

#[component]
pub fn CardAction(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!(
        "col-start-2 row-span-2 row-start-1 self-start justify-self-end",
        class.as_deref().unwrap_or("")
    );

    rsx! {
        div { "data-slot": "card-action", class: "{classes}", {children} }
    }
}

#[component]
pub fn CardContent(class: Option<String>, children: Element) -> Element {
    let ctx = use_context::<CardContext>();
    let bottom = match ctx.size {
        CardSize::Sm => "pb-3",
        CardSize::Default => "pb-6",
        CardSize::Lg => "pb-8",
    };
    let classes = tw_merge!(padding_x(ctx.size), bottom, class.as_deref().unwrap_or(""));

    rsx! {
        div { "data-slot": "card-content", class: "{classes}", {children} }
    }
}

#[component]
pub fn CardFooter(class: Option<String>, children: Element) -> Element {
    let ctx = use_context::<CardContext>();
    let bottom = match ctx.size {
        CardSize::Sm => "pb-3",
        CardSize::Default => "pb-6",
        CardSize::Lg => "pb-8",
    };
    let classes = tw_merge!(
        "flex items-center gap-2",
        padding_x(ctx.size),
        bottom,
        class.as_deref().unwrap_or("")
    );

    rsx! {
        div { "data-slot": "card-footer", class: "{classes}", {children} }
    }
}
