use dioxus::prelude::*;

use crate::api::types::PowerResponse;

#[derive(Props, Clone, PartialEq)]
pub struct PowerCardProps {
    pub power: PowerResponse,
}

#[component]
pub fn PowerCard(props: PowerCardProps) -> Element {
    let p = &props.power;
    rsx! {
        div {
            class: "power-card card",
            div {
                class: "card-header",
                h3 { "{p.name}" }
                span { class: "badge", "{p.category}" }
            }
            div {
                class: "card-body",
                if let Some(desc) = &p.description {
                    p { class: "text-muted", "{desc}" }
                }
                p { "Characters: {p.characters_count}" }
            }
        }
    }
}
