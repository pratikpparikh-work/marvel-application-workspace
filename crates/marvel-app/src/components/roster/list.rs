use dioxus::prelude::*;

use crate::api::types::CreateRosterRequest;
use crate::components::common::toast::{ToastStore, ToastType};
use crate::components::common::{EmptyState, Modal, Pagination};
use crate::components::roster::{RosterCard, RosterForm};
use crate::hooks::use_api_client;
use crate::hooks::use_auth;
use crate::hooks::use_rosters_paginated;

#[component]
pub fn RosterList() -> Element {
    let auth = use_auth();
    if !auth
        .as_ref()
        .map(|a| a.store.read().is_authenticated())
        .unwrap_or(false)
    {
        if let Some(r) = dioxus_router::root_router() {
            let _ = r.push(crate::app::Route::Login {});
        }
        return rsx! { div { class: "text-center mt-4", "Redirecting to login..." } };
    }

    let mut page = use_signal(|| 1usize);
    let (rosters, loading, error, paginated, mut refresh) = use_rosters_paginated(page, 20);

    let total_pages = paginated
        .read()
        .as_ref()
        .map(|p| p.total_pages())
        .unwrap_or(0);

    let skeleton_items: Vec<usize> = (0..6).collect();
    let toast_store = try_use_context::<Signal<ToastStore>>();
    let mut show_create_modal = use_signal(|| false);
    let mut should_refresh = use_signal(|| false);

    let on_create_submit = {
        let client = use_api_client().as_ref().map(|c| c.read().clone());
        let toast = toast_store;
        let mut should_refresh = should_refresh;
        let mut show_create_modal = show_create_modal;
        move |req: CreateRosterRequest| {
            let c = client.clone();
            let t = toast;
            spawn(async move {
                if let Some(api) = c {
                    match api.create_roster(&req).await {
                        Ok(_) => {
                            if let Some(mut t) = t {
                                t.with_mut(|s| {
                                    s.add(
                                        "Roster created!".to_string(),
                                        ToastType::Success,
                                        Some(3000),
                                    )
                                });
                            }
                            should_refresh.set(true);
                            show_create_modal.set(false);
                        }
                        Err(e) => {
                            if let Some(mut t) = t {
                                t.with_mut(|s| {
                                    s.add(
                                        format!("Create failed: {}", e),
                                        ToastType::Error,
                                        Some(5000),
                                    )
                                });
                            }
                        }
                    }
                }
            });
        }
    };

    use_effect(move || {
        if *should_refresh.read() {
            refresh();
            should_refresh.set(false);
        }
    });

    rsx! {
        div {
            class: "roster-list",
            div {
                class: "flex justify-between items-center mb-4",
                h2 { "My Rosters" }
                if !rosters.read().is_empty() {
                    button {
                        class: "btn btn-primary",
                        onclick: move |_| show_create_modal.set(true),
                        "Create Roster",
                    }
                }
            }
            if *loading.read() {
                if rosters.read().is_empty() {
                    div { class: "grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4" }
                    {skeleton_items.iter().map(|i| rsx! {
                        div { key: "{i}", class: "skeleton-card" }
                    })}
                } else {
                    div {
                        class: "grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4 opacity-50 pointer-events-none",
                        {rosters.read().iter().map(|r| rsx! {
                            RosterCard { key: "{r.id}", roster: r.clone() }
                        })}
                    }
                }
            } else if let Some(err) = error.read().as_ref() {
                EmptyState {
                    title: "Error Loading Rosters".to_string(),
                    message: err.clone(),
                    action_label: None,
                    on_action: move |_| {},
                }
            } else if rosters.read().is_empty() {
                EmptyState {
                    title: "No Rosters Found".to_string(),
                    message: "You haven't created any rosters yet.".to_string(),
                    action_label: Some("Create Roster".to_string()),
                    on_action: move |_| show_create_modal.set(true),
                }
            } else {
                div { class: "grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4" }
                {rosters.read().iter().map(|r| rsx! {
                    RosterCard { key: "{r.id}", roster: r.clone() }
                })}
            }
            if total_pages > 1 {
                Pagination {
                    current_page: *page.read(),
                    total_pages: total_pages as usize,
                    disabled: *loading.read(),
                    on_page_change: move |new_page: usize| page.set(new_page),
                }
            }
            Modal {
                title: "Create Roster".to_string(),
                show: *show_create_modal.read(),
                on_close: move |_| show_create_modal.set(false),
                RosterForm {
                    initial_data: None,
                    on_submit: on_create_submit,
                    on_cancel: move |_| show_create_modal.set(false),
                }
            }
        }
    }
}
