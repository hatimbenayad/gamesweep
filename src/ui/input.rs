use dioxus::prelude::*;
use tw_merge::tw_merge;

#[component]
pub fn Input(
    placeholder: Option<String>,
    value: Option<String>,
    #[props(default)] disabled: bool,
    oninput: Option<EventHandler<FormEvent>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    class: Option<String>,
) -> Element {
    let classes = tw_merge!(
        "flex h-9 w-full rounded-md border border-input bg-transparent px-3 py-1 text-sm shadow-xs transition-[color,box-shadow] outline-none placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50",
        class.as_deref().unwrap_or("")
    );

    rsx! {
        input {
            "data-slot": "input",
            r#type: "text",
            class: "{classes}",
            placeholder: placeholder.as_deref().unwrap_or(""),
            value: value.unwrap_or_default(),
            disabled,
            oninput: move |event| {
                if let Some(handler) = oninput {
                    handler.call(event);
                }
            },
            onkeydown: move |event| {
                if let Some(handler) = onkeydown {
                    handler.call(event);
                }
            },
        }
    }
}
