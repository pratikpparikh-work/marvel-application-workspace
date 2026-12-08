use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::app::Route;
use crate::components::common::EmptyState;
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

    let skeleton_items: Vec<usize> = (0..6).collect();

    rsx! {
        div {
            class: "power-list",
            h2 { "Powers" }
            if *loading.read() {
                div { class: "grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4" }
                {skeleton_items.iter().map(|i| rsx! {
                    div { key: "{i}", class: "skeleton-card" }
                })}
            } else if let Some(err) = error.read().as_ref() {
                EmptyState {
                    title: "Error Loading Powers".to_string(),
                    message: err.clone(),
                    action_label: None,
                    on_action: move |_| {},
                }
            } else if powers.read().is_empty() {
                EmptyState {
                    title: "No Powers Found".to_string(),
                    message: "There are no powers in the database yet.".to_string(),
                    action_label: None,
                    on_action: move |_| {},
                }
            } else {
                div { class: "grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4" }
                {powers.read().iter().map(|p| rsx! {
                    PowerCard { key: "{p.id}", power: p.clone() }
                })}
            }
        }
    }
}
