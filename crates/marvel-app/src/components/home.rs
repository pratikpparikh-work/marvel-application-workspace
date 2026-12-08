use dioxus::prelude::*;

use crate::app::Route;
use crate::hooks::use_auth;

#[component]
pub fn HomePage() -> Element {
    let router = router();
    let auth = use_auth();

    let authenticated = auth
        .as_ref()
        .map(|a| a.store.read().is_authenticated())
        .unwrap_or(false);

    if authenticated {
        let _ = router.push(Route::CharacterList {});
    } else {
        let _ = router.push(Route::Login {});
    }

    rsx! {
        div { class: "text-center mt-4", "Redirecting..." }
    }
}
