use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::api::types::{
    CharacterResponse, CharacterSummary, CreateCharacterRequest, UpdateCharacterRequest,
};
use crate::app::Route;
use crate::components::calendar::CharacterReleases;
use crate::components::character::actions::{FavoriteButton, RosterPicker};
use crate::components::character::form::CharacterForm;
use crate::components::common::{
    notify, CharacterAvatar, EmptyState, Modal, Tab, TabBar, ToastType,
};
use crate::hooks::{use_api_client, use_auth};
use crate::stores::library_store::use_library;
use crate::util::{
    alignment_class, alignment_label, is_stat_power, stat_value, status_class, status_label,
};

#[derive(Props, Clone, PartialEq)]
pub struct CharacterDetailProps {
    pub id: String,
}

#[derive(Clone, PartialEq)]
struct Stat {
    name: String,
    value: u8,
}

fn go(route: Route) {
    if let Some(r) = root_router() {
        let _ = r.push(route);
    }
}

#[component]
pub fn CharacterDetail(props: CharacterDetailProps) -> Element {
    let auth = use_auth();
    if !auth
        .as_ref()
        .map(|a| a.store.read().is_authenticated())
        .unwrap_or(false)
    {
        go(Route::Login {});
        return rsx! { div { class: "detail-skeleton" } };
    }

    let api = use_api_client();
    let library = use_library();
    let mut id_sig = use_signal(|| props.id.clone());
    if *id_sig.peek() != props.id {
        id_sig.set(props.id.clone());
    }
    let mut reload = use_signal(|| 0u32);
    let mut editing = use_signal(|| false);
    let mut section = use_signal(|| "overview".to_string());

    let character = use_resource(move || {
        let client = api.map(|a| a.read().clone());
        let id = id_sig.read().clone();
        let _ = *reload.read();
        async move {
            match client {
                Some(c) => c.get_character(&id).await,
                None => Err("Not signed in".to_string()),
            }
        }
    });

    let stats = use_resource(move || {
        let client = api.map(|a| a.read().clone());
        let powers = match &*character.read() {
            Some(Ok(c)) => c.powers.clone(),
            _ => Vec::new(),
        };
        async move {
            let mut out = Vec::new();
            let Some(client) = client else {
                return out;
            };
            for p in powers.into_iter().filter(|p| is_stat_power(&p.name)) {
                if let Ok(full) = client.get_power(&p.id).await {
                    if let Some(value) = stat_value(full.description.as_deref()) {
                        out.push(Stat {
                            name: p.name.clone(),
                            value,
                        });
                    }
                }
            }
            out
        }
    });

    let state = character.read().clone();
    let c: CharacterResponse = match state {
        None => {
            return rsx! {
                section {
                    class: "page detail",
                    div { class: "hero-banner is-loading" }
                    div { class: "detail-body",
                        div { class: "skeleton-text" }
                        div { class: "skeleton-text skeleton-text-short" }
                    }
                }
            }
        }
        Some(Err(err)) => {
            return rsx! {
                section {
                    class: "page detail",
                    EmptyState {
                        icon: "⚠".to_string(),
                        title: "Couldn't load this character".to_string(),
                        message: err,
                        action_label: Some("Back to characters".to_string()),
                        on_action: move |_| go(Route::CharacterList {}),
                    }
                }
            }
        }
        Some(Ok(c)) => c,
    };

    let summary = CharacterSummary::from(c.clone());
    let rosters = library.map(|l| l.rosters_with(&c.id)).unwrap_or_default();
    let stat_list = stats.read().clone();
    let stats_loading = stat_list.is_none();
    let stat_list = stat_list.unwrap_or_default();
    let stat_names: Vec<String> = stat_list.iter().map(|s| s.name.clone()).collect();
    let other_powers: Vec<_> = c
        .powers
        .iter()
        .filter(|p| {
            if stats_loading {
                !is_stat_power(&p.name)
            } else {
                !stat_names.contains(&p.name)
            }
        })
        .cloned()
        .collect();
    let has_stat_powers =
        c.powers.iter().any(|p| is_stat_power(&p.name)) && (stats_loading || !stat_list.is_empty());
    let banner_style = c
        .image_url
        .as_ref()
        .map(|u| format!("background-image: url('{}')", u.replace('\'', "%27")))
        .unwrap_or_default();
    let align_chip = alignment_class(&c.alignment);
    let align_label = alignment_label(&c.alignment);
    let st_chip = status_class(&c.status);
    let st_label = status_label(&c.status);
    let del_id = c.id.clone();
    let del_alias = c.alias.clone();
    let edit_id = c.id.clone();

    let on_update = move |req: CreateCharacterRequest| {
        let Some(client) = api.map(|a| a.read().clone()) else {
            return;
        };
        let id = edit_id.clone();
        spawn(async move {
            let update = UpdateCharacterRequest {
                alias: req.alias,
                real_name: req.real_name,
                description: req.description,
                alignment: req.alignment,
                status: req.status,
                affiliation_id: req.affiliation_id,
                power_ids: req.power_ids,
            };
            match client.update_character(&id, &update).await {
                Ok(updated) => {
                    notify(format!("Saved {}", updated.alias), ToastType::Success);
                    editing.set(false);
                    reload.with_mut(|n| *n += 1);
                }
                Err(e) => notify(format!("Couldn't save: {e}"), ToastType::Error),
            }
        });
    };

    rsx! {
        section {
            class: "page detail",
            div {
                class: "hero-banner",
                div { class: "hero-banner-bg", style: "{banner_style}" }
                div { class: "hero-banner-shade" }
                button {
                    class: "btn btn-ghost back-link",
                    onclick: move |_| go(Route::CharacterList {}),
                    "← Characters"
                }
                div {
                    class: "hero-banner-content",
                    div {
                        class: "hero-portrait",
                        CharacterAvatar {
                            image_url: c.image_url.clone(),
                            alias: c.alias.clone(),
                            size: "portrait".to_string(),
                        }
                    }
                    div {
                        class: "hero-heading",
                        div {
                            class: "chip-row",
                            span { class: "chip {align_chip}", "{align_label}" }
                            span { class: "chip {st_chip}", "{st_label}" }
                        }
                        h1 { class: "hero-title", "{c.alias}" }
                        p { class: "hero-subtitle", "{c.real_name}" }
                        div {
                            class: "hero-actions",
                            FavoriteButton { character: summary.clone(), with_label: true }
                            RosterPicker { character: summary.clone(), with_label: true }
                            button {
                                class: "btn btn-secondary",
                                onclick: move |_| editing.set(true),
                                "✎ Edit"
                            }
                            button {
                                class: "btn btn-ghost btn-danger-text",
                                onclick: move |_| {
                                    if let Some(l) = library {
                                        l.delete_character(del_id.clone(), del_alias.clone());
                                    }
                                    go(Route::CharacterList {});
                                },
                                "Delete"
                            }
                        }
                    }
                }
            }
            div {
                class: "detail-tabs",
                TabBar {
                    tabs: vec![
                        Tab { id: "overview".into(), label: "Overview".into() },
                        Tab { id: "releases".into(), label: "Releases".into() },
                    ],
                    active_tab: section(),
                    on_tab_change: move |id: String| section.set(id),
                }
            }
            if section() == "releases" {
                CharacterReleases { character_id: c.id.clone(), alias: c.alias.clone() }
            } else {
            div {
                class: "detail-grid",
                div {
                    class: "detail-main",
                    div {
                        class: "panel",
                        h2 { class: "panel-title", "About" }
                        if let Some(desc) = c.description.as_ref().filter(|d| !d.trim().is_empty()) {
                            p { class: "prose", "{desc}" }
                        } else {
                            p { class: "text-muted", "No biography yet. Use Edit to add one." }
                        }
                        dl {
                            class: "facts",
                            div { dt { "Real name" } dd { "{c.real_name}" } }
                            div { dt { "Appearances" } dd { "{c.appearances_count}" } }
                            div { dt { "Powers" } dd { "{c.powers.len()}" } }
                        }
                    }
                    if has_stat_powers {
                        div {
                            class: "panel",
                            h2 { class: "panel-title", "Power stats" }
                            if stats_loading {
                                div { class: "skeleton-text" }
                                div { class: "skeleton-text" }
                            } else {
                                div {
                                    class: "stat-bars",
                                    for s in stat_list {
                                        div {
                                            key: "{s.name}",
                                            class: "stat-row",
                                            span { class: "stat-name", "{s.name}" }
                                            div {
                                                class: "stat-track",
                                                div {
                                                    class: "stat-fill stat-{s.name.to_lowercase()}",
                                                    style: "width: {s.value}%",
                                                }
                                            }
                                            span { class: "stat-value", "{s.value}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if !other_powers.is_empty() {
                        div {
                            class: "panel",
                            h2 { class: "panel-title", "Abilities" }
                            div {
                                class: "chip-row",
                                for p in other_powers {
                                    span { key: "{p.id}", class: "chip chip-power", title: "{p.category}", "{p.name}" }
                                }
                            }
                        }
                    }
                }
                aside {
                    class: "detail-side",
                    div {
                        class: "panel",
                        h2 { class: "panel-title", "Team" }
                        if let Some(team) = c.affiliation.clone() {
                            button {
                                class: "chip chip-link",
                                onclick: move |_| go(Route::TeamDetail { id: team.id.clone() }),
                                "⚑ {team.name}"
                            }
                        } else {
                            p { class: "text-muted", "Unaffiliated" }
                        }
                    }
                    div {
                        class: "panel",
                        h2 { class: "panel-title", "In your rosters" }
                        if rosters.is_empty() {
                            p { class: "text-muted", "Not in any roster yet. Use + Add to roster above." }
                        } else {
                            div {
                                class: "chip-row",
                                for r in rosters {
                                    button {
                                        key: "{r.id}",
                                        class: "chip chip-link",
                                        onclick: move |_| go(Route::RosterDetail { id: r.id.clone() }),
                                        "☰ {r.name}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            }
            Modal {
                title: format!("Edit {}", c.alias),
                show: *editing.read(),
                on_close: move |_| editing.set(false),
                CharacterForm {
                    initial_data: Some(c.clone()),
                    on_submit: on_update,
                    on_cancel: move |_| editing.set(false),
                }
            }
        }
    }
}
