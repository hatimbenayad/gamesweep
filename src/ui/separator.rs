use dioxus::prelude::*;
use tw_merge::tw_merge;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SeparatorOrientation {
    #[default]
    Horizontal,
    Vertical,
}

#[component]
pub fn Separator(
    #[props(default)] orientation: SeparatorOrientation,
    class: Option<String>,
) -> Element {
    let orientation_class = match orientation {
        SeparatorOrientation::Horizontal => "h-px w-full",
        SeparatorOrientation::Vertical => "h-full w-px",
    };
    let classes = tw_merge!(
        "shrink-0 bg-border",
        orientation_class,
        class.as_deref().unwrap_or("")
    );

    rsx! {
        div {
            "data-slot": "separator",
            "data-orientation": match orientation {
                SeparatorOrientation::Horizontal => "horizontal",
                SeparatorOrientation::Vertical => "vertical",
            },
            role: "separator",
            "aria-orientation": match orientation {
                SeparatorOrientation::Horizontal => "horizontal",
                SeparatorOrientation::Vertical => "vertical",
            },
            class: "{classes}",
        }
    }
}
