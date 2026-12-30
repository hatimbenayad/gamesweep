use dioxus::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsVariant {
    #[default]
    Default,
    Line,
}

#[derive(Clone, Copy)]
struct TabsContext {
    controlled: Signal<Option<String>>,
    fallback: Signal<String>,
    on_value_change: Option<EventHandler<String>>,
}

impl TabsContext {
    fn active(&self) -> String {
        self.controlled
            .read()
            .clone()
            .unwrap_or_else(|| self.fallback.read().clone())
    }

    fn select(&mut self, value: String) {
        if self.controlled.read().is_none() {
            self.fallback.set(value.clone());
        }
        if let Some(handler) = self.on_value_change {
            handler.call(value);
        }
    }
}

#[derive(Clone, Copy)]
struct TabsListContext {
    variant: Signal<TabsVariant>,
}

#[component]
pub fn Tabs(
    value: Option<String>,
    default_value: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    class: Option<String>,
    children: Element,
) -> Element {
    let fallback = use_signal(|| default_value.clone().unwrap_or_default());
    let mut controlled = use_signal(|| value.clone());
    if *controlled.peek() != value {
        controlled.set(value.clone());
    }
    let _ctx = use_context_provider(|| TabsContext {
        controlled,
        fallback,
        on_value_change,
    });
    let classes = tw_merge!("flex flex-col gap-2", class.as_deref().unwrap_or(""));

    rsx! {
        div { "data-slot": "tabs", class: "{classes}", {children} }
    }
}

#[component]
pub fn TabsList(
    #[props(default)] variant: TabsVariant,
    class: Option<String>,
    children: Element,
) -> Element {
    let mut variant_sig = use_signal(|| variant);
    if *variant_sig.peek() != variant {
        variant_sig.set(variant);
    }
    let _list_ctx = use_context_provider(|| TabsListContext { variant: variant_sig });
    let base = match variant {
        TabsVariant::Default => {
            "inline-flex h-9 items-center justify-center rounded-lg bg-muted p-1 text-muted-foreground"
        }
        TabsVariant::Line => {
            "inline-flex h-9 items-center justify-start gap-1 border-b border-border text-muted-foreground"
        }
    };
    let classes = tw_merge!(base, class.as_deref().unwrap_or(""));

    rsx! {
        div {
            "data-slot": "tabs-list",
            "data-variant": match variant {
                TabsVariant::Default => "default",
                TabsVariant::Line => "line",
            },
            role: "tablist",
            class: "{classes}",
            {children}
        }
    }
}

#[component]
pub fn TabsTrigger(
    value: String,
    #[props(default)] disabled: bool,
    class: Option<String>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<TabsContext>();
    let list_variant = (use_context::<TabsListContext>().variant)();
    let active = ctx.active() == value;

    let (base, active_class, inactive_class) = match list_variant {
        TabsVariant::Default => (
            "inline-flex items-center justify-center gap-1.5 border whitespace-nowrap rounded-md px-3 py-1 text-sm font-medium transition-all cursor-pointer outline-none [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4 disabled:pointer-events-none disabled:opacity-50 focus-visible:ring-[3px] focus-visible:ring-ring/50",
            "bg-background text-foreground shadow-xs border border-border/60",
            "border-transparent text-muted-foreground hover:text-foreground",
        ),
        TabsVariant::Line => (
            "relative inline-flex items-center justify-center gap-1.5 whitespace-nowrap px-3 py-2 text-sm font-medium transition-all cursor-pointer outline-none after:absolute after:inset-x-0 after:bottom-0 after:h-0.5 after:bg-transparent [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4 disabled:pointer-events-none disabled:opacity-50 hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50",
            "text-foreground after:bg-primary",
            "text-muted-foreground hover:text-foreground",
        ),
    };
    let state_class = if active { active_class } else { inactive_class };
    let classes = tw_merge!(
        base,
        state_class,
        class.as_deref().unwrap_or("")
    );

    let active_value = value.clone();
    rsx! {
        button {
            "data-slot": "tabs-trigger",
            "data-state": if active { "active" } else { "inactive" },
            role: "tab",
            "aria-selected": "{active}",
            r#type: "button",
            class: "{classes}",
            disabled,
            onclick: move |_| ctx.select(active_value.clone()),
            {children}
        }
    }
}

#[component]
pub fn TabsContent(value: String, class: Option<String>, children: Element) -> Element {
    let ctx = use_context::<TabsContext>();
    if ctx.active() != value {
        return VNode::empty();
    }
    let classes = tw_merge!(
        "mt-2 focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50",
        class.as_deref().unwrap_or("")
    );

    rsx! {
        div {
            "data-slot": "tabs-content",
            "data-state": "active",
            role: "tabpanel",
            class: "{classes}",
            {children}
        }
    }
}
