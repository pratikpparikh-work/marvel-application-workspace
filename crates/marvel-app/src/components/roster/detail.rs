use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::api::types::{CharacterQuery, CharacterSummary};
use crate::app::Route;
use crate::components::character::card::CharacterCard;
use crate::components::common::{CharacterAvatar, EmptyState, SkeletonGrid};
use crate::hooks::{use_api_client, use_auth};
use crate::stores::library_store::use_library;
use crate::util::sleep_ms;

#[derive(Props, Clone, PartialEq)]
pub struct RosterDetailProps {
    pub id: String,
}

fn go(route: Route) {
    if let Some(r) = root_router() {
        let _ = r.push(route);
    }
}

#[component]
pub fn RosterDetail(props: RosterDetailProps) -> Element {
    let auth = use_auth();
    if !auth
        .as_ref()
        .map(|a| a.store.read().is_authenticated())
        .unwrap_or(false)
    {
        go(Route::Login {});
        return rsx! { SkeletonGrid {} };
    }

    let api = use_api_client();
    let library = use_library();
    let mut renaming = use_signal(|| false);
    let mut draft = use_signal(String::new);
    let mut query = use_signal(String::new);

    let suggestions = use_resource(move || {
        let client = api.map(|a| a.read().clone());
        let q = query.read().trim().to_string();
        async move {
            if q.is_empty() {
                return Vec::new();
            }
            sleep_ms(200).await;
            let Some(client) = client else {
                return Vec::new();
            };
            let req = CharacterQuery {
                page: 1,
                limit: 8,
                search: Some(q),
                ..Default::default()
            };
            client
                .search_characters(&req)
                .await
                .map(|p| p.data.into_iter().map(CharacterSummary::from).collect())
                .unwrap_or_default()
        }
    });

    let Some(lib) = library else {
        return rsx! { SkeletonGrid {} };
    };
    let id = props.id.clone();
    let roster = lib.roster(&id).filter(|r| !lib.is_hidden(&r.id));
    let loaded = *lib.loaded.read();

    let Some(roster) = roster else {
        if !loaded {
            return rsx! { section { class: "page", div { class: "hero-banner is-loading compact" } SkeletonGrid { count: 4 } } };
        }
        return rsx! {
            section {
                class: "page",
                EmptyState {
                    icon: "☰".to_string(),
                    title: "Roster not found".to_string(),
                    message: "It may have been deleted.".to_string(),
                    action_label: Some("Back to rosters".to_string()),
                    on_action: move |_| go(Route::RosterList {}),
                }
            }
        };
    };

    let members: Vec<CharacterSummary> = roster
        .characters
        .iter()
        .filter(|c| !lib.is_hidden(&c.id))
        .cloned()
        .collect();
    let member_ids: Vec<String> = members.iter().map(|c| c.id.clone()).collect();
    let count = members.len();
    let found: Vec<CharacterSummary> = suggestions
        .read()
        .clone()
        .unwrap_or_default()
        .into_iter()
        .filter(|c| !member_ids.contains(&c.id) && !lib.is_hidden(&c.id))
        .collect();
    let searching = !query.read().trim().is_empty();
    let search_pending = searching && suggestions.read().is_none();

    let rid_rename = roster.id.clone();
    let rid_rename_blur = roster.id.clone();
    let rid_delete = roster.id.clone();
    let current_name = roster.name.clone();
    let current_name_click = roster.name.clone();

    let mut commit_rename = move |rid: String| {
        let value = draft.read().clone();
        lib.rename_roster(rid, value);
        renaming.set(false);
    };

    rsx! {
        section {
            class: "page roster-detail",
            div {
                class: "hero-banner compact",
                div { class: "hero-banner-shade" }
                button {
                    class: "btn btn-ghost back-link",
                    onclick: move |_| go(Route::RosterList {}),
                    "← Rosters"
                }
                div {
                    class: "hero-banner-content",
                    div {
                        class: "hero-heading",
                        span { class: "chip chip-neutral", if count == 1 {"Roster · 1 member"} else {"Roster · {count} members"} }
                        if *renaming.read() {
                            input {
                                class: "title-input",
                                value: "{draft}",
                                aria_label: "Roster name",
                                autofocus: true,
                                onmounted: move |e| async move {
                                    let _ = e.set_focus(true).await;
                                },
                                oninput: move |e| draft.set(e.value()),
                                onkeydown: move |e: KeyboardEvent| {
                                    match e.key().to_string().as_str() {
                                        "Enter" => commit_rename(rid_rename.clone()),
                                        "Escape" => renaming.set(false),
                                        _ => {}
                                    }
                                },
                                onblur: move |_| {
                                    if *renaming.peek() {
                                        commit_rename(rid_rename_blur.clone());
                                    }
                                },
                            }
                        } else {
                            h1 {
                                class: "hero-title editable",
                                title: "Click to rename",
                                tabindex: "0",
                                onclick: move |_| {
                                    draft.set(current_name_click.clone());
                                    renaming.set(true);
                                },
                                "{current_name}"
                                span { class: "edit-hint", "✎" }
                            }
                        }
                        p { class: "hero-subtitle", "Click the name to rename. Removing someone can be undone." }
                    }
                    div {
                        class: "hero-actions",
                        button {
                            class: "btn btn-ghost btn-danger-text",
                            onclick: move |_| {
                                lib.delete_roster(rid_delete.clone());
                                go(Route::RosterList {});
                            },
                            "Delete roster"
                        }
                    }
                }
            }
            div {
                class: "quick-add",
                div {
                    class: "search-field",
                    span { class: "search-icon", "+" }
                    input {
                        class: "form-input",
                        r#type: "search",
                        placeholder: "Quick add: type a name to add a character…",
                        aria_label: "Search characters to add",
                        value: "{query}",
                        oninput: move |e| query.set(e.value()),
                        onkeydown: move |e: KeyboardEvent| {
                            if e.key().to_string() == "Escape" {
                                query.set(String::new());
                            }
                        },
                    }
                }
                if searching {
                    div {
                        class: "picker-backdrop",
                        onclick: move |_| query.set(String::new()),
                    }
                    div {
                        class: "suggestions",
                        if search_pending {
                            div { class: "suggestion-empty", "Searching…" }
                        } else if found.is_empty() {
                            div { class: "suggestion-empty", "No one else matches. Try the ⌘K palette to import from the Superhero API." }
                        } else {
                            for c in found {
                                {
                                    let rid = roster.id.clone();
                                    let ch = c.clone();
                                    rsx! {
                                        button {
                                            key: "{c.id}",
                                            class: "suggestion",
                                            onclick: move |_| {
                                                lib.add_to_roster(rid.clone(), ch.clone());
                                            },
                                            CharacterAvatar {
                                                image_url: c.image_url.clone(),
                                                alias: c.alias.clone(),
                                                size: "sm".to_string(),
                                            }
                                            span { class: "suggestion-name", "{c.alias}" }
                                            span { class: "suggestion-sub", "{c.real_name}" }
                                            span { class: "suggestion-add", "Add" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if members.is_empty() {
                EmptyState {
                    icon: "✦".to_string(),
                    title: "This roster is empty".to_string(),
                    message: "Use quick add above, or press + on any character card.".to_string(),
                    action_label: Some("Browse characters".to_string()),
                    on_action: move |_| go(Route::CharacterList {}),
                }
            } else {
                div {
                    class: "gallery",
                    for c in members {
                        {
                            let rid = roster.id.clone();
                            let ch = c.clone();
                            rsx! {
                                div {
                                    key: "{c.id}",
                                    class: "member",
                                    CharacterCard { character: c.clone() }
                                    button {
                                        class: "btn btn-ghost member-remove",
                                        onclick: move |_| lib.remove_from_roster(rid.clone(), ch.clone()),
                                        "Remove"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
