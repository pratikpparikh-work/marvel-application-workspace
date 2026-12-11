use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::app::Route;
use crate::components::common::{EmptyState, SkeletonGrid};
use crate::components::power::card::PowerCard;
use crate::hooks::use_api_client;
use crate::hooks::use_auth;

#[component]
pub fn PowerList() -> Element {
    let auth = use_auth();
    if !auth
        .as_ref()
        .map(|a| a.store.read().is_authenticated())
        .unwrap_or(false)
    {
        if let Some(r) = root_router() {
            let _ = r.push(Route::Login {});
        }
        return rsx! { div { class: "text-center mt-4", "Redirecting to login..." } };
    }

    let api_client = use_api_client();
    let mut powers = use_signal(Vec::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);

    let client = api_client.as_ref().map(|c| c.read().clone());

    {
        let c = client.clone();
        use_effect(move || {
            let c = c.clone();
            spawn(async move {
                if let Some(api) = c {
                    match api.list_powers(1, 50).await {
                        Ok(result) => powers.set(result.data),
                        Err(e) => error.set(Some(e)),
                    }
                }
                loading.set(false);
            });
        });
    }

    rsx! {
        section {
            class: "page power-list",
            header {
                class: "page-header",
                div {
                    h1 { class: "page-title", "Powers" }
                    p { class: "page-subtitle", "Abilities and power stats across your universe" }
                }
            }
            if *loading.read() {
                SkeletonGrid { count: 6, variant: "tile".to_string() }
            } else if let Some(err) = error.read().clone() {
                EmptyState {
                    icon: "⚠".to_string(),
                    title: "Couldn't load powers".to_string(),
                    message: err,
                }
            } else if powers.read().is_empty() {
                EmptyState {
                    icon: "⚡".to_string(),
                    title: "No powers yet".to_string(),
                    message: "Powers appear as characters are synced from the Superhero API.".to_string(),
                }
            } else {
                div {
                    class: "tile-grid",
                    for p in powers.read().iter().cloned() {
                        PowerCard { key: "{p.id}", power: p }
                    }
                }
            }
        }
    }
}
