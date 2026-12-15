use dioxus::prelude::*;

use crate::api::types::Release;

#[component]
pub fn ReleaseCover(release: Release, class: String) -> Element {
    let mut broken = use_signal(|| false);
    let kind = if release.is_movie() { "movie" } else { "comic" };
    match release.image_url.clone() {
        Some(url) if !broken() => rsx! {
            img {
                class: "{class}",
                src: "{url}",
                alt: "",
                loading: "lazy",
                onerror: move |_| broken.set(true),
            }
        },
        _ => rsx! {
            div {
                class: "{class} cal-cover-fallback cal-{kind}",
                aria_hidden: "true",
                if release.is_movie() { "🎬" } else { "📖" }
            }
        },
    }
}

#[component]
pub fn KindBadge(release: Release) -> Element {
    rsx! {
        span {
            class: if release.is_movie() { "cal-badge cal-badge-movie" } else { "cal-badge cal-badge-comic" },
            if release.is_movie() { "Movie" } else { "Comic" }
        }
        if release.is_variant {
            span { class: "cal-badge cal-badge-variant", "Variant" }
        }
        if release.status == "announced" {
            span { class: "cal-badge cal-badge-announced", title: "Release date may change", "Announced" }
        } else if release.date_may_change {
            span { class: "cal-badge cal-badge-announced", title: "Release date may change", "Date may change" }
        }
        if release.status == "cancelled" {
            span { class: "cal-badge cal-badge-cancelled", "Cancelled" }
        }
        if release.sync_state == "needs_review" {
            span { class: "cal-badge cal-badge-review", title: "OMDb data didn't match; check this entry", "Needs review" }
        }
    }
}

#[component]
pub fn ReleaseCard(release: Release, on_open: EventHandler<Release>) -> Element {
    let r = release.clone();
    let kind = if release.is_movie() { "movie" } else { "comic" };
    let issue = release
        .issue_number
        .clone()
        .filter(|_| !release.is_movie())
        .map(|n| format!("#{n}"))
        .filter(|tag| !release.title.contains(tag.as_str()));
    let meta = if release.is_movie() {
        release.runtime_label()
    } else {
        release.price_label()
    };
    rsx! {
        button {
            class: "cal-card cal-{kind}",
            r#type: "button",
            aria_label: "{release.title}, {kind}",
            onclick: move |_| on_open.call(r.clone()),
            ReleaseCover { release: release.clone(), class: "cal-card-cover".to_string() }
            div {
                class: "cal-card-body",
                div { class: "cal-card-badges", KindBadge { release: release.clone() } }
                div {
                    class: "cal-card-title",
                    "{release.title}"
                    if let Some(issue) = issue {
                        span { class: "cal-card-issue", " {issue}" }
                    }
                }
                if let Some(sub) = release.subtitle() {
                    div { class: "cal-card-sub", "{sub}" }
                }
                if let Some(meta) = meta {
                    div { class: "cal-card-meta", "{meta}" }
                }
            }
        }
    }
}

#[component]
pub fn ReleaseChip(release: Release, on_open: EventHandler<Release>) -> Element {
    let r = release.clone();
    let kind = if release.is_movie() { "movie" } else { "comic" };
    rsx! {
        button {
            class: "cal-chip cal-{kind}",
            r#type: "button",
            title: "{release.title}",
            onclick: move |e: MouseEvent| {
                e.stop_propagation();
                on_open.call(r.clone());
            },
            span { class: "cal-chip-dot", aria_hidden: "true" }
            span { class: "cal-chip-label", "{release.title}" }
        }
    }
}
