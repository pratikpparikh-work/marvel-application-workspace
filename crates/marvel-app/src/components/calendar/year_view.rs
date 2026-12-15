use std::collections::HashMap;

use chrono::{Datelike, NaiveDate};
use dioxus::prelude::*;

use crate::calendar::{month_grid, today, CalendarParams, CalendarView};
use crate::components::calendar::month_view::day_params;
use crate::components::calendar::page::{LoadingBlock, StatusBanner};
use crate::components::calendar::{key_for, navigate, WEEK_START};
use crate::components::common::EmptyState;
use crate::hooks::use_releases::use_release_summary;

fn level(total: u64) -> u8 {
    match total {
        0 => 0,
        1 => 1,
        2..=3 => 2,
        4..=6 => 3,
        _ => 4,
    }
}

#[component]
pub fn YearView(params: CalendarParams) -> Element {
    let key = key_for(&params);
    let state = use_release_summary(key.clone());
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
        Some((shown, summary)) => {
            let stale = shown != key;
            let year = shown.start.year();
            let counts: HashMap<NaiveDate, (u64, u64)> = summary
                .days
                .iter()
                .filter_map(|d| {
                    NaiveDate::parse_from_str(&d.date, "%Y-%m-%d")
                        .ok()
                        .map(|date| (date, (d.comics, d.movies)))
                })
                .collect();
            let today = today();
            rsx! {
                p { class: "cal-note", "{summary.total} releases in {year}" }
                div {
                    class: if stale { "cal-year is-stale" } else { "cal-year" },
                    for month in 1u32..=12 {
                        {
                            let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(shown.start);
                            let grid = month_grid(year, month, WEEK_START);
                            let pm = params.clone();
                            rsx! {
                                div {
                                    key: "{month}",
                                    class: "cal-mini",
                                    button {
                                        class: "cal-mini-title",
                                        r#type: "button",
                                        onclick: move |_| navigate(&CalendarParams { view: CalendarView::Month, anchor: first, explicit: None, ..pm.clone() }),
                                        "{first.format(\"%B\")}"
                                    }
                                    div {
                                        class: "cal-mini-grid",
                                        role: "grid",
                                        aria_label: "{first.format(\"%B %Y\")}",
                                        for week in grid {
                                            for day in week {
                                                if day.month() != month {
                                                    span { key: "{day}", class: "cal-mini-day is-blank" }
                                                } else {
                                                    {
                                                        let (comics, movies) = counts.get(&day).copied().unwrap_or((0, 0));
                                                        let lvl = level(comics + movies);
                                                        let p = params.clone();
                                                        let mut class = format!("cal-mini-day lvl-{lvl}");
                                                        if movies > 0 { class.push_str(" has-movie"); }
                                                        if day == today { class.push_str(" is-today"); }
                                                        rsx! {
                                                            button {
                                                                key: "{day}",
                                                                class: "{class}",
                                                                r#type: "button",
                                                                role: "gridcell",
                                                                aria_label: "{day.format(\"%b %-d\")}: {comics} comics, {movies} movies",
                                                                title: "{day.format(\"%b %-d\")}: {comics} comics, {movies} movies",
                                                                onclick: move |_| navigate(&day_params(&p, day)),
                                                                "{day.day()}"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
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
    }
}
