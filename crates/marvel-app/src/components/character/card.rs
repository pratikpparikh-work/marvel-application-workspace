use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::api::types::CharacterSummary;
use crate::app::Route;
use crate::components::common::toast::{ToastStore, ToastType};
use crate::hooks::use_api_client;

#[derive(Props, Clone, PartialEq)]
pub struct CharacterCardProps {
    pub character: CharacterSummary,
    pub is_favorite: bool,
    pub on_favorite_toggled: EventHandler<()>,
}

#[allow(clippy::clone_on_copy)]
#[component]
pub fn CharacterCard(props: CharacterCardProps) -> Element {
    let c = &props.character;
    let api_client = use_api_client();
    let toast_store = try_use_context::<Signal<ToastStore>>();

    let alignment_class = match c.alignment.as_str() {
        "hero" => "badge-hero",
        "villain" => "badge-villain",
        "anti_hero" | "antihero" | "anti-hero" => "badge-anti-hero",
        _ => "badge",
    };

    let status_class = match c.status.as_str() {
        "active" => "badge-status-active",
        "retired" => "badge-status-retired",
        "deceased" => "badge-status-deceased",
        _ => "badge",
    };

    let character_id = c.id.clone();
    let client = api_client.as_ref().map(|c| c.read().clone());
    let toast = toast_store.clone();
    let char_id = c.id.clone();
    let is_favorited = props.is_favorite;
    let on_toggled = props.on_favorite_toggled.clone();

    let toggle_favorite = move |e: MouseEvent| {
        e.stop_propagation();
        let cid = character_id.clone();
        let c = client.clone();
        let t = toast.clone();
        let toggled = is_favorited;
        let cb = on_toggled.clone();
        spawn(async move {
            if let Some(api) = c {
                if toggled {
                    match api.remove_favorite(&cid).await {
                        Ok(_) => {
                            if let Some(mut t) = t.clone() {
                                t.with_mut(|s| {
                                    s.add(
                                        "Removed from favorites!".to_string(),
                                        ToastType::Success,
                                        Some(3000),
                                    )
                                });
                            }
                            cb.call(());
                        }
                        Err(e) => {
                            if let Some(mut t) = t.clone() {
                                t.with_mut(|s| {
                                    s.add(
                                        format!("Failed to unfavorite: {}", e),
                                        ToastType::Error,
                                        Some(5000),
                                    )
                                });
                            }
                        }
                    }
                } else {
                    match api.add_favorite(&cid).await {
                        Ok(_) => {
                            if let Some(mut t) = t.clone() {
                                t.with_mut(|s| {
                                    s.add(
                                        "Added to favorites!".to_string(),
                                        ToastType::Success,
                                        Some(3000),
                                    )
                                });
                            }
                            cb.call(());
                        }
                        Err(e) => {
                            if let Some(mut t) = t.clone() {
                                t.with_mut(|s| {
                                    s.add(
                                        format!("Failed to favorite: {}", e),
                                        ToastType::Error,
                                        Some(5000),
                                    )
                                });
                            }
                        }
                    }
                }
            }
        });
    };

    rsx! {
        div {
            class: "character-card card",
            onclick: move |_| {
                if let Some(r) = root_router() {
                    let _ = r.push(Route::CharacterDetail { id: char_id.clone() });
                }
            },
            div {
                class: "card-header",
                div {
                    class: "character-image",
                    "IMG"
                }
                h3 { "{c.alias}" }
            }
            p { class: "text-muted", "{c.real_name}" }
            div {
                class: "flex gap-2 mt-2",
                span { class: "badge {alignment_class}", "{c.alignment}" }
                span { class: "badge {status_class}", "{c.status}" }
            }
            div {
                class: "card-footer",
                button {
                    class: "btn btn-secondary btn-sm",
                    onclick: toggle_favorite,
                    if is_favorited { "★ Unfavorite" } else { "★ Favorite" }
                }
            }
        }
    }
}
