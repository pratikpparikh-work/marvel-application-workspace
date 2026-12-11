use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct ModalProps {
    pub title: String,
    pub show: bool,
    pub on_close: EventHandler<()>,
    pub children: Element,
}

#[component]
pub fn Modal(props: ModalProps) -> Element {
    if !props.show {
        return rsx! {};
    }
    rsx! {
        div {
            class: "modal-overlay",
            onclick: move |_| props.on_close.call(()),
            div {
                class: "modal",
                onclick: move |e| e.stop_propagation(),
                div {
                    class: "modal-header",
                    h2 { "{props.title}" }
                    button {
                        class: "icon-btn",
                        aria_label: "Close",
                        onclick: move |_| props.on_close.call(()),
                        "×",
                    }
                }
                div {
                    class: "modal-content",
                    { props.children }
                }
            }
        }
    }
}
