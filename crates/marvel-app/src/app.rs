#![allow(unreachable_code)]

use dioxus::prelude::*;
use manganis::{Asset, AssetOptions};

use crate::components::auth::{Login, Register};
use crate::components::calendar::CalendarPage;
use crate::components::character::{CharacterDetail, CharacterList};
use crate::components::common::{ToastProvider, ToastViewport};
use crate::components::favorite::FavoriteList;
use crate::components::home::HomePage;
use crate::components::layout::MainLayout;
use crate::components::power::PowerList;
use crate::components::roster::{RosterDetail, RosterList};
use crate::components::team::{TeamDetail, TeamList};
use crate::stores::auth_store::AuthStoreProvider;
use crate::stores::library_store::LibraryProvider;
use crate::stores::ui_store::UIStoreProvider;

#[allow(unreachable_code)]
#[derive(Routable, Clone, PartialEq, Debug)]
pub enum Route {
    #[route("/")]
    HomePage {},
    #[route("/login")]
    Login {},
    #[route("/register")]
    Register {},
    #[layout(MainLayout)]
    #[route("/characters")]
    CharacterList {},
    #[route("/characters/:id")]
    CharacterDetail { id: String },
    #[route("/teams")]
    TeamList {},
    #[route("/teams/:id")]
    TeamDetail { id: String },
    #[route("/powers")]
    PowerList {},
    #[route("/favorites")]
    FavoriteList {},
    #[route("/rosters")]
    RosterList {},
    #[route("/rosters/:id")]
    RosterDetail { id: String },
    #[route("/calendar?:view&:date&:start&:end&:tab&:variants&:character")]
    CalendarPage {
        view: String,
        date: String,
        start: String,
        end: String,
        tab: String,
        variants: String,
        character: String,
    },
}

static MAIN_CSS: Asset = asset!(
    "/assets/css/main.css",
    AssetOptions::css().with_preload(true)
);

#[component]
fn AppStylesheet() -> Element {
    rsx! { document::Stylesheet { href: MAIN_CSS } }
}

#[component]
pub fn App() -> Element {
    rsx! {
        AppStylesheet {}
        UIStoreProvider {
            AuthStoreProvider {
                ToastProvider {
                    LibraryProvider {
                        Router::<Route> {}
                        ToastViewport {}
                    }
                }
            }
        }
    }
}
