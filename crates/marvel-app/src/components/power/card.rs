use dioxus::prelude::*;

use crate::api::types::PowerResponse;
use crate::util::{is_stat_power, stat_value};

#[derive(Props, Clone, PartialEq)]
pub struct PowerCardProps {
    pub power: PowerResponse,
}

#[component]
pub fn PowerCard(props: PowerCardProps) -> Element {
    let p = &props.power;
    let users = if p.characters_count == 1 {
        "1 character".to_string()
    } else {
        format!("{} characters", p.characters_count)
    };
    let stat = is_stat_power(&p.name)
        .then(|| stat_value(p.description.as_deref()))
        .flatten();
    rsx! {
        article {
            class: "tile power-card",
            div {
                class: "tile-body",
                div {
                    class: "tile-row",
                    h3 { class: "tile-title", "{p.name}" }
                    span { class: "chip chip-power", "{p.category}" }
                }
                if let Some(v) = stat {
                    div {
                        class: "stat-track",
                        div { class: "stat-fill stat-{p.name.to_lowercase()}", style: "width: {v}%" }
                    }
                } else if let Some(desc) = p.description.as_ref().filter(|d| !d.trim().is_empty()) {
                    p { class: "tile-text", "{desc}" }
                }
                span { class: "tile-meta", "{users}" }
            }
        }
    }
}
