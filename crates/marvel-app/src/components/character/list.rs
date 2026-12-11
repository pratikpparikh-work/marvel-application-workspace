use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::api::types::{CharacterQuery, CharacterSummary, Paginated};
use crate::app::Route;
use crate::components::character::card::CharacterCard;
use crate::components::common::{EmptyState, Pagination, SkeletonGrid};
use crate::hooks::{use_api_client, use_auth};
use crate::stores::library_store::use_library;
use crate::stores::ui_store::use_ui;
use crate::util::sleep_ms;

const PAGE_SIZE: u64 = 24;

const FILTERS: [(&str, &str); 4] = [
    ("", "All"),
    ("hero", "Heroes"),
    ("villain", "Villains"),
    ("anti_hero", "Anti-heroes"),
];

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
        return rsx! { SkeletonGrid {} };
    }

    let api = use_api_client();
    let library = use_library();
    let ui = use_ui();
    let mut page = use_signal(|| 1u64);
    let mut search = use_signal(String::new);
    let mut alignment = use_signal(String::new);
    let mut importing = use_signal(|| false);
    let mut reload = use_signal(|| 0u32);

    let results = use_resource(move || {
        let client = api.map(|a| a.read().clone());
        let query = CharacterQuery {
            page: *page.read(),
            limit: PAGE_SIZE,
            search: Some(search.read().clone()),
            alignment: Some(alignment.read().clone()),
            team_id: None,
        };
        let _ = *reload.read();
        async move {
            if query
                .search
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
            {
                sleep_ms(250).await;
            }
            match client {
                Some(c) => c
                    .search_characters(&query)
                    .await
                    .map(|p| p.map(CharacterSummary::from)),
                None => Err("Not signed in".to_string()),
            }
        }
    });

    let state = results.read().clone();
    let loading = state.is_none();
    let data: Option<Paginated<CharacterSummary>> = state.as_ref().and_then(|r| r.clone().ok());
    let error = state.as_ref().and_then(|r| r.clone().err());
    let total = data.as_ref().map(|p| p.total).unwrap_or(0);
    let total_pages = data.as_ref().map(|p| p.total_pages()).unwrap_or(0);
    let characters: Vec<CharacterSummary> = data
        .map(|p| p.data)
        .unwrap_or_default()
        .into_iter()
        .filter(|c| library.map(|l| !l.is_hidden(&c.id)).unwrap_or(true))
        .collect();
    let query_text = search.read().trim().to_string();
    let current_alignment = alignment.read().clone();

    let mut import = move |_: ()| {
        let q = search.read().trim().to_string();
        if q.is_empty() {
            return;
        }
        let Some(client) = api.map(|a| a.read().clone()) else {
            return;
        };
        importing.set(true);
        spawn(async move {
            match client.sync_search(&q).await {
                Ok(found) if found.is_empty() => crate::components::common::notify(
                    format!("The Superhero API has no match for \"{q}\""),
                    crate::components::common::ToastType::Info,
                ),
                Ok(found) => {
                    crate::components::common::notify(
                        format!("Imported {} character(s) for \"{q}\"", found.len()),
                        crate::components::common::ToastType::Success,
                    );
                    reload.with_mut(|n| *n += 1);
                }
                Err(e) => crate::components::common::notify(
                    format!("Superhero API search failed: {e}"),
                    crate::components::common::ToastType::Error,
                ),
            }
            importing.set(false);
        });
    };

    rsx! {
        section {
            class: "page character-list",
            header {
                class: "page-header",
                div {
                    h1 { class: "page-title", "Characters" }
                    p {
                        class: "page-subtitle",
                        if loading { "Loading the roster of legends…" } else { "{total} characters in your universe" }
                    }
                }
                button {
                    class: "search-trigger",
                    onclick: move |_| {
                        if let Some(mut ui) = ui {
                            ui.write().palette_open = true;
                        }
                    },
                    span { "Search everything" }
                    kbd { "⌘K" }
                }
            }
            div {
                class: "toolbar",
                div {
                    class: "search-field",
                    span { class: "search-icon", "⌕" }
                    input {
                        class: "form-input",
                        r#type: "search",
                        placeholder: "Filter by name…",
                        aria_label: "Filter characters by name",
                        value: "{search}",
                        oninput: move |e| {
                            search.set(e.value());
                            page.set(1);
                        },
                    }
                }
                div {
                    class: "segmented",
                    role: "group",
                    aria_label: "Filter by alignment",
                    for (value, label) in FILTERS {
                        button {
                            key: "{value}",
                            class: if current_alignment == value { "segment is-active" } else { "segment" },
                            aria_pressed: "{current_alignment == value}",
                            onclick: move |_| {
                                alignment.set(value.to_string());
                                page.set(1);
                            },
                            "{label}"
                        }
                    }
                }
            }
            if loading {
                SkeletonGrid { count: 12 }
            } else if let Some(err) = error {
                EmptyState {
                    icon: "⚠".to_string(),
                    title: "Couldn't load characters".to_string(),
                    message: err,
                    action_label: Some("Try again".to_string()),
                    on_action: move |_| reload.with_mut(|n| *n += 1),
                }
            } else if characters.is_empty() && !query_text.is_empty() {
                EmptyState {
                    icon: "⌕".to_string(),
                    title: format!("No local match for \"{query_text}\""),
                    message: "Pull them in from the Superhero API and they'll show up here.".to_string(),
                    action_label: Some(if *importing.read() { "Searching…".to_string() } else { "Search the Superhero API".to_string() }),
                    on_action: move |_| import(()),
                }
            } else if characters.is_empty() {
                EmptyState {
                    icon: "✦".to_string(),
                    title: "No characters here yet".to_string(),
                    message: "Try another filter, or search the Superhero API to import some.".to_string(),
                    action_label: Some("Show everyone".to_string()),
                    on_action: move |_| {
                        alignment.set(String::new());
                        search.set(String::new());
                    },
                    hint: Some("Tip: press ⌘K or / to search from anywhere".to_string()),
                }
            } else {
                div {
                    class: "gallery",
                    for c in characters {
                        CharacterCard { key: "{c.id}", character: c.clone() }
                    }
                }
            }
            if total_pages > 1 {
                Pagination {
                    current_page: *page.read() as usize,
                    total_pages: total_pages as usize,
                    disabled: loading,
                    on_page_change: move |new_page: usize| page.set(new_page as u64),
                }
            }
        }
    }
}
