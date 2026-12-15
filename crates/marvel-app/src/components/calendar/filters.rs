use dioxus::prelude::*;

use crate::calendar::{CalendarParams, CalendarTab};
use crate::components::calendar::navigate;
use crate::components::common::{Tab, TabBar};

#[component]
pub fn CalendarFilters(params: CalendarParams, character_label: Option<String>) -> Element {
    let tabs = vec![
        Tab {
            id: "comic".into(),
            label: "Comics".into(),
        },
        Tab {
            id: "movie".into(),
            label: "Movies".into(),
        },
        Tab {
            id: "all".into(),
            label: "All".into(),
        },
    ];
    let p_tab = params.clone();
    let p_var = params.clone();
    let p_char = params.clone();
    rsx! {
        div {
            class: "cal-filters",
            div {
                class: "cal-tabs",
                TabBar {
                    tabs,
                    active_tab: params.tab.as_str().to_string(),
                    on_tab_change: move |id: String| {
                        if let Some(tab) = CalendarTab::parse(&id) {
                            navigate(&p_tab.with_tab(tab));
                        }
                    },
                }
            }
            if params.tab != CalendarTab::Movie {
                label {
                    class: "cal-toggle",
                    title: "Show variant covers (v)",
                    input {
                        r#type: "checkbox",
                        checked: params.variants,
                        onchange: move |_| navigate(&p_var.toggled_variants()),
                    }
                    span { "Variants" }
                }
            }
            if params.character.is_some() {
                span {
                    class: "chip cal-character-filter",
                    "Character: {character_label.clone().unwrap_or_else(|| \"selected\".to_string())}"
                    button {
                        class: "icon-btn",
                        r#type: "button",
                        aria_label: "Clear character filter",
                        onclick: move |_| {
                            let mut next = p_char.clone();
                            next.character = None;
                            navigate(&next);
                        },
                        "×"
                    }
                }
            }
        }
    }
}
