use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::api::types::Release;
use crate::app::Route;
use crate::components::calendar::release_card::{KindBadge, ReleaseCover};
use crate::components::common::Modal;

#[component]
pub fn ReleaseDetail(release: Option<Release>, on_close: EventHandler<()>) -> Element {
    let Some(r) = release else {
        return rsx! {};
    };
    let date_label = r
        .date()
        .map(|d| d.format("%A, %B %-d, %Y").to_string())
        .unwrap_or_else(|| r.release_date.clone());
    let mut rows: Vec<(&'static str, String)> = vec![("Release date", date_label)];
    if let Some(prev) = r
        .previous_date
        .as_deref()
        .and_then(|p| chrono::NaiveDate::parse_from_str(p, "%Y-%m-%d").ok())
    {
        rows.push(("Moved from", prev.format("%B %-d, %Y").to_string()));
    }
    if r.is_movie() {
        if let Some(v) = &r.director {
            rows.push(("Director", v.clone()));
        }
        if let Some(v) = r.runtime_label() {
            rows.push(("Runtime", v));
        }
        if let Some(v) = &r.rated {
            rows.push(("Rated", v.clone()));
        }
        if !r.genres.is_empty() {
            rows.push(("Genres", r.genres.join(", ")));
        }
        if let Some(v) = r.imdb_rating {
            rows.push(("IMDb rating", format!("{v:.1} / 10")));
        }
    } else {
        if let Some(v) = &r.series {
            rows.push(("Series", v.clone()));
        }
        if let Some(v) = &r.issue_number {
            rows.push(("Issue", format!("#{v}")));
        }
        if !r.creators.is_empty() {
            rows.push(("Creators", r.creators.join(", ")));
        }
        if let Some(v) = r.price_label() {
            rows.push(("Price", v));
        }
        if let Some(v) = &r.foc_date {
            rows.push(("Final order cutoff", v.clone()));
        }
    }
    rows.push(("Source", r.source.clone()));

    rsx! {
        Modal {
            title: r.title.clone(),
            show: true,
            on_close: move |_| on_close.call(()),
            div {
                class: "cal-detail",
                ReleaseCover { release: r.clone(), class: "cal-detail-cover".to_string() }
                div {
                    class: "cal-detail-body",
                    div { class: "cal-card-badges", KindBadge { release: r.clone() } }
                    if r.date_may_change {
                        p { class: "cal-detail-note", "Announced date. It may change before release." }
                    }
                    dl {
                        class: "cal-detail-rows",
                        for (label, value) in rows {
                            div {
                                key: "{label}",
                                dt { "{label}" }
                                dd { "{value}" }
                            }
                        }
                    }
                    if let Some(desc) = &r.description {
                        p { class: "cal-detail-desc", "{desc}" }
                    }
                    if !r.characters.is_empty() {
                        div {
                            class: "cal-detail-characters",
                            h3 { "Characters" }
                            div {
                                class: "chip-row",
                                for c in r.characters.clone() {
                                    button {
                                        key: "{c.id}",
                                        class: "chip",
                                        r#type: "button",
                                        onclick: move |_| {
                                            on_close.call(());
                                            if let Some(router) = root_router() {
                                                let _ = router.push(Route::CharacterDetail { id: c.id.clone() });
                                            }
                                        },
                                        "{c.alias}"
                                    }
                                }
                            }
                        }
                    }
                    if let Some(url) = &r.imdb_url {
                        a {
                            class: "btn btn-secondary btn-sm cal-imdb",
                            href: "{url}",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "View on IMDb ↗"
                        }
                    }
                }
            }
        }
    }
}
