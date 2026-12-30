use dioxus::prelude::*;
use tw_merge::tw_merge;

#[component]
pub fn Progress(
    value: Option<u32>,
    #[props(default = 100)] max: u32,
    class: Option<String>,
    indicator_class: Option<String>,
) -> Element {
    let max = max.max(1);
    let percent = value
        .map(|v| ((v.min(max) as f64 / max as f64) * 100.0).round() as u32)
        .unwrap_or(0);
    let classes = tw_merge!(
        "relative h-2 w-full overflow-hidden rounded-full bg-secondary",
        class.as_deref().unwrap_or("")
    );
    let indicator_classes = tw_merge!(
        "h-full bg-primary transition-all duration-300",
        indicator_class.as_deref().unwrap_or("")
    );

    rsx! {
        div {
            "data-slot": "progress",
            role: "progressbar",
            "aria-valuemin": "0",
            "aria-valuemax": "{max}",
            "aria-valuenow": "{percent}",
            class: "{classes}",
            div {
                "data-slot": "progress-indicator",
                class: "{indicator_classes}",
                style: "width: {percent}%",
            }
        }
    }
}
