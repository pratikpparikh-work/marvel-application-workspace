use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct EmptyStateProps {
    pub title: String,
    pub message: String,
    pub action_label: Option<String>,
    pub on_action: EventHandler<()>,
}

#[component]
pub fn EmptyState(props: EmptyStateProps) -> Element {
    let on_action = props.on_action;
    rsx! {
        div {
            class: "empty-state",
            div { class: "empty-state-icon" }
            "📭"
            h3 { class: "empty-state-title", "{props.title}" }
            p { class: "empty-state-message", "{props.message}" }
            if let Some(label) = &props.action_label {
                div {
                    class: "empty-state-action",
                    button {
                        class: "btn btn-primary",
                        onclick: move |_| on_action.call(()),
                        "{label}"
                    }
                }
            }
        }
    }
}
