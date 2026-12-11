use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::app::Route;
use crate::components::common::{EmptyState, SkeletonGrid};
use crate::components::roster::card::RosterCard;
use crate::hooks::use_auth;
use crate::stores::library_store::use_library;

#[component]
pub fn RosterList() -> Element {
    let auth = use_auth();
    if !auth
        .as_ref()
        .map(|a| a.store.read().is_authenticated())
        .unwrap_or(false)
    {
        if let Some(r) = root_router() {
            let _ = r.push(Route::Login {});
        }
        return rsx! { SkeletonGrid { variant: "tile".to_string() } };
    }

    let library = use_library();
    let mut name = use_signal(String::new);
    let loaded = library.map(|l| *l.loaded.read()).unwrap_or(true);
    let rosters: Vec<_> = library
        .map(|l| {
            l.rosters
                .read()
                .iter()
                .filter(|r| !l.is_hidden(&r.id))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let count = rosters.len();

    let mut create = move || {
        let value = name.read().trim().to_string();
        if value.is_empty() {
            return;
        }
        if let Some(l) = library {
            l.create_roster(value, None);
        }
        name.set(String::new());
    };

    rsx! {
        section {
            class: "page roster-list",
            header {
                class: "page-header",
                div {
                    h1 { class: "page-title", "Rosters" }
                    p { class: "page-subtitle", "Build your own squads. {count} so far." }
                }
            }
            form {
                class: "inline-create",
                onsubmit: move |e: FormEvent| {
                    e.prevent_default();
                    create();
                },
                input {
                    class: "form-input",
                    placeholder: "Name a new roster, e.g. Street Level Heroes",
                    aria_label: "New roster name",
                    value: "{name}",
                    oninput: move |e| name.set(e.value()),
                }
                button {
                    class: "btn btn-primary",
                    r#type: "submit",
                    disabled: name.read().trim().is_empty(),
                    "+ Create"
                }
            }
            if !loaded {
                SkeletonGrid { count: 6, variant: "tile".to_string() }
            } else if rosters.is_empty() {
                EmptyState {
                    icon: "☰".to_string(),
                    title: "No rosters yet".to_string(),
                    message: "Name one above, or use the + button on any character card to start a roster with them.".to_string(),
                    action_label: Some("Browse characters".to_string()),
                    on_action: move |_| {
                        if let Some(r) = root_router() {
                            let _ = r.push(Route::CharacterList {});
                        }
                    },
                }
            } else {
                div {
                    class: "tile-grid",
                    for r in rosters {
                        RosterCard { key: "{r.id}", roster: r.clone() }
                    }
                }
            }
        }
    }
}
