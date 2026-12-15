use dioxus::prelude::*;

use crate::api::types::Release;
use crate::calendar::{today, CalendarParams, CalendarTab, CalendarView};
use crate::components::calendar::agenda_list::AgendaList;
use crate::components::calendar::release_detail::ReleaseDetail;
use crate::components::calendar::{group_by_day, navigate};
use crate::components::common::{EmptyState, SkeletonText};
use crate::hooks::use_api_client;

#[component]
pub fn CharacterReleases(character_id: String, alias: String) -> Element {
    let api = use_api_client();
    let mut selected = use_signal(|| None::<Release>);
    let releases = use_resource(use_reactive((&character_id,), move |(id,)| {
        let client = api.map(|a| a.read().clone());
        async move {
            match client {
                Some(c) => c.character_releases(&id).await,
                None => Err("Not signed in".to_string()),
            }
        }
    }));

    let open_calendar = {
        let id = character_id.clone();
        move |_| {
            let params = CalendarParams {
                view: CalendarView::Year,
                tab: CalendarTab::All,
                character: Some(id.clone()),
                ..CalendarParams::defaults(today())
            };
            navigate(&params);
        }
    };

    let body = match &*releases.read() {
        None => rsx! { SkeletonText { lines: 4 } },
        Some(Err(e)) => rsx! {
            EmptyState {
                icon: "⚠".to_string(),
                title: "Couldn't load releases".to_string(),
                message: e.clone(),
            }
        },
        Some(Ok(list)) if list.releases.is_empty() => rsx! {
            EmptyState {
                icon: "🗓".to_string(),
                title: format!("No releases tagged for {alias}"),
                message: "Releases are tagged when this character is synced, or when a comic or film lists them.".to_string(),
            }
        },
        Some(Ok(list)) => {
            let today = today();
            let upcoming: Vec<Release> = list
                .releases
                .iter()
                .filter(|r| r.date().is_some_and(|d| d >= today))
                .cloned()
                .collect();
            let past: Vec<Release> = list
                .releases
                .iter()
                .filter(|r| r.date().is_some_and(|d| d < today))
                .cloned()
                .collect();
            let movies = list.releases.iter().filter(|r| r.is_movie()).count();
            let comics = list.releases.len() - movies;
            rsx! {
                p { class: "cal-note", "{movies} films and {comics} comics" }
                if !upcoming.is_empty() {
                    h3 { class: "panel-title", "Upcoming" }
                    AgendaList { groups: group_by_day(&upcoming), on_open: move |r| selected.set(Some(r)) }
                }
                if !past.is_empty() {
                    h3 { class: "panel-title", "Released" }
                    AgendaList { groups: group_by_day(&past), on_open: move |r| selected.set(Some(r)) }
                }
            }
        }
    };

    rsx! {
        div {
            class: "panel character-releases",
            div {
                class: "character-releases-head",
                h2 { class: "panel-title", "Releases" }
                button {
                    class: "btn btn-secondary btn-sm",
                    r#type: "button",
                    onclick: open_calendar,
                    "Open in calendar"
                }
            }
            {body}
        }
        ReleaseDetail { release: selected(), on_close: move |_| selected.set(None) }
    }
}
