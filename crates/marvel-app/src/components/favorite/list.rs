use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::app::Route;
use crate::components::character::card::CharacterCard;
use crate::components::common::{EmptyState, SkeletonGrid};
use crate::hooks::use_auth;
use crate::stores::library_store::use_library;

#[component]
pub fn FavoriteList() -> Element {
    let auth = use_auth();
    if !auth
        .as_ref()
        .map(|a| a.store.read().is_authenticated())
        .unwrap_or(false)
    {
        if let Some(r) = root_router() {
            let _ = r.push(Route::Login {});
        }
        return rsx! { SkeletonGrid {} };
    }

    let library = use_library();
    let loaded = library.map(|l| *l.loaded.read()).unwrap_or(true);
    let favorites = library
        .map(|l| {
            l.favorite_items
                .read()
                .iter()
                .filter(|c| !l.is_hidden(&c.id))
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let count = favorites.len();

    rsx! {
        section {
            class: "page favorite-list",
            header {
                class: "page-header",
                div {
                    h1 { class: "page-title", "Favorites" }
                    p {
                        class: "page-subtitle",
                        if count == 1 { "1 character you love" } else { "{count} characters you love" }
                    }
                }
            }
            if !loaded {
                SkeletonGrid { count: 8 }
            } else if favorites.is_empty() {
                EmptyState {
                    icon: "♡".to_string(),
                    title: "No favorites yet".to_string(),
                    message: "Tap the heart on any character card and they'll be waiting for you here.".to_string(),
                    action_label: Some("Browse characters".to_string()),
                    on_action: move |_| {
                        if let Some(r) = root_router() {
                            let _ = r.push(Route::CharacterList {});
                        }
                    },
                    hint: Some("Shortcut: g then c opens Characters".to_string()),
                }
            } else {
                div {
                    class: "gallery",
                    for c in favorites {
                        CharacterCard { key: "{c.id}", character: c.clone() }
                    }
                }
            }
        }
    }
}
