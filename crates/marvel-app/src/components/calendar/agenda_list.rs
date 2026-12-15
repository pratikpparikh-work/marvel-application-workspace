use std::collections::BTreeMap;

use chrono::NaiveDate;
use dioxus::prelude::*;

use crate::api::types::Release;
use crate::components::calendar::release_card::ReleaseCard;

#[component]
pub fn AgendaList(
    groups: BTreeMap<NaiveDate, Vec<Release>>,
    on_open: EventHandler<Release>,
) -> Element {
    rsx! {
        div {
            class: "cal-agenda",
            role: "list",
            for (day, items) in groups {
                section {
                    key: "{day}",
                    class: "cal-agenda-day",
                    role: "listitem",
                    h3 { class: "cal-agenda-date", "{day.format(\"%a, %b %-d\")}" }
                    for r in items {
                        ReleaseCard { key: "{r.id}", release: r.clone(), on_open: move |r| on_open.call(r) }
                    }
                }
            }
        }
    }
}
