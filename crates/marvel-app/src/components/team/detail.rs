use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::api::types::{CharacterQuery, CharacterSummary};
use crate::app::Route;
use crate::components::character::card::CharacterCard;
use crate::components::common::{EmptyState, SkeletonGrid};
use crate::hooks::{use_api_client, use_auth};
use crate::stores::library_store::use_library;

#[derive(Props, Clone, PartialEq)]
pub struct TeamDetailProps {
    pub id: String,
}

fn go(route: Route) {
    if let Some(r) = root_router() {
        let _ = r.push(route);
    }
}

#[component]
pub fn TeamDetail(props: TeamDetailProps) -> Element {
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
    let mut id_sig = use_signal(|| props.id.clone());
    if *id_sig.peek() != props.id {
        id_sig.set(props.id.clone());
    }

    let team = use_resource(move || {
        let client = api.map(|a| a.read().clone());
        let id = id_sig.read().clone();
        async move {
            match client {
                Some(c) => c.get_team(&id).await,
                None => Err("Not signed in".to_string()),
            }
        }
    });

    let members = use_resource(move || {
        let client = api.map(|a| a.read().clone());
        let id = id_sig.read().clone();
        async move {
            let query = CharacterQuery {
                page: 1,
                limit: 100,
                team_id: Some(id),
                ..Default::default()
            };
            match client {
                Some(c) => c.search_characters(&query).await.map(|p| {
                    p.data
                        .into_iter()
                        .map(CharacterSummary::from)
                        .collect::<Vec<_>>()
                }),
                None => Err("Not signed in".to_string()),
            }
        }
    });

    let team_state = team.read().clone();
    let member_state = members.read().clone();

    let Some(team_result) = team_state else {
        return rsx! {
            section { class: "page", div { class: "hero-banner is-loading compact" } SkeletonGrid { count: 4 } }
        };
    };
    let t = match team_result {
        Ok(t) => t,
        Err(err) => {
            return rsx! {
                section {
                    class: "page",
                    EmptyState {
                        icon: "⚠".to_string(),
                        title: "Couldn't load this team".to_string(),
                        message: err,
                        action_label: Some("Back to teams".to_string()),
                        on_action: move |_| go(Route::TeamList {}),
                    }
                }
            }
        }
    };

    rsx! {
        section {
            class: "page team-detail",
            div {
                class: "hero-banner compact",
                div { class: "hero-banner-shade" }
                button {
                    class: "btn btn-ghost back-link",
                    onclick: move |_| go(Route::TeamList {}),
                    "← Teams"
                }
                div {
                    class: "hero-banner-content",
                    div {
                        class: "hero-heading",
                        span { class: "chip chip-neutral", "Team" }
                        h1 { class: "hero-title", "{t.name}" }
                        if let Some(desc) = t.description.as_ref().filter(|d| !d.trim().is_empty()) {
                            p { class: "hero-subtitle", "{desc}" }
                        }
                    }
                }
            }
            h2 { class: "section-title", "Members" }
            match member_state {
                None => rsx! { SkeletonGrid { count: 4 } },
                Some(Err(err)) => rsx! { p { class: "text-muted", "{err}" } },
                Some(Ok(list)) => {
                    let list: Vec<_> = list
                        .into_iter()
                        .filter(|c| library.map(|l| !l.is_hidden(&c.id)).unwrap_or(true))
                        .collect();
                    if list.is_empty() {
                        rsx! { p { class: "text-muted", "No characters are affiliated with this team yet." } }
                    } else {
                        rsx! {
                            div {
                                class: "gallery",
                                for c in list {
                                    CharacterCard { key: "{c.id}", character: c.clone() }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
