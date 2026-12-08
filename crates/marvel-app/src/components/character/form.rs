use dioxus::prelude::*;

use crate::api::types::{CharacterResponse, CreateCharacterRequest, PowerResponse, TeamResponse};
use crate::components::common::{InputField, Skeleton};
use crate::hooks::use_api_client;

#[derive(Props, Clone, PartialEq)]
pub struct CharacterFormProps {
    pub initial_data: Option<CharacterResponse>,
    pub on_submit: EventHandler<CreateCharacterRequest>,
    pub on_cancel: EventHandler<()>,
}

#[component]
pub fn CharacterForm(props: CharacterFormProps) -> Element {
    let api_client = use_api_client();
    let is_edit = props.initial_data.is_some();

    let initial = props.initial_data.as_ref();
    let mut alias = use_signal(|| initial.map(|d| d.alias.clone()).unwrap_or_default());
    let mut real_name = use_signal(|| initial.map(|d| d.real_name.clone()).unwrap_or_default());
    let mut description = use_signal(|| {
        initial
            .and_then(|d| d.description.clone())
            .unwrap_or_default()
    });
    let mut alignment = use_signal(|| {
        initial
            .map(|d| d.alignment.clone())
            .unwrap_or_else(|| "hero".to_string())
    });
    let mut status = use_signal(|| {
        initial
            .map(|d| d.status.clone())
            .unwrap_or_else(|| "active".to_string())
    });
    let mut affiliation_id = use_signal(|| {
        initial
            .and_then(|d| d.affiliation.as_ref().map(|a| a.id.clone()))
            .unwrap_or_default()
    });
    let mut power_ids = use_signal(|| {
        initial
            .map(|d| d.powers.iter().map(|p| p.id.clone()).collect::<Vec<_>>())
            .unwrap_or_default()
    });
    let mut teams = use_signal(Vec::<TeamResponse>::new);
    let mut powers = use_signal(Vec::<PowerResponse>::new);
    let mut teams_loading = use_signal(|| true);
    let mut powers_loading = use_signal(|| true);

    let client = api_client.as_ref().map(|c| c.read().clone());

    {
        let c = client.clone();
        use_effect(move || {
            let c = c.clone();
            spawn(async move {
                if let Some(api) = c {
                    if let Ok(result) = api.list_teams(1, 50).await {
                        teams.set(result.data);
                    }
                }
                teams_loading.set(false);
            });
        });
    }

    {
        let c = client.clone();
        use_effect(move || {
            let c = c.clone();
            spawn(async move {
                if let Some(api) = c {
                    if let Ok(result) = api.list_powers(1, 50).await {
                        powers.set(result.data);
                    }
                }
                powers_loading.set(false);
            });
        });
    }

    let is_valid = !alias.read().is_empty() && !real_name.read().is_empty();

    let on_submit_handler = move |_| {
        if !is_valid {
            return;
        }
        let req = CreateCharacterRequest {
            alias: alias.read().clone(),
            real_name: real_name.read().clone(),
            description: {
                let d = description.read().clone();
                if d.is_empty() {
                    None
                } else {
                    Some(d)
                }
            },
            alignment: alignment.read().clone(),
            status: status.read().clone(),
            affiliation_id: {
                let a = affiliation_id.read().clone();
                if a.is_empty() {
                    None
                } else {
                    Some(a)
                }
            },
            power_ids: power_ids.read().clone(),
        };
        props.on_submit.call(req);
    };

    rsx! {
        form {
            onsubmit: move |e| {
                e.prevent_default();
                on_submit_handler(());
            },
            div {
                class: "input-group",
                InputField {
                    label: "Alias".to_string(),
                    placeholder: "Spider-Man".to_string(),
                    value: "{alias.read()}",
                    on_change: move |v| alias.set(v),
                    input_type: None,
                    error: None,
                    help_text: None,
                }
            }
            div {
                class: "input-group",
                InputField {
                    label: "Real Name".to_string(),
                    placeholder: "Peter Parker".to_string(),
                    value: "{real_name.read()}",
                    on_change: move |v| real_name.set(v),
                    input_type: None,
                    error: None,
                    help_text: None,
                }
            }
            div {
                class: "input-group",
                label { "Description" }
                textarea {
                    class: "form-input form-textarea",
                    placeholder: "Character description...",
                    value: "{description.read()}",
                    oninput: move |e| description.set(e.value()),
                }
            }
            div {
                class: "input-group",
                label { "Alignment" }
                select {
                    class: "form-select",
                    value: "{alignment.read()}",
                    oninput: move |e| alignment.set(e.value()),
                    option { value: "hero", "Hero" }
                    option { value: "villain", "Villain" }
                    option { value: "anti_hero", "Anti-Hero" }
                }
            }
            div {
                class: "input-group",
                label { "Status" }
                select {
                    class: "form-select",
                    value: "{status.read()}",
                    oninput: move |e| status.set(e.value()),
                    option { value: "active", "Active" }
                    option { value: "retired", "Retired" }
                    option { value: "deceased", "Deceased" }
                }
            }
            div {
                class: "input-group",
                label { "Affiliation" }
                if *teams_loading.read() {
                    Skeleton { class: "skeleton-text".to_string() }
                } else {
                    select {
                        class: "form-select",
                        value: "{affiliation_id.read()}",
                        oninput: move |e| affiliation_id.set(e.value()),
                        option { value: "", "None" }
                        {teams.read().iter().map(|t| rsx! {
                            option { key: "{t.id}", value: "{t.id}", "{t.name}" }
                        })}
                    }
                }
            }
            div {
                class: "input-group",
                label { "Powers" }
                if *powers_loading.read() {
                    Skeleton { class: "skeleton-text".to_string() }
                } else {
                    div {
                        class: "flex flex-col gap-2",
                        {powers.read().iter().map(|p| {
                            let pid = p.id.clone();
                            let selected = power_ids.read().contains(&p.id);
                            let p_name = p.name.clone();
                            let p_category = p.category.clone();
                            rsx! {
                                label {
                                    key: "{p.id}",
                                    class: "flex items-center gap-2",
                                    input {
                                        r#type: "checkbox",
                                        value: "{pid}",
                                        checked: selected,
                                        oninput: move |e| {
                                            if e.checked() {
                                                power_ids.with_mut(|pids| pids.push(pid.clone()));
                                            } else {
                                                power_ids.with_mut(|pids| pids.retain(|id| id != &pid));
                                            }
                                        },
                                    }
                                    span { "{p_name} ({p_category})" }
                                }
                            }
                        })}
                    }
                }
            }
            div {
                class: "flex gap-2 mt-4",
                button {
                    r#type: "submit",
                    class: "btn btn-primary",
                    disabled: !is_valid,
                    if is_edit { "Update" } else { "Create" }
                }
                button {
                    r#type: "button",
                    class: "btn btn-secondary",
                    onclick: move |_| props.on_cancel.call(()),
                    "Cancel",
                }
            }
        }
    }
}
