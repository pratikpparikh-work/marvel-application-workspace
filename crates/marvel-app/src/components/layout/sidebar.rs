use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::app::Route;

#[component]
pub fn Sidebar() -> Element {
    rsx! {
        aside {
            class: "sidebar",
            ul { class: "sidebar-nav" }
            li {
                a {
                    class: "nav-link",
                    onclick: move |_| {
                        if let Some(r) = root_router() {
                            let _ = r.push(Route::CharacterList {});
                        }
                    },
                    "Characters"
                }
            }
            li {
                a {
                    class: "nav-link",
                    onclick: move |_| {
                        if let Some(r) = root_router() {
                            let _ = r.push(Route::TeamList {});
                        }
                    },
                    "Teams"
                }
            }
            li {
                a {
                    class: "nav-link",
                    onclick: move |_| {
                        if let Some(r) = root_router() {
                            let _ = r.push(Route::PowerList {});
                        }
                    },
                    "Powers"
                }
            }
            li {
                a {
                    class: "nav-link",
                    onclick: move |_| {
                        if let Some(r) = root_router() {
                            let _ = r.push(Route::FavoriteList {});
                        }
                    },
                    "Favorites"
                }
            }
            li {
                a {
                    class: "nav-link",
                    onclick: move |_| {
                        if let Some(r) = root_router() {
                            let _ = r.push(Route::RosterList {});
                        }
                    },
                    "Rosters"
                }
            }
            li {
                a {
                    class: "nav-link",
                    onclick: move |_| {
                        if let Some(r) = root_router() {
                            let _ = r.push(crate::components::calendar::default_calendar_route(
                                crate::calendar::CalendarView::Week,
                            ));
                        }
                    },
                    "Releases"
                }
            }
        }
    }
}
