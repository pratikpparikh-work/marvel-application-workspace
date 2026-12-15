use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::api::types::{CharacterQuery, CharacterSummary, TeamResponse};
use crate::app::Route;
use crate::calendar::CalendarView;
use crate::components::calendar::default_calendar_route;
use crate::components::common::{notify, CharacterAvatar, ToastType};
use crate::hooks::use_api_client;
use crate::stores::library_store::use_library;
use crate::stores::ui_store::use_ui;
use crate::util::{matches_query, sleep_ms};

#[derive(Clone, PartialEq)]
enum PaletteAction {
    Go(Route),
    ToggleTheme,
    Shortcuts,
    Import(String),
}

#[derive(Clone, PartialEq)]
struct PaletteItem {
    group: &'static str,
    icon: &'static str,
    label: String,
    sub: String,
    image: Option<(Option<String>, String)>,
    action: PaletteAction,
}

fn quick_actions() -> Vec<PaletteItem> {
    let nav = [
        ("Characters", "g c", Route::CharacterList {}),
        ("Teams", "g t", Route::TeamList {}),
        ("Powers", "g p", Route::PowerList {}),
        ("Favorites", "g f", Route::FavoriteList {}),
        ("Rosters", "g r", Route::RosterList {}),
        (
            "Release calendar",
            "g l",
            default_calendar_route(CalendarView::Week),
        ),
    ];
    let mut items: Vec<PaletteItem> = nav
        .into_iter()
        .map(|(label, keys, route)| PaletteItem {
            group: "Go to",
            icon: "→",
            label: label.to_string(),
            sub: keys.to_string(),
            image: None,
            action: PaletteAction::Go(route),
        })
        .collect();
    for (label, keys, view) in [
        ("Calendar: month view", "5", CalendarView::Month),
        ("Calendar: jump to today", "t", CalendarView::Week),
    ] {
        items.push(PaletteItem {
            group: "Calendar",
            icon: "🗓",
            label: label.to_string(),
            sub: keys.to_string(),
            image: None,
            action: PaletteAction::Go(default_calendar_route(view)),
        });
    }
    items.push(PaletteItem {
        group: "Actions",
        icon: "◐",
        label: "Switch theme".to_string(),
        sub: String::new(),
        image: None,
        action: PaletteAction::ToggleTheme,
    });
    items.push(PaletteItem {
        group: "Actions",
        icon: "?",
        label: "Keyboard shortcuts".to_string(),
        sub: "?".to_string(),
        image: None,
        action: PaletteAction::Shortcuts,
    });
    items
}

