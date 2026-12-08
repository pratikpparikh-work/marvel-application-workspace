use dioxus::prelude::*;

use crate::components::layout::{Footer, Header};

#[component]
pub fn MainLayout() -> Element {
    rsx! {
        Header {}
        Outlet::<crate::app::Route> {}
        Footer {}
    }
}
