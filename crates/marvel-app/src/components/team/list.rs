use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::app::Route;
use crate::components::common::{EmptyState, Pagination, SkeletonGrid};
use crate::components::team::card::TeamCard;
use crate::hooks::{use_auth, use_teams_paginated};

#[component]
pub fn TeamList() -> Element {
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

    let mut page = use_signal(|| 1usize);
    let (teams, loading, error, paginated, mut refresh) = use_teams_paginated(page, 24);

    let total_pages = paginated
        .read()
        .as_ref()
        .map(|p| p.total_pages())
        .unwrap_or(0);
    let total = paginated.read().as_ref().map(|p| p.total).unwrap_or(0);

    rsx! {
        section {
            class: "page team-list",
            header {
                class: "page-header",
                div {
                    h1 { class: "page-title", "Teams" }
                    p { class: "page-subtitle", "{total} teams and affiliations" }
                }
            }
            if *loading.read() && teams.read().is_empty() {
                SkeletonGrid { count: 6, variant: "tile".to_string() }
            } else if let Some(err) = error.read().clone() {
                EmptyState {
                    icon: "⚠".to_string(),
                    title: "Couldn't load teams".to_string(),
                    message: err,
                    action_label: Some("Try again".to_string()),
                    on_action: move |_| refresh(),
                }
            } else if teams.read().is_empty() {
                EmptyState {
                    icon: "⚑".to_string(),
                    title: "No teams yet".to_string(),
                    message: "Teams appear here as characters with an affiliation are synced.".to_string(),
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
                    for t in teams.read().iter().cloned() {
                        TeamCard { key: "{t.id}", team: t }
                    }
                }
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
