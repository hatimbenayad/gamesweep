use dioxus::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Default,
    Destructive,
    Warning,
    Success,
    Outline,
    Secondary,
    Ghost,
    Link,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    #[default]
    Default,
    Sm,
    Lg,
    Icon,
    IconSm,
    IconXs,
}

#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    class: Option<String>,
    title: Option<String>,
    aria_label: Option<String>,
    children: Element,
) -> Element {
    let variant_class = match variant {
        ButtonVariant::Default => "bg-primary text-primary-foreground shadow-xs hover:bg-primary/90",
        ButtonVariant::Destructive => {
            "bg-destructive text-destructive-foreground shadow-xs hover:bg-destructive/90"
        }
        ButtonVariant::Warning => "bg-warning text-zinc-950 shadow-xs hover:bg-warning/90",
        ButtonVariant::Success => "bg-success text-zinc-950 shadow-xs hover:bg-success/90",
        ButtonVariant::Outline => {
            "border border-border bg-background shadow-xs hover:bg-accent hover:text-accent-foreground"
        }
        ButtonVariant::Secondary => {
            "bg-secondary text-secondary-foreground shadow-xs hover:bg-secondary/80"
        }
        ButtonVariant::Ghost => "hover:bg-accent hover:text-accent-foreground",
        ButtonVariant::Link => "text-primary underline-offset-4 hover:underline",
    };
    let size_class = match size {
        ButtonSize::Default => "h-9 px-4 py-2 has-[>svg]:px-3",
        ButtonSize::Sm => "h-8 rounded-md gap-1.5 px-3 has-[>svg]:px-2.5",
        ButtonSize::Lg => "h-10 rounded-md px-6 has-[>svg]:px-4",
        ButtonSize::Icon => "size-9",
        ButtonSize::IconSm => "size-8",
        ButtonSize::IconXs => "size-7",
    };
    let classes = tw_merge!(
        "inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-md text-sm font-medium transition-all cursor-pointer shrink-0 outline-none disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-ring",
        variant_class,
        size_class,
        class.as_deref().unwrap_or("")
    );

    rsx! {
        button {
            r#type: "button",
            class: "{classes}",
            disabled,
            title: title.as_deref().unwrap_or(""),
            "aria-label": aria_label.as_deref().unwrap_or(""),
            onclick: move |event| {
                if !disabled {
                    if let Some(handler) = onclick {
                        handler.call(event);
                    }
                }
            },
            {children}
        }
    }
}
