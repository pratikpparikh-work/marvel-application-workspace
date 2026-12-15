pub mod agenda_list;
pub mod character_releases;
pub mod columns_view;
pub mod filters;
pub mod month_view;
pub mod page;
pub mod release_card;
pub mod release_detail;
pub mod toolbar;
pub mod year_view;

use std::collections::BTreeMap;

use chrono::{NaiveDate, Weekday};

use crate::api::types::Release;
use crate::app::Route;
use crate::calendar::{CalendarParams, CalendarView};
use crate::hooks::use_releases::ReleaseKey;

pub use character_releases::CharacterReleases;
pub use page::CalendarPage;

pub const WEEK_START: Weekday = Weekday::Sun;

pub fn calendar_route(params: &CalendarParams) -> Route {
    let raw = params.to_raw();
    Route::CalendarPage {
        view: raw.view,
        date: raw.date,
        start: raw.start,
        end: raw.end,
        tab: raw.tab,
        variants: raw.variants,
        character: raw.character,
    }
}

pub fn default_calendar_route(view: CalendarView) -> Route {
    let params = CalendarParams::defaults(crate::calendar::today()).with_view(view);
    calendar_route(&params)
}

pub fn navigate(params: &CalendarParams) {
    if let Some(router) = dioxus_router::root_router() {
        let _ = router.push(calendar_route(params));
    }
}

pub fn key_for(params: &CalendarParams) -> ReleaseKey {
    let (start, end) = params.range(WEEK_START);
    ReleaseKey {
        start,
        end,
        kind: params.tab.as_str().to_string(),
        variants: params.variants,
        character: params.character.clone(),
    }
}

pub fn group_by_day(releases: &[Release]) -> BTreeMap<NaiveDate, Vec<Release>> {
    let mut map: BTreeMap<NaiveDate, Vec<Release>> = BTreeMap::new();
    for r in releases {
        if let Some(date) = r.date() {
            map.entry(date).or_default().push(r.clone());
        }
    }
    map
}

pub fn empty_message(params: &CalendarParams) -> String {
    let what = match params.tab {
        crate::calendar::CalendarTab::Comic => "comics",
        crate::calendar::CalendarTab::Movie => "movies",
        crate::calendar::CalendarTab::All => "releases",
    };
    let when = match (params.explicit, params.view) {
        (Some(_), _) => "in this range",
        (None, CalendarView::Day) => "on this day",
        (None, CalendarView::ThreeDay) => "in these 3 days",
        (None, CalendarView::WorkWeek) => "this work week",
        (None, CalendarView::Week) => "this week",
        (None, CalendarView::Month) => "this month",
        (None, CalendarView::Year) => "this year",
    };
    format!("No {what} {when}")
}
