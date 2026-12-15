use dioxus::prelude::*;

use crate::stores::ui_store::use_ui;
use crate::stores::ui_store::ThemeMode;

#[derive(Props, Clone, PartialEq)]
pub struct ThemeSwitcherProps {
    pub compact: Option<bool>,
}

fn icon(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::Dark => "☾",
        ThemeMode::Light => "☀",
        ThemeMode::System => "◐",
    }
}

#[component]
pub fn ThemeSwitcher(props: ThemeSwitcherProps) -> Element {
    let Some(mut ui) = use_ui() else {
        return rsx! {};
    };
    let current = ui.read().theme;
    let next = current.next();
    let show_label = !props.compact.unwrap_or(false);

    rsx! {
        button {
            r#type: "button",
            class: "icon-btn theme-toggle",
            title: "Theme: {current.label()} (switch to {next.label()})",
            aria_label: "Switch theme to {next.label()}",
            onclick: move |_| ui.write().set_theme(next),
            span { class: "theme-icon", "{icon(current)}" }
            if show_label {
                span { class: "theme-label", "{current.label()}" }
            }
        }
    }
}
