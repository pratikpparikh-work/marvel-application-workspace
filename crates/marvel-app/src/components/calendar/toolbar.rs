use chrono::NaiveDate;
use dioxus::prelude::*;

use crate::calendar::{today, CalendarParams, CalendarView};
use crate::components::calendar::{navigate, WEEK_START};

#[component]
pub fn CalendarToolbar(params: CalendarParams) -> Element {
    let (start, end) = params.range(WEEK_START);
    let label = params.label(WEEK_START);
    let p_today = params.clone();
    let p_prev = params.clone();
    let p_next = params.clone();
    let p_start = params.clone();
    let p_end = params.clone();
    let prev_label = format!("Previous {}", params.view.label().to_lowercase());
    let next_label = format!("Next {}", params.view.label().to_lowercase());

    rsx! {
        div {
            class: "cal-toolbar",
            div {
                class: "cal-toolbar-nav",
                button {
                    class: "btn btn-secondary btn-sm",
                    r#type: "button",
                    title: "Today (t)",
                    onclick: move |_| navigate(&p_today.today(today())),
                    "Today"
                }
                button {
                    class: "icon-btn cal-step",
                    r#type: "button",
                    aria_label: "{prev_label}",
                    title: "{prev_label} (←)",
                    onclick: move |_| navigate(&p_prev.stepped(-1)),
                    "‹"
                }
                button {
                    class: "icon-btn cal-step",
                    r#type: "button",
                    aria_label: "{next_label}",
                    title: "{next_label} (→)",
                    onclick: move |_| navigate(&p_next.stepped(1)),
                    "›"
                }
                h2 { class: "cal-range-label", aria_live: "polite", "{label}" }
            }
            div {
                class: "cal-toolbar-range",
                label {
                    class: "cal-date-field",
                    span { "From" }
                    input {
                        r#type: "date",
                        value: "{start}",
                        onchange: move |e: FormEvent| {
                            if let Ok(s) = NaiveDate::parse_from_str(&e.value(), "%Y-%m-%d") {
                                let (_, cur_end) = p_start.range(WEEK_START);
                                let end = if s > cur_end { s } else { cur_end };
                                if let Some(next) = p_start.with_explicit(s, end) {
                                    navigate(&next);
                                }
                            }
                        },
                    }
                }
                label {
                    class: "cal-date-field",
                    span { "To" }
                    input {
                        r#type: "date",
                        value: "{end}",
                        onchange: move |e: FormEvent| {
                            if let Ok(en) = NaiveDate::parse_from_str(&e.value(), "%Y-%m-%d") {
                                let (cur_start, _) = p_end.range(WEEK_START);
                                let s = if en < cur_start { en } else { cur_start };
                                if let Some(next) = p_end.with_explicit(s, en) {
                                    navigate(&next);
                                }
                            }
                        },
                    }
                }
            }
            div {
                class: "cal-views",
                role: "group",
                aria_label: "Calendar view",
                for (i, view) in CalendarView::ALL.into_iter().enumerate() {
                    {
                        let active = params.explicit.is_none() && params.view == view;
                        let p = params.clone();
                        rsx! {
                            button {
                                key: "{view.as_str()}",
                                class: if active { "cal-view-btn is-active" } else { "cal-view-btn" },
                                r#type: "button",
                                aria_pressed: "{active}",
                                title: "{view.label()} ({i + 1})",
                                onclick: move |_| navigate(&p.with_view(view)),
                                "{view.label()}"
                            }
                        }
                    }
                }
            }
        }
    }
}
