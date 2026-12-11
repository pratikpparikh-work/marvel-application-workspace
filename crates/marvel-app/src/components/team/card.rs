use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::api::types::TeamResponse;
use crate::app::Route;
use crate::components::common::avatar::avatar_hue;

#[derive(Props, Clone, PartialEq)]
pub struct TeamCardProps {
    pub team: TeamResponse,
}

fn open(id: &str) {
    if let Some(r) = root_router() {
        let _ = r.push(Route::TeamDetail { id: id.to_string() });
    }
}

#[component]
pub fn TeamCard(props: TeamCardProps) -> Element {
    let t = props.team.clone();
    let id_click = t.id.clone();
    let id_key = t.id.clone();
    let hue = avatar_hue(&t.name);
    let mark: String = t
        .name
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase();
    let members = if t.characters_count == 1 {
        "1 member".to_string()
    } else {
        format!("{} members", t.characters_count)
    };

    rsx! {
        article {
            class: "tile team-card",
            tabindex: "0",
            role: "link",
            onclick: move |_| open(&id_click),
            onkeydown: move |e: KeyboardEvent| {
                if e.key().to_string() == "Enter" {
                    open(&id_key);
                }
            },
            div { class: "tile-mark", style: "--avatar-hue: {hue}", "{mark}" }
            div {
                class: "tile-body",
                h3 { class: "tile-title", "{t.name}" }
                if let Some(desc) = t.description.as_ref().filter(|d| !d.trim().is_empty()) {
                    p { class: "tile-text", "{desc}" }
                }
                span { class: "tile-meta", "{members}" }
            }
            span { class: "tile-arrow", "→" }
        }
    }
}