#[component]
pub fn CommandPalette() -> Element {
    let Some(mut ui) = use_ui() else {
        return rsx! {};
    };
    let api = use_api_client();
    let library = use_library();
    let mut query = use_signal(String::new);
    let mut selected = use_signal(|| 0usize);
    let mut importing = use_signal(|| false);

    let remote = use_resource(move || {
        let client = api.map(|a| a.read().clone());
        let q = query.read().trim().to_string();
        async move {
            if q.is_empty() {
                return (Vec::<CharacterSummary>::new(), Vec::<TeamResponse>::new());
            }
            sleep_ms(150).await;
            let Some(client) = client else {
                return (Vec::new(), Vec::new());
            };
            let cq = CharacterQuery {
                page: 1,
                limit: 6,
                search: Some(q.clone()),
                ..Default::default()
            };
            let chars = client
                .search_characters(&cq)
                .await
                .map(|p| p.data.into_iter().map(CharacterSummary::from).collect())
                .unwrap_or_default();
            let teams = client
                .search_teams(&q, 4)
                .await
                .map(|p| {
                    p.data
                        .into_iter()
                        .filter(|t| matches_query(&t.name, &q))
                        .collect()
                })
                .unwrap_or_default();
            (chars, teams)
        }
    });

    let q = query.read().trim().to_string();
    let remote_state = remote.read().clone();
    let loading = !q.is_empty() && remote_state.is_none();
    let mut items: Vec<PaletteItem> = Vec::new();
    if q.is_empty() {
        items = quick_actions();
    } else {
        let (chars, teams) = remote_state.unwrap_or_default();
        let no_chars = chars.is_empty();
        for c in chars {
            if library.map(|l| l.is_hidden(&c.id)).unwrap_or(false) {
                continue;
            }
            items.push(PaletteItem {
                group: "Characters",
                icon: "✦",
                label: c.alias.clone(),
                sub: c.real_name.clone(),
                image: Some((c.image_url.clone(), c.alias.clone())),
                action: PaletteAction::Go(Route::CharacterDetail { id: c.id.clone() }),
            });
        }
        for t in teams {
            items.push(PaletteItem {
                group: "Teams",
                icon: "⚑",
                label: t.name.clone(),
                sub: format!("{} members", t.characters_count),
                image: None,
                action: PaletteAction::Go(Route::TeamDetail { id: t.id.clone() }),
            });
        }
        if let Some(l) = library {
            for r in l.rosters.read().iter() {
                if l.is_hidden(&r.id) || r.id.starts_with("pending-") || !matches_query(&r.name, &q)
                {
                    continue;
                }
                items.push(PaletteItem {
                    group: "Rosters",
                    icon: "☰",
                    label: r.name.clone(),
                    sub: format!("{} characters", r.characters.len()),
                    image: None,
                    action: PaletteAction::Go(Route::RosterDetail { id: r.id.clone() }),
                });
            }
        }
        items.extend(
            quick_actions()
                .into_iter()
                .filter(|i| matches_query(&i.label, &q)),
        );
        let import = PaletteItem {
            group: "Superhero API",
            icon: "⇣",
            label: format!("Search the Superhero API for \"{q}\""),
            sub: "Imports matches into your universe".to_string(),
            image: None,
            action: PaletteAction::Import(q.clone()),
        };
        if no_chars {
            items.insert(0, import);
        } else {
            items.push(import);
        }
    }
    let count = items.len();
    let sel = (*selected.read()).min(count.saturating_sub(1));

    let mut close = move || {
        ui.write().palette_open = false;
    };

    let mut run = move |action: PaletteAction| match action {
        PaletteAction::Go(route) => {
            ui.write().palette_open = false;
            if let Some(r) = root_router() {
                let _ = r.push(route);
            }
        }
        PaletteAction::ToggleTheme => {
            let next = ui.read().theme.next();
            ui.write().set_theme(next);
        }
        PaletteAction::Shortcuts => {
            let mut w = ui.write();
            w.palette_open = false;
            w.shortcuts_open = true;
        }
        PaletteAction::Import(term) => {
            if *importing.peek() {
                return;
            }
            let Some(client) = api.map(|a| a.read().clone()) else {
                return;
            };
            importing.set(true);
            spawn(async move {
                match client.sync_search(&term).await {
                    Ok(found) if found.is_empty() => {
                        notify(
                            format!("No Superhero API match for \"{term}\""),
                            ToastType::Info,
                        );
                    }
                    Ok(found) => {
                        notify(
                            format!("Imported {} character(s) for \"{term}\"", found.len()),
                            ToastType::Success,
                        );
                        ui.write().palette_open = false;
                        if let (Some(r), Some(first)) = (root_router(), found.first()) {
                            let _ = r.push(Route::CharacterDetail {
                                id: first.id.clone(),
                            });
                        }
                    }
                    Err(e) => notify(
                        format!("Superhero API search failed: {e}"),
                        ToastType::Error,
                    ),
                }
                importing.set(false);
            });
        }
    };

    let items_for_keys = items.clone();
    let mut last_group = "";

    rsx! {
        div {
            class: "palette-overlay",
            onclick: move |_| close(),
            div {
                class: "palette",
                role: "dialog",
                aria_label: "Search",
                onclick: move |e: MouseEvent| e.stop_propagation(),
                div {
                    class: "palette-input-row",
                    span { class: "search-icon", "⌕" }
                    input {
                        class: "palette-input",
                        placeholder: "Search characters, teams, rosters or actions…",
                        value: "{query}",
                        autocomplete: "off",
                        spellcheck: "false",
                        autofocus: true,
                        onmounted: move |e| async move {
                            let _ = e.set_focus(true).await;
                        },
                        oninput: move |e| {
                            query.set(e.value());
                            selected.set(0);
                        },
                        onkeydown: move |e: KeyboardEvent| {
                            match e.key().to_string().as_str() {
                                "ArrowDown" => {
                                    e.prevent_default();
                                    if count > 0 {
                                        selected.set((sel + 1) % count);
                                    }
                                }
                                "ArrowUp" => {
                                    e.prevent_default();
                                    if count > 0 {
                                        selected.set((sel + count - 1) % count);
                                    }
                                }
                                "Enter" => {
                                    e.prevent_default();
                                    if let Some(item) = items_for_keys.get(sel) {
                                        run(item.action.clone());
                                    }
                                }
                                "Escape" => close(),
                                _ => {}
                            }
                        },
                    }
                    kbd { "esc" }
                }
                div {
                    class: "palette-results",
                    if loading {
                        div { class: "palette-status", "Searching…" }
                    }
                    if *importing.read() {
                        div { class: "palette-status", "Asking the Superhero API…" }
                    }
                    for (i, item) in items.into_iter().enumerate() {
                        if item.group != last_group {
                            {
                                last_group = item.group;
                                rsx! { div { key: "g-{item.group}", class: "palette-group", "{item.group}" } }
                            }
                        }
                        {
                            let action = item.action.clone();
                            rsx! {
                                button {
                                    key: "{i}-{item.label}",
                                    class: if i == sel { "palette-item is-selected" } else { "palette-item" },
                                    onmousemove: move |_| {
                                        if *selected.peek() != i {
                                            selected.set(i);
                                        }
                                    },
                                    onclick: move |_| run(action.clone()),
                                    if let Some((image_url, alias)) = item.image.clone() {
                                        CharacterAvatar { image_url, alias, size: "sm".to_string() }
                                    } else {
                                        span { class: "palette-icon", "{item.icon}" }
                                    }
                                    span {
                                        class: "palette-text",
                                        span { class: "palette-label", "{item.label}" }
                                        if !item.sub.is_empty() {
                                            span { class: "palette-sub", "{item.sub}" }
                                        }
                                    }
                                    if i == sel {
                                        kbd { "↵" }
                                    }
                                }
                            }
                        }
                    }
                }
                div {
                    class: "palette-footer",
                    span { kbd { "↑" } kbd { "↓" } " navigate" }
                    span { kbd { "↵" } " open" }
                    span { kbd { "esc" } " close" }
                }
            }
        }
    }
}
