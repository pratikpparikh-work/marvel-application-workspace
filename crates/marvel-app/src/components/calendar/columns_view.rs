use chrono::NaiveDate;
use dioxus::prelude::*;

use crate::api::types::Release;
use crate::calendar::{days_between, today, CalendarParams};
use crate::components::calendar::agenda_list::AgendaList;
use crate::components::calendar::page::{LoadingColumns, StatusBanner};
use crate::components::calendar::release_card::ReleaseCard;
use crate::components::calendar::release_detail::ReleaseDetail;
use crate::components::calendar::{empty_message, group_by_day, key_for};
use crate::components::common::EmptyState;
use crate::hooks::use_releases::use_releases;

const MAX_COLUMNS: usize = 7;

#[component]
pub fn ColumnsView(params: CalendarParams) -> Element {
    let key = key_for(&params);
    let next = key_for(&params.stepped(1));
    let state = use_releases(key.clone(), Some(next));
    let mut selected = use_signal(|| None::<Release>);
    let data = state.data.read().clone();
    let loading = *state.loading.read();
    let error = state.error.read().clone();
    let mut retry = state.retry;

    let body = match data {
        None if loading => {
            rsx! { LoadingColumns { count: days_between(key.start, key.end).len().min(MAX_COLUMNS) } }
        }
        None => rsx! {
            EmptyState {
                icon: "⚠".to_string(),
                title: "Couldn't load releases".to_string(),
                message: error.clone().unwrap_or_default(),
                action_label: Some("Retry".to_string()),
                on_action: move |_| retry += 1,
            }
        },
        Some((shown, list)) => {
            let stale = shown != key;
            let days = days_between(shown.start, shown.end);
            let groups = group_by_day(&list.releases);
            let today = today();
            let n_days = days.len();
            if list.releases.is_empty() && !stale {
                rsx! {
                    EmptyState {
                        icon: "🗓".to_string(),
                        title: empty_message(&params),
                        message: "Try another range, or switch between Comics, Movies and All.".to_string(),
                    }
                }
            } else if n_days > MAX_COLUMNS {
                rsx! {
                    div {
                        class: if stale { "cal-agenda-wrap is-forced is-stale" } else { "cal-agenda-wrap is-forced" },
                        AgendaList { groups: groups.clone(), on_open: move |r| selected.set(Some(r)) }
                    }
                }
            } else {
                rsx! {
                    div {
                        class: if stale { "cal-columns is-stale" } else { "cal-columns" },
                        role: "grid",
                        aria_label: "Releases by day",
                        aria_busy: "{loading}",
                        style: "--cal-cols: {n_days}",
                        div {
                            class: "cal-columns-row",
                            role: "row",
                            for day in days {
                                DayColumn {
                                    key: "{day}",
                                    day,
                                    is_today: day == today,
                                    items: groups.get(&day).cloned().unwrap_or_default(),
                                    on_open: move |r| selected.set(Some(r)),
                                }
                            }
                        }
                    }
                    div {
                        class: if stale { "cal-agenda-wrap is-stale" } else { "cal-agenda-wrap" },
                        AgendaList { groups: groups.clone(), on_open: move |r| selected.set(Some(r)) }
                    }
                    if list.truncated {
                        p { class: "cal-note", "Showing the first {list.count} releases. Narrow the range to see the rest." }
                    }
                }
            }
        }
    };

    rsx! {
        StatusBanner { error: error.clone(), has_data: state.data.read().is_some(), on_retry: move |_| retry += 1 }
        {body}
        ReleaseDetail { release: selected(), on_close: move |_| selected.set(None) }
    }
}

#[component]
fn DayColumn(
    day: NaiveDate,
    is_today: bool,
    items: Vec<Release>,
    on_open: EventHandler<Release>,
) -> Element {
    let count = items.len();
    let noun = if count == 1 { "release" } else { "releases" };
    rsx! {
        div {
            class: if is_today { "cal-col is-today" } else { "cal-col" },
            role: "gridcell",
            aria_label: "{day.format(\"%A, %B %-d\")}: {count} {noun}",
            div {
                class: "cal-col-head",
                span { class: "cal-col-weekday", "{day.format(\"%a\")}" }
                span { class: "cal-col-date", "{day.format(\"%-d\")}" }
                if count > 0 {
                    span { class: "cal-col-count", "{count}" }
                }
            }
            div {
                class: "cal-col-body",
                for r in items {
                    ReleaseCard { key: "{r.id}", release: r.clone(), on_open: move |r| on_open.call(r) }
                }
            }
        }
    }
}
