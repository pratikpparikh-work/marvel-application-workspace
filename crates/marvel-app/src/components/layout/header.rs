use dioxus::prelude::*;

use crate::app::Route;
use crate::components::common::ThemeSwitcher;
use crate::hooks::use_auth;
use crate::stores::auth_store::AuthStore;
use crate::stores::ui_store::use_ui;

const NAV: [(&str, &str); 6] = [
    ("characters", "Characters"),
    ("teams", "Teams"),
    ("powers", "Powers"),
    ("favorites", "Favorites"),
    ("rosters", "Rosters"),
    ("releases", "Releases"),
];

fn nav_route(key: &str) -> Route {
    match key {
        "teams" => Route::TeamList {},
        "powers" => Route::PowerList {},
        "favorites" => Route::FavoriteList {},
        "rosters" => Route::RosterList {},
        "releases" => {
            crate::components::calendar::default_calendar_route(crate::calendar::CalendarView::Week)
        }
        _ => Route::CharacterList {},
    }
}

fn section_of(route: &Route) -> &'static str {
    match route {
        Route::TeamList {} | Route::TeamDetail { .. } => "teams",
        Route::PowerList {} => "powers",
        Route::FavoriteList {} => "favorites",
        Route::RosterList {} | Route::RosterDetail { .. } => "rosters",
        Route::CalendarPage { .. } => "releases",
        _ => "characters",
    }
}

#[component]
pub fn Header() -> Element {
    let auth = use_auth();
    let ui = use_ui();
    let router = router();
    let route = use_route::<Route>();
    let active = section_of(&route);
    let api = crate::hooks::use_api_client();
    let health = use_resource(move || {
        let client = api.map(|a| a.read().clone());
        async move {
            match client {
                Some(c) => c.health().await.ok(),
                None => None,
            }
        }
    });
    let releases_enabled = health
        .read()
        .clone()
        .flatten()
        .and_then(|h| h.get("releases")?.get("enabled")?.as_bool())
        .unwrap_or(true);
    let user_email = auth
        .as_ref()
        .and_then(|a| a.store.read().user.as_ref().map(|u| u.email.clone()));
    let authenticated = auth
        .as_ref()
        .map(|a| a.store.read().is_authenticated())
        .unwrap_or(false);
    let initial = user_email
        .as_deref()
        .and_then(|e| e.chars().next())
        .map(|c| c.to_ascii_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string());

    rsx! {
        header {
            class: "header",
            button {
                class: "brand",
                onclick: move |_| {
                    let _ = router.push(Route::CharacterList {});
                },
                span { class: "brand-mark", "M" }
                span { class: "brand-name", "Marvel" span { class: "brand-sub", "Character Manager" } }
            }
            nav {
                class: "nav",
                aria_label: "Main",
                for (key, label) in NAV.into_iter().filter(|(k, _)| releases_enabled || *k != "releases") {
                    a {
                        key: "{key}",
                        class: if active == key { "nav-link is-active" } else { "nav-link" },
                        aria_current: if active == key { "page" } else { "false" },
                        href: "#",
                        onclick: move |e: MouseEvent| {
                            e.prevent_default();
                            let _ = router.push(nav_route(key));
                        },
                        "{label}"
                    }
                }
            }
            div {
                class: "header-tools",
                button {
                    class: "search-trigger compact",
                    title: "Search (⌘K or /)",
                    onclick: move |_| {
                        if let Some(mut ui) = ui {
                            ui.write().palette_open = true;
                        }
                    },
                    span { class: "search-icon", "⌕" }
                    span { class: "search-label", "Search" }
                    kbd { "⌘K" }
                }
                ThemeSwitcher { compact: Some(true) }
                button {
                    class: "icon-btn",
                    title: "Keyboard shortcuts (?)",
                    aria_label: "Keyboard shortcuts",
                    onclick: move |_| {
                        if let Some(mut ui) = ui {
                            ui.write().shortcuts_open = true;
                        }
                    },
                    "?"
                }
                if authenticated {
                    div {
                        class: "user-chip",
                        title: user_email.clone().unwrap_or_default(),
                        span { class: "user-avatar", "{initial}" }
                        button {
                            class: "btn btn-ghost btn-sm",
                            onclick: move |_| {
                                let Some(a) = auth.as_ref() else {
                                    let _ = router.push(Route::Login {});
                                    return;
                                };
                                let mut store = a.store;
                                let mut api_client = a.api_client;
                                let client = api_client.read().clone();
                                spawn(async move {
                                    let _ = client.logout().await;
                                    store.with_mut(|s| s.logout());
                                    api_client.with_mut(|a| a.clear_token());
                                    AuthStore::clear_token();
                                    let _ = router.push(Route::Login {});
                                });
                            },
                            "Sign out"
                        }
                    }
                }
            }
        }
    }
}
