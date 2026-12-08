use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::app::Route;
use crate::hooks::use_auth;

#[derive(Props, Clone, PartialEq)]
pub struct RequireAuthProps {
    pub children: Element,
}

#[component]
pub fn RequireAuth(props: RequireAuthProps) -> Element {
    let auth = use_auth();
    let authenticated = auth
        .as_ref()
        .map(|a| a.store.read().is_authenticated())
        .unwrap_or(false);

    if !authenticated {
        if let Some(r) = root_router() {
            let _ = r.push(Route::Login {});
        }
        return rsx! {
            div {
                class: "text-center mt-4",
                "Redirecting to login..."
            }
        };
    }

    rsx! { {props.children} }
}
