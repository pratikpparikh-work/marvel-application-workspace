use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::app::Route;
use crate::calendar::{today, CalendarParams, CalendarView, RawParams};
use crate::components::calendar::calendar_route;
use crate::components::calendar::columns_view::ColumnsView;
use crate::components::calendar::filters::CalendarFilters;
use crate::components::calendar::month_view::MonthView;
use crate::components::calendar::toolbar::CalendarToolbar;
use crate::components::calendar::year_view::YearView;
use crate::components::common::Skeleton;
use crate::hooks::{use_api_client, use_auth};

#[component]
pub fn CalendarPage(
    view: String,
    date: String,
    start: String,
    end: String,
    tab: String,
    variants: String,
    character: String,
) -> Element {
    let auth = use_auth();
    let authed = auth
        .as_ref()
        .map(|a| a.store.read().is_authenticated())
        .unwrap_or(false);

    let raw = RawParams {
        view,
        date,
        start,
        end,
        tab,
        variants,
        character,
    };
    let (params, corrected) = CalendarParams::from_raw(&raw, today());

    use_effect(use_reactive(
        (&corrected, &params),
        |(corrected, params)| {
            if corrected {
                if let Some(router) = root_router() {
                    let _ = router.replace(calendar_route(&params));
                }
            }
        },
    ));

    let client = use_api_client().map(|c| c.read().clone());
    let character_label = use_resource(use_reactive((&params.character,), move |(id,)| {
        let client = client.clone();
        async move {
            match (client, id) {
                (Some(c), Some(id)) => c.get_character(&id).await.ok().map(|ch| ch.alias),
                _ => None,
            }
        }
    }));

    if !authed {
        if let Some(r) = root_router() {
            let _ = r.push(Route::Login {});
        }
        return rsx! { div { class: "text-center mt-4", "Redirecting to login..." } };
    }

    let label = character_label.read().clone().flatten();
    let view_body = match (params.explicit, params.view) {
        (None, CalendarView::Year) => rsx! { YearView { params: params.clone() } },
        (None, CalendarView::Month) => rsx! { MonthView { params: params.clone() } },
        _ => rsx! { ColumnsView { params: params.clone() } },
    };

    rsx! {
        section {
            class: "page calendar-page",
            header {
                class: "page-header",
                div {
                    h1 { class: "page-title", "Release Calendar" }
                    p { class: "page-subtitle", "Marvel comics on sale and films in theaters" }
                }
            }
            CalendarToolbar { params: params.clone() }
            CalendarFilters { params: params.clone(), character_label: label }
            {view_body}
        }
    }
}

#[component]
pub fn StatusBanner(error: Option<String>, has_data: bool, on_retry: EventHandler<()>) -> Element {
    match error {
        Some(err) if has_data => rsx! {
            div {
                class: "cal-banner",
                role: "status",
                span { "Couldn't refresh. Showing the last loaded releases." }
                span { class: "cal-banner-detail", "{err}" }
                button {
                    class: "btn btn-secondary btn-sm",
                    r#type: "button",
                    onclick: move |_| on_retry.call(()),
                    "Retry"
                }
            }
        },
        _ => rsx! {},
    }
}

#[component]
pub fn LoadingColumns(count: usize) -> Element {
    let n = count.max(1);
    let cols: Vec<usize> = (0..n).collect();
    rsx! {
        div {
            class: "cal-columns",
            aria_busy: "true",
            style: "--cal-cols: {n}",
            div {
                class: "cal-columns-row",
                for i in cols {
                    div {
                        key: "{i}",
                        class: "cal-col",
                        Skeleton { class: "cal-skel-head".to_string() }
                        Skeleton { class: "cal-skel-card".to_string() }
                        Skeleton { class: "cal-skel-card".to_string() }
                    }
                }
            }
        }
    }
}

#[component]
pub fn LoadingBlock() -> Element {
    rsx! {
        div {
            class: "cal-loading",
            aria_busy: "true",
            Skeleton { class: "cal-skel-block".to_string() }
        }
    }
}
