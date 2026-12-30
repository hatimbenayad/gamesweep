use dioxus::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Accent,
    Muted,
    Destructive,
    Outline,
    Success,
    Warning,
    Info,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeSize {
    #[default]
    Default,
    Sm,
    Lg,
}

#[component]
pub fn Badge(
    #[props(default)] variant: BadgeVariant,
    #[props(default)] size: BadgeSize,
    class: Option<String>,
    children: Element,
) -> Element {
    let variant_class = match variant {
        BadgeVariant::Default => "border-transparent bg-primary text-primary-foreground",
        BadgeVariant::Secondary => "border-transparent bg-secondary text-secondary-foreground",
        BadgeVariant::Accent => "border-transparent bg-accent text-accent-foreground",
        BadgeVariant::Muted => "border-transparent bg-muted text-muted-foreground",
        BadgeVariant::Destructive => "border-destructive/30 bg-destructive/15 text-destructive",
        BadgeVariant::Outline => "border-border text-foreground",
        BadgeVariant::Success => "border-success/30 bg-success-light text-success-dark",
        BadgeVariant::Warning => "border-warning/30 bg-warning-light text-warning-dark",
        BadgeVariant::Info => "border-info/30 bg-info-light text-info-dark",
    };
    let size_class = match size {
        BadgeSize::Sm => "px-1.5 py-0.5 text-[11px]",
        BadgeSize::Default => "px-2 py-0.5 text-xs",
        BadgeSize::Lg => "px-2.5 py-1 text-sm",
    };
    let classes = tw_merge!(
        "inline-flex items-center justify-center gap-1 rounded-md border font-medium w-fit whitespace-nowrap shrink-0 [&>svg]:size-3 transition-[color,box-shadow] overflow-hidden",
        variant_class,
        size_class,
        class.as_deref().unwrap_or("")
    );

    rsx! {
        span { "data-slot": "badge", class: "{classes}", {children} }
    }
}
