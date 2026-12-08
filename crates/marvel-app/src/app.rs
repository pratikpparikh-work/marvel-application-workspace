#![allow(unreachable_code)]

use dioxus::prelude::*;
use manganis::{Asset, AssetOptions};

use crate::components::auth::{Login, Register};
use crate::components::character::{CharacterDetail, CharacterList};
use crate::components::common::ToastProvider;
use crate::components::favorite::FavoriteList;
use crate::components::home::HomePage;
use crate::components::layout::MainLayout;
use crate::components::power::PowerList;
use crate::components::roster::{RosterDetail, RosterList};
use crate::components::team::TeamList;
use crate::stores::auth_store::AuthStoreProvider;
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
    #[route("/powers")]
    PowerList {},
    #[route("/favorites")]
    FavoriteList {},
    #[route("/rosters")]
    RosterList {},
    #[route("/rosters/:id")]
    RosterDetail { id: String },
}

static MAIN_CSS: Asset = asset!(
    "/assets/css/main.css",
    AssetOptions::css().with_preload(true)
);

#[cfg(target_arch = "wasm32")]
#[component]
fn AppStylesheet() -> Element {
    rsx! { document::Stylesheet { href: MAIN_CSS, crossorigin: "anonymous" } }
}

#[cfg(not(target_arch = "wasm32"))]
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
                    Router::<Route> {}
                }
            }
        }
    }
}
