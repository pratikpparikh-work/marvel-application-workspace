use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct CollapsibleProps {
    pub title: String,
    pub initially_expanded: Option<bool>,
    pub children: Element,
}

#[component]
pub fn Collapsible(props: CollapsibleProps) -> Element {
    let mut expanded = use_signal(|| props.initially_expanded.unwrap_or(false));
    let is_expanded = *expanded.read();
    let icon_class = if is_expanded {
        "collapsible-icon rotated"
    } else {
        "collapsible-icon"
    };
    let content_class = if is_expanded {
        "collapsible-content expanded"
    } else {
        "collapsible-content"
    };

    rsx! {
        div {
            class: "collapsible",
            div {
                class: "collapsible-header",
                onclick: move |_| expanded.set(!is_expanded),
                div { class: "collapsible-title", "{props.title}" }
                div { class: "{icon_class}", "▼" }
            }
            div {
                class: "{content_class}",
                div { class: "collapsible-body" }
                { props.children }
            }
        }
    }
}
