use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::api::types::RosterResponse;
use crate::app::Route;

#[derive(Props, Clone, PartialEq)]
pub struct RosterCardProps {
    pub roster: RosterResponse,
}

#[allow(clippy::clone_on_copy)]
#[component]
pub fn RosterCard(props: RosterCardProps) -> Element {
    let r = &props.roster;
    let roster_id = r.id.clone();

    rsx! {
        div {
            class: "roster-card card",
            onclick: move |_| {
                if let Some(router) = root_router() {
                    let _ = router.push(Route::RosterDetail { id: roster_id.clone() });
                }
            },
            div {
                class: "card-header",
                h3 { "{r.name}" }
            }
            div {
                class: "card-body",
                p { class: "text-muted", "{r.characters.len()} characters" }
            }
        }
    }
}
