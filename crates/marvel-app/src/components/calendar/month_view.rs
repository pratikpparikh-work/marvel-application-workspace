use chrono::{Datelike, Duration, NaiveDate};
use dioxus::prelude::*;

use crate::api::types::Release;
use crate::calendar::{today, CalendarParams, CalendarView};
use crate::components::calendar::agenda_list::AgendaList;
use crate::components::calendar::page::{LoadingBlock, StatusBanner};
use crate::components::calendar::release_card::{ReleaseCard, ReleaseChip};
use crate::components::calendar::release_detail::ReleaseDetail;
use crate::components::calendar::{empty_message, group_by_day, key_for, navigate};
use crate::components::common::{EmptyState, Modal};
use crate::hooks::use_releases::use_releases;

const CHIPS_PER_DAY: usize = 3;
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

pub fn day_params(params: &CalendarParams, day: NaiveDate) -> CalendarParams {
    CalendarParams {
        view: CalendarView::Day,
        anchor: day,
        explicit: None,
        ..params.clone()
    }
}

#[component]
pub fn MonthView(params: CalendarParams) -> Element {
    let key = key_for(&params);
    let next = key_for(&params.stepped(1));
    let state = use_releases(key.clone(), Some(next));
    let mut selected = use_signal(|| None::<Release>);
    let mut popover = use_signal(|| None::<NaiveDate>);
    let data = state.data.read().clone();
    let loading = *state.loading.read();
    let error = state.error.read().clone();
    let mut retry = state.retry;

    let body = match data {
        None if loading => rsx! { LoadingBlock {} },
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
            let groups = group_by_day(&list.releases);
            let focus_month = (shown.start + Duration::days(15)).month();
            let today = today();
            let weeks: Vec<Vec<NaiveDate>> = (0..6)
                .map(|w| {
                    (0..7)
                        .map(|d| shown.start + Duration::days(w * 7 + d))
                        .collect()
                })
                .collect();
            let pop_items = popover()
                .and_then(|d| groups.get(&d).cloned())
                .unwrap_or_default();
            rsx! {
                if list.releases.is_empty() && !stale {
                    p { class: "cal-note", "{empty_message(&params)}." }
                }
                div {
                    class: if stale { "cal-month is-stale" } else { "cal-month" },
                    role: "grid",
                    aria_label: "Month",
                    aria_busy: "{loading}",
                    div {
                        class: "cal-month-head",
                        role: "row",
                        for w in WEEKDAYS {
                            div { key: "{w}", role: "columnheader", "{w}" }
                        }
                    }
                    for week in weeks {
                        div {
                            key: "{week.first().map(|d| d.to_string()).unwrap_or_default()}",
                            class: "cal-month-row",
                            role: "row",
                            for day in week {
                                {
                                    let items = groups.get(&day).cloned().unwrap_or_default();
                                    let count = items.len();
                                    let more = count.saturating_sub(CHIPS_PER_DAY);
                                    let shown_items: Vec<Release> = items.into_iter().take(CHIPS_PER_DAY).collect();
                                    let mut class = String::from("cal-month-cell");
                                    if day.month() != focus_month { class.push_str(" is-outside"); }
                                    if day == today { class.push_str(" is-today"); }
                                    let p = params.clone();
                                    rsx! {
                                        div {
                                            key: "{day}",
                                            class: "{class}",
                                            role: "gridcell",
                                            aria_label: "{day.format(\"%A, %B %-d\")}: {count} releases",
                                            button {
                                                class: "cal-month-daynum",
                                                r#type: "button",
                                                title: "Open day view",
                                                onclick: move |_| navigate(&day_params(&p, day)),
                                                "{day.format(\"%-d\")}"
                                            }
                                            for r in shown_items {
                                                ReleaseChip { key: "{r.id}", release: r.clone(), on_open: move |r| selected.set(Some(r)) }
                                            }
                                            if more > 0 {
                                                button {
                                                    class: "cal-more",
                                                    r#type: "button",
                                                    onclick: move |_| popover.set(Some(day)),
                                                    "+{more} more"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div {
                    class: if stale { "cal-agenda-wrap is-stale" } else { "cal-agenda-wrap" },
                    AgendaList {
                        groups: groups.clone().into_iter().filter(|(d, _)| d.month() == focus_month).collect(),
                        on_open: move |r| selected.set(Some(r)),
                    }
                }
                if let Some(day) = popover() {
                    Modal {
                        title: day.format("%A, %B %-d, %Y").to_string(),
                        show: true,
                        on_close: move |_| popover.set(None),
                        div {
                            class: "cal-popover-list",
                            for r in pop_items {
                                ReleaseCard {
                                    key: "{r.id}",
                                    release: r.clone(),
                                    on_open: move |r| {
                                        popover.set(None);
                                        selected.set(Some(r));
                                    },
                                }
                            }
                        }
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
