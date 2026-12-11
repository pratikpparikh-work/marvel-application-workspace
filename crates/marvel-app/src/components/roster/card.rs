use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::api::types::RosterResponse;
use crate::app::Route;
use crate::components::common::CharacterAvatar;
use crate::stores::library_store::use_library;

#[derive(Props, Clone, PartialEq)]
pub struct RosterCardProps {
    pub roster: RosterResponse,
}

fn open(id: &str) {
    if id.starts_with("pending-") {
        return;
    }
    if let Some(r) = root_router() {
        let _ = r.push(Route::RosterDetail { id: id.to_string() });
    }
}

#[component]
pub fn RosterCard(props: RosterCardProps) -> Element {
    let library = use_library();
    let r = props.roster.clone();
    let id_click = r.id.clone();
    let id_key = r.id.clone();
    let id_del = r.id.clone();
    let pending = r.id.starts_with("pending-");
    let count = r.characters.len();
    let shown: Vec<_> = r.characters.iter().take(5).cloned().collect();
    let extra = count.saturating_sub(shown.len());
    let names = r
        .characters
        .iter()
        .take(3)
        .map(|c| c.alias.clone())
        .collect::<Vec<_>>()
        .join(", ");
    let label = match count {
        0 => "Empty roster".to_string(),
        1 => "1 character".to_string(),
        n => format!("{n} characters"),
    };

    rsx! {
        article {
            class: if pending { "tile roster-card is-pending" } else { "tile roster-card" },
            tabindex: "0",
            role: "link",
            onclick: move |_| open(&id_click),
            onkeydown: move |e: KeyboardEvent| {
                if e.key().to_string() == "Enter" {
                    open(&id_key);
                }
            },
            div {
                class: "tile-body",
                h3 { class: "tile-title", "{r.name}" }
                span { class: "tile-meta", "{label}" }
                if !names.is_empty() {
                    p { class: "tile-text", "{names}" }
                }
                div {
                    class: "avatar-stack",
                    for c in shown {
                        CharacterAvatar {
                            key: "{c.id}",
                            image_url: c.image_url.clone(),
                            alias: c.alias.clone(),
                            size: "sm".to_string(),
                        }
                    }
                    if extra > 0 {
                        span { class: "avatar-more", "+{extra}" }
                    }
                }
            }
            if !pending {
                button {
                    class: "icon-btn tile-delete",
                    title: "Delete roster",
                    aria_label: "Delete roster {r.name}",
                    onclick: move |e: MouseEvent| {
                        e.stop_propagation();
                        if let Some(l) = library {
                            l.delete_roster(id_del.clone());
                        }
                    },
                    "🗑"
                }
            }
        }
    }
}
