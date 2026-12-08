use dioxus::prelude::*;

use crate::api::types::TeamResponse;

#[derive(Props, Clone, PartialEq)]
pub struct TeamCardProps {
    pub team: TeamResponse,
}

#[component]
pub fn TeamCard(props: TeamCardProps) -> Element {
    let t = &props.team;
    rsx! {
        div {
            class: "team-card card",
            div {
                class: "card-header",
                h3 { "{t.name}" }
            }
            div {
                class: "card-body",
                if let Some(desc) = &t.description {
                    p { class: "text-muted", "{desc}" }
                }
                p { "Characters: {t.characters_count}" }
            }
        }
    }
}
