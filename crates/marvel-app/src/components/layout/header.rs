use dioxus::prelude::*;

use crate::app::Route;
use crate::components::common::ThemeSwitcher;
use crate::hooks::use_auth;
use crate::stores::auth_store::AuthStore;

#[component]
pub fn Header() -> Element {
    let auth = use_auth();
    let router = router();
    let authenticated = auth
        .as_ref()
        .map(|a| a.store.read().is_authenticated())
        .unwrap_or(false);

    rsx! {
        header {
            class: "header",
            h1 { class: "nav-brand", "Marvel Character Manager" }
            nav {
                class: "nav",
                a {
                    class: "nav-link",
                    onclick: move |_| {
                        let _ = router.push(Route::CharacterList {});
                    },
                    "Characters"
                }
                a {
                    class: "nav-link",
                    onclick: move |_| {
                        let _ = router.push(Route::TeamList {});
                    },
                    "Teams"
                }
                a {
                    class: "nav-link",
                    onclick: move |_| {
                        let _ = router.push(Route::PowerList {});
                    },
                    "Powers"
                }
                a {
                    class: "nav-link",
                    onclick: move |_| {
                        let _ = router.push(Route::FavoriteList {});
                    },
                    "Favorites"
                }
                a {
                    class: "nav-link",
                    onclick: move |_| {
                        let _ = router.push(Route::RosterList {});
                    },
                    "Rosters"
                }
                ThemeSwitcher { compact: Some(true) }
                if authenticated {
                    a {
                        class: "nav-link",
                        onclick: move |_| {
                            if let Some(a) = auth.as_ref() {
                                let mut store = a.store;
                                let mut api_client = a.api_client;
                                store.with_mut(|s| s.logout());
                                api_client.with_mut(|a| a.clear_token());
                                AuthStore::clear_token();
                            }
                            let _ = router.push(Route::Login {});
                        },
                        "Logout"
                    }
                }
            }
        }
    }
}
