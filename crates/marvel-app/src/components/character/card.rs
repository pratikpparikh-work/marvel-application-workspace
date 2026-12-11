use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::api::types::CharacterSummary;
use crate::app::Route;
use crate::components::character::actions::{FavoriteButton, RosterPicker};
use crate::components::common::CharacterAvatar;
use crate::util::{alignment_class, alignment_label};

#[derive(Props, Clone, PartialEq)]
pub struct CharacterCardProps {
    pub character: CharacterSummary,
}

fn open_detail(id: &str) {
    if let Some(r) = root_router() {
        let _ = r.push(Route::CharacterDetail { id: id.to_string() });
    }
}

#[component]
pub fn CharacterCard(props: CharacterCardProps) -> Element {
    let c = props.character.clone();
    let id_click = c.id.clone();
    let id_key = c.id.clone();
    let chip = alignment_class(&c.alignment);
    let chip_label = alignment_label(&c.alignment);

    rsx! {
        article {
            class: "portrait-card",
            tabindex: "0",
            role: "link",
            aria_label: "{c.alias}, {c.real_name}",
            onclick: move |_| open_detail(&id_click),
            onkeydown: move |e: KeyboardEvent| {
                if e.key().to_string() == "Enter" {
                    open_detail(&id_key);
                }
            },
            div {
                class: "portrait-media",
                CharacterAvatar {
                    image_url: c.image_url.clone(),
                    alias: c.alias.clone(),
                    size: "portrait".to_string(),
                }
                div { class: "portrait-shade" }
            }
            span { class: "chip chip-floating {chip}", "{chip_label}" }
            div {
                class: "portrait-actions",
                FavoriteButton { character: c.clone() }
                RosterPicker { character: c.clone() }
            }
            div {
                class: "portrait-info",
                h3 { class: "portrait-name", "{c.alias}" }
                p { class: "portrait-sub", "{c.real_name}" }
            }
        }
    }
}
