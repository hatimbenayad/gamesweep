use dioxus::prelude::*;
use tw_merge::tw_merge;

#[component]
pub fn TableWrapper(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!(
        "relative w-full overflow-x-auto rounded-lg border border-border",
        class.as_deref().unwrap_or("")
    );

    rsx! {
        div { "data-slot": "table-wrapper", class: "{classes}", {children} }
    }
}

#[component]
pub fn Table(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!("w-full caption-bottom text-sm", class.as_deref().unwrap_or(""));

    rsx! {
        table { "data-slot": "table", class: "{classes}", {children} }
    }
}

#[component]
pub fn TableHeader(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!("[&_tr]:border-b", class.as_deref().unwrap_or(""));

    rsx! {
        thead { "data-slot": "table-header", class: "{classes}", {children} }
    }
}

#[component]
pub fn TableBody(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!("[&_tr:last-child]:border-0", class.as_deref().unwrap_or(""));

    rsx! {
        tbody { "data-slot": "table-body", class: "{classes}", {children} }
    }
}

#[component]
pub fn TableRow(
    #[props(default)] selected: bool,
    class: Option<String>,
    children: Element,
) -> Element {
    let classes = tw_merge!(
        "border-b border-border transition-colors hover:bg-muted/50",
        if selected { "bg-muted" } else { "" },
        class.as_deref().unwrap_or("")
    );

    rsx! {
        tr {
            "data-slot": "table-row",
            "data-state": if selected { "selected" } else { "unselected" },
            class: "{classes}",
            {children}
        }
    }
}

#[component]
pub fn TableHead(class: Option<String>, children: Element) -> Element {
    let classes = tw_merge!(
        "h-10 px-3 text-left align-middle font-medium text-muted-foreground [&_svg]:size-4 [&_svg]:shrink-0",
        class.as_deref().unwrap_or("")
    );

    rsx! {
        th { "data-slot": "table-head", class: "{classes}", {children} }
    }
}

#[component]
pub fn TableCell(
    #[props(default)] colspan: Option<usize>,
    class: Option<String>,
    children: Element,
) -> Element {
    let classes = tw_merge!(
        "px-3 py-2.5 align-middle [&_svg]:size-4 [&_svg]:shrink-0",
        class.as_deref().unwrap_or("")
    );

    rsx! {
        td { "data-slot": "table-cell", class: "{classes}", colspan: colspan.unwrap_or(1), {children} }
    }
}
