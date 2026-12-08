use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::api::types::{
    AddRosterCharacterRequest, CharacterSummary, CreateRosterRequest, RosterResponse,
    UpdateRosterRequest,
};
use crate::app::Route;
use crate::components::common::toast::{ToastStore, ToastType};
use crate::components::common::{EmptyState, Modal};
use crate::components::roster::form::RosterForm;
use crate::hooks::use_api_client;
use crate::hooks::use_auth;

#[derive(Props, Clone, PartialEq)]
pub struct RosterDetailProps {
    pub id: String,
}

#[allow(clippy::clone_on_copy)]
#[component]
pub fn RosterDetail(props: RosterDetailProps) -> Element {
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

    let roster = use_signal(|| None::<RosterResponse>);
    let loading = use_signal(|| true);
    let error = use_signal(|| None::<String>);
    let mut show_add_modal = use_signal(|| false);
    let mut show_edit_modal = use_signal(|| false);
    let mut show_delete_modal = use_signal(|| false);
    let all_characters = use_signal(Vec::<CharacterSummary>::new);
    let chars_loading = use_signal(|| true);

    let client = api_client.as_ref().map(|c| c.read().clone());

    {
        let cid = id.clone();
        let c = client.clone();
        let loading = loading.clone();
        let roster = roster.clone();
        let error = error.clone();
        use_effect(move || {
            let cid = cid.clone();
            let c = c.clone();
            let mut loading = loading.clone();
            let mut roster = roster.clone();
            let mut error = error.clone();
            spawn(async move {
                if let Some(api) = c {
                    match api.get_roster(&cid).await {
                        Ok(result) => {
                            roster.set(Some(result));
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

    {
        let c = client.clone();
        let chars_loading = chars_loading.clone();
        let all_characters = all_characters.clone();
        use_effect(move || {
            let c = c.clone();
            let mut chars_loading = chars_loading.clone();
            let mut all_characters = all_characters.clone();
            spawn(async move {
                if let Some(api) = c {
                    if let Ok(result) = api.list_characters(1, 100).await {
                        all_characters.set(
                            result
                                .data
                                .into_iter()
                                .map(CharacterSummary::from)
                                .collect(),
                        );
                    }
                }
                chars_loading.set(false);
            });
        });
    }

    let on_edit_submit = {
        let c = client.clone();
        let t = toast_store.clone();
        let roster = roster.clone();
        let rid = id.clone();
        let show_edit_modal = show_edit_modal.clone();
        move |req: CreateRosterRequest| {
            let c = c.clone();
            let t = t.clone();
            let rid = rid.clone();
            let mut roster = roster;
            let mut show_edit_modal = show_edit_modal.clone();
            spawn(async move {
                if let Some(api) = c {
                    match api
                        .update_roster(&rid, &UpdateRosterRequest { name: req.name })
                        .await
                    {
                        Ok(updated) => {
                            roster.set(Some(updated));
                            if let Some(mut t) = t.clone() {
                                t.with_mut(|s| {
                                    s.add(
                                        "Roster updated!".to_string(),
                                        ToastType::Success,
                                        Some(3000),
                                    )
                                });
                            }
                            show_edit_modal.set(false);
                        }
                        Err(e) => {
                            if let Some(mut t) = t.clone() {
                                t.with_mut(|s| {
                                    s.add(
                                        format!("Update failed: {}", e),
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

    let delete_roster = {
        let c = client.clone();
        let t = toast_store.clone();
        let rid = id.clone();
        move |_: MouseEvent| {
            let c = c.clone();
            let t = t.clone();
            let rid = rid.clone();
            spawn(async move {
                if let Some(api) = c {
                    match api.delete_roster(&rid).await {
                        Ok(_) => {
                            if let Some(mut t) = t.clone() {
                                t.with_mut(|s| {
                                    s.add(
                                        "Roster deleted".to_string(),
                                        ToastType::Success,
                                        Some(3000),
                                    )
                                });
                            }
                            if let Some(r) = root_router() {
                                let _ = r.push(Route::RosterList {});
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

    let skeleton_items: Vec<usize> = (0..3).collect();

    let r_data = roster.read().clone();

    rsx! {
        div {
            class: "roster-detail",
            if *loading.read() {
                div {
                    class: "card",
                    div {
                        class: "card-body",
                        div { class: "skeleton skeleton-text mb-2" }
                        div { class: "skeleton skeleton-text mb-2" }
                    }
                }
            } else if let Some(err) = error.read().as_ref() {
                EmptyState {
                    title: "Error Loading Roster".to_string(),
                    message: err.clone(),
                    action_label: None,
                    on_action: move |_| {},
                }
            } else if let Some(r) = r_data.as_ref() {
                div {
                    class: "card",
                    div {
                        class: "card-header",
                        h2 { "{r.name}" }
                    }
                    div {
                        class: "card-body",
                        p { class: "text-muted", "Created: {r.created_at}" }
                        if r.characters.is_empty() {
                            EmptyState {
                                title: "No Characters".to_string(),
                                message: "This roster has no characters.".to_string(),
                                action_label: Some("Add Character".to_string()),
                                on_action: move |_| show_add_modal.set(true),
                            }
                        } else {
                            ul {
                                {r.characters.iter().map(|c| {
                                    let c = c.clone();
                                    let char_id_key = c.id.clone();
                                    let char_id = c.id.clone();
                                    let alias = c.alias.clone();
                                    let client = client.clone();
                                    let toast = toast_store.clone();
                                    let roster_id = id.clone();
                                    let roster = roster.clone();
                                    rsx! {
                                        li {
                                            key: "{char_id_key}",
                                            class: "flex justify-between items-center py-2",
                                            span { "{alias}" }
                                            button {
                                                class: "btn btn-danger btn-sm",
                                                onclick: move |_| {
                                                    let cid = char_id.clone();
                                                    let c = client.clone();
                                                    let t = toast.clone();
                                                    let rid = roster_id.clone();
                                                    let mut roster = roster.clone();
                                                    spawn(async move {
                                                        if let Some(api) = c {
                                                            match api.remove_roster_character(&rid, &cid).await {
                                                                Ok(_) => {
                                                                    if let Some(mut t) = t.clone() {
                                                                        t.with_mut(|s| {
                                                                            s.add(
                                                                                "Character removed from roster".to_string(),
                                                                                ToastType::Success,
                                                                                Some(3000),
                                                                            )
                                                                        });
                                                                    }
                                                                    if let Some(r) = roster.write().as_mut() {
                                                                        r.characters.retain(|c| c.id != cid);
                                                                    }
                                                                }
                                                                Err(e) => {
                                                                    if let Some(mut t) = t.clone() {
                                                                        t.with_mut(|s| {
                                                                            s.add(
                                                                                format!("Failed to remove character: {}", e),
                                                                                ToastType::Error,
                                                                                Some(5000),
                                                                            )
                                                                        });
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    });
                                                },
                                                "Remove",
                                            }
                                        }
                                    }
                                })}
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
                        button {
                            class: "btn btn-primary",
                            onclick: move |_| show_add_modal.set(true),
                            "Add Character",
                        }
                    }
                }
            }
            Modal {
                title: "Edit Roster".to_string(),
                show: *show_edit_modal.read(),
                on_close: move |_| show_edit_modal.set(false),
                RosterForm {
                    initial_data: r_data.clone(),
                    on_submit: on_edit_submit,
                    on_cancel: move |_| show_edit_modal.set(false),
                }
            }
            Modal {
                title: "Confirm Delete".to_string(),
                show: *show_delete_modal.read(),
                on_close: move |_| show_delete_modal.set(false),
                div {
                    p { "Are you sure you want to delete this roster?" }
                    div {
                        class: "flex gap-2 mt-3",
                        button {
                            class: "btn btn-secondary",
                            onclick: move |_| show_delete_modal.set(false),
                            "Cancel",
                        }
                        button {
                            class: "btn btn-danger",
                            onclick: delete_roster,
                            "Delete",
                        }
                    }
                }
            }
            Modal {
                title: "Add Character to Roster".to_string(),
                show: *show_add_modal.read(),
                on_close: move |_| show_add_modal.set(false),
                if *chars_loading.read() {
                    {skeleton_items.iter().map(|i| rsx! {
                        div { key: "{i}", class: "skeleton skeleton-text mb-2" }
                    })}
                } else {
                    ul {
                        {all_characters.read().iter().filter(|c| {
                            !r_data.as_ref()
                                .map(|r| r.characters.iter().any(|rc| rc.id == c.id))
                                .unwrap_or(false)
                        }).map(|c| {
                            let cid = c.id.clone();
                            let toast = toast_store.clone();
                            let client = api_client.as_ref().map(|c| c.read().clone());
                            let rid = id.clone();
                            let roster = roster.clone();
                            let all_chars = all_characters.clone();
                            rsx! {
                                li {
                                    key: "{c.id}",
                                    class: "py-2",
                                    label {
                                        class: "flex items-center gap-2 cursor-pointer",
                                        input {
                                            r#type: "checkbox",
                                            onchange: move |e| {
                                                if e.checked() {
                                                    let c = client.clone();
                                                    let t = toast.clone();
                                                    let cid = cid.clone();
                                                    let rid = rid.clone();
                                                    let all_chars = all_chars.clone();
                                                    let mut roster = roster.clone();
                                                    spawn(async move {
                                                        if let Some(api) = c {
                                                            match api.add_roster_character(&rid, &AddRosterCharacterRequest { character_id: cid.clone() }).await {
                                                                Ok(_) => {
                                                                    if let Some(mut t) = t.clone() {
                                                                        t.with_mut(|s| s.add("Character added!".to_string(), ToastType::Success, Some(3000)));
                                                                    }
                                                                    if let Some(char_summary) = all_chars.read().iter().find(|c| c.id == cid).cloned() {
                                                                        if let Some(r) = roster.write().as_mut() {
                                                                            r.characters.push(char_summary);
                                                                        }
                                                                    }
                                                                }
                                                                Err(e) => {
                                                                    if let Some(mut t) = t.clone() {
                                                                        t.with_mut(|s| s.add(format!("Failed: {}", e), ToastType::Error, Some(5000)));
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    });
                                                }
                                            },
                                        }
                                        span { "{c.alias} ({c.real_name})" }
                                    }
                                }
                            }
                        })}
                    }
                }
            }
        }
    }
}
