use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::api::types::{CharacterResponse, CreateCharacterRequest};
use crate::app::Route;
use crate::components::character::form::CharacterForm;
use crate::components::common::toast::{ToastStore, ToastType};
use crate::components::common::{EmptyState, Modal, Skeleton};
use crate::hooks::use_api_client;
use crate::hooks::use_auth;

#[derive(Props, Clone, PartialEq)]
pub struct CharacterDetailProps {
    pub id: String,
}

#[allow(clippy::clone_on_copy)]
#[component]
pub fn CharacterDetail(props: CharacterDetailProps) -> Element {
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

    let id = props.id.clone();
    let api_client = use_api_client();
    let toast_store = try_use_context::<Signal<ToastStore>>();

    let character = use_signal(|| None::<CharacterResponse>);
    let loading = use_signal(|| true);
    let error = use_signal(|| None::<String>);
    let mut show_edit_modal = use_signal(|| false);
    let mut show_delete_modal = use_signal(|| false);

    let client = api_client.as_ref().map(|c| c.read().clone());

    {
        let cid = id.clone();
        let c = client.clone();
        let loading = loading.clone();
        let character = character.clone();
        let error = error.clone();
        use_effect(move || {
            let cid = cid.clone();
            let c = c.clone();
            let mut loading = loading.clone();
            let mut character = character.clone();
            let mut error = error.clone();
            spawn(async move {
                if let Some(api) = c {
                    match api.get_character(&cid).await {
                        Ok(result) => {
                            character.set(Some(result));
                            error.set(None);
                        }
                        Err(e) => {
                            error.set(Some(e));
                        }
                    }
                }
                loading.set(false);
            });
        });
    }

    let on_form_submit = {
        let client = api_client.as_ref().map(|c| c.read().clone());
        let toast = toast_store.clone();
        move |req: CreateCharacterRequest| {
            let c = client.clone();
            let t = toast.clone();
            spawn(async move {
                if let Some(api) = c {
                    match api.create_character(&req).await {
                        Ok(_) => {
                            if let Some(mut t) = t.clone() {
                                t.with_mut(|s| {
                                    s.add(
                                        "Character created!".to_string(),
                                        ToastType::Success,
                                        Some(3000),
                                    )
                                });
                            }
                        }
                        Err(e) => {
                            if let Some(mut t) = t.clone() {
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

    let delete_character = {
        let client = api_client.as_ref().map(|c| c.read().clone());
        let toast = toast_store.clone();
        let cid = id.clone();
        move |_: MouseEvent| {
            let c = client.clone();
            let t = toast.clone();
            let cid = cid.clone();
            spawn(async move {
                if let Some(api) = c {
                    match api.delete_character(&cid).await {
                        Ok(_) => {
                            if let Some(mut t) = t.clone() {
                                t.with_mut(|s| {
                                    s.add(
                                        "Character deleted".to_string(),
                                        ToastType::Success,
                                        Some(3000),
                                    )
                                });
                            }
                            if let Some(r) = root_router() {
                                let _ = r.push(Route::CharacterList {});
                            }
                        }
                        Err(e) => {
                            if let Some(mut t) = t.clone() {
                                t.with_mut(|s| {
                                    s.add(
                                        format!("Delete failed: {}", e),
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

    let c_data = character.read().clone();
    let alignment_class = c_data
        .as_ref()
        .map(|c| match c.alignment.as_str() {
            "hero" => "badge-hero",
            "villain" => "badge-villain",
            "anti_hero" | "antihero" | "anti-hero" => "badge-anti-hero",
            _ => "badge",
        })
        .unwrap_or("badge");
    let status_class = c_data
        .as_ref()
        .map(|c| match c.status.as_str() {
            "active" => "badge-status-active",
            "retired" => "badge-status-retired",
            "deceased" => "badge-status-deceased",
            _ => "badge",
        })
        .unwrap_or("badge");

    rsx! {
        div {
            class: "character-detail",
            if *loading.read() {
                div {
                    class: "card",
                    div {
                        class: "card-body",
                        Skeleton { class: "skeleton-text".to_string() }
                        Skeleton { class: "skeleton-text".to_string() }
                        Skeleton { class: "skeleton-text".to_string() }
                    }
                }
            } else if let Some(err) = error.read().as_ref() {
                EmptyState {
                    title: "Error Loading Character".to_string(),
                    message: err.clone(),
                    action_label: None,
                    on_action: move |_| {},
                }
            } else if let Some(c) = character.read().as_ref() {
                div {
                    class: "card",
                    div {
                        class: "card-header",
                        h2 { "{c.alias}" }
                        div {
                            class: "flex gap-2",
                            span { class: "badge {alignment_class}", "{c.alignment}" }
                            span { class: "badge {status_class}", "{c.status}" }
                        }
                    }
                    div {
                        class: "card-body",
                        p { class: "text-muted", "Real Name: {c.real_name}" }
                        if let Some(desc) = &c.description {
                            p { "{desc}" }
                        }
                        if let Some(aff) = &c.affiliation {
                            p { "Affiliation: {aff.name}" }
                        }
                        p { "Appearances: {c.appearances_count}" }
                        if !c.powers.is_empty() {
                            div {
                                class: "mt-3",
                                h3 { "Powers" }
                                ul {
                                    {c.powers.iter().map(|p| rsx! {
                                        li { key: "{p.id}", "{p.name} ({p.category})" }
                                    })}
                                }
                            }
                        }
                    }
                    div {
                        class: "card-footer",
                        button {
                            class: "btn btn-secondary",
                            onclick: move |_| show_edit_modal.set(true),
                            "Edit",
                        }
                        button {
                            class: "btn btn-danger",
                            onclick: move |_| show_delete_modal.set(true),
                            "Delete",
                        }
                    }
                }
            }
            Modal {
                title: "Edit Character".to_string(),
                show: *show_edit_modal.read(),
                on_close: move |_| show_edit_modal.set(false),
                CharacterForm {
                    initial_data: character.read().clone(),
                    on_submit: on_form_submit,
                    on_cancel: move |_| show_edit_modal.set(false),
                }
            }
            Modal {
                title: "Confirm Delete".to_string(),
                show: *show_delete_modal.read(),
                on_close: move |_| show_delete_modal.set(false),
                div {
                    p { "Are you sure you want to delete this character?" }
                    div {
                        class: "flex gap-2 mt-3",
                        button {
                            class: "btn btn-secondary",
                            onclick: move |_| show_delete_modal.set(false),
                            "Cancel",
                        }
                        button {
                            class: "btn btn-danger",
                            onclick: delete_character,
                            "Delete",
                        }
                    }
                }
            }
        }
    }
}
