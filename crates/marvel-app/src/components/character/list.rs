use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::app::Route;
use crate::components::character::card::CharacterCard;
use crate::components::common::{EmptyState, Pagination};
use crate::hooks::use_auth;
use crate::hooks::use_characters_paginated;

#[component]
pub fn CharacterList() -> Element {
    let auth = use_auth();
    if !auth
        .as_ref()
        .map(|a| a.store.read().is_authenticated())
        .unwrap_or(false)
    {
        if let Some(r) = root_router() {
            let _ = r.push(Route::Login {});
        }
        return rsx! { div { class: "text-center mt-4", "Redirecting to login..." } };
    }

    let mut page = use_signal(|| 1usize);
    let (characters, loading, error, paginated, _refresh) = use_characters_paginated(page, 20);

    let total_pages = paginated
        .read()
        .as_ref()
        .map(|p| p.total_pages())
        .unwrap_or(0);

    let skeleton_items: Vec<usize> = (0..6).collect();

    let on_toggle = EventHandler::new(|_: ()| {});

    rsx! {
        div {
            class: "character-list",
            h2 { "Characters" }
            if *loading.read() {
                if characters.read().is_empty() {
                    div { class: "grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4" }
                    {skeleton_items.iter().map(|i| rsx! {
                        div { key: "{i}", class: "skeleton-card" }
                    })}
                } else {
                    div {
                        class: "grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4 opacity-50 pointer-events-none",
                        {characters.read().iter().map(|c| rsx! {
                            CharacterCard {
                                key: "{c.id}",
                                character: c.clone(),
                                is_favorite: false,
                                on_favorite_toggled: on_toggle,
                            }
                        })}
                    }
                }
            } else if let Some(err) = error.read().as_ref() {
                EmptyState {
                    title: "Error Loading Characters".to_string(),
                    message: err.clone(),
                    action_label: None,
                    on_action: move |_| {},
                }
            } else if characters.read().is_empty() {
                EmptyState {
                    title: "No Characters Found".to_string(),
                    message: "There are no characters in the database yet.".to_string(),
                    action_label: None,
                    on_action: move |_| {},
                }
            } else {
                div { class: "grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4" }
                {characters.read().iter().map(|c| rsx! {
                    CharacterCard {
                        key: "{c.id}",
                        character: c.clone(),
                        is_favorite: false,
                        on_favorite_toggled: on_toggle,
                    }
                })}
            }
            if total_pages > 1 {
                Pagination {
                    current_page: *page.read(),
                    total_pages: total_pages as usize,
                    disabled: *loading.read(),
                    on_page_change: move |new_page: usize| page.set(new_page),
                }
            }
        }
    }
}
