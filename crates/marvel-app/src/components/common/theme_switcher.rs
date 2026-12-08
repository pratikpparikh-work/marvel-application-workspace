use dioxus::prelude::*;

use crate::stores::ui_store::use_ui;
use crate::stores::ui_store::ThemeMode;

#[derive(Props, Clone, PartialEq)]
pub struct ThemeSwitcherProps {
    pub compact: Option<bool>,
}

#[component]
pub fn ThemeSwitcher(props: ThemeSwitcherProps) -> Element {
    let mut ui = match use_ui() {
        Some(ui) => ui,
        None => {
            return rsx! { div { class: "theme-switcher", "Theme unavailable" } };
        }
    };

    let compact = props.compact.unwrap_or(false);
    let current = ui.read().theme;

    let btn_class = |mode: ThemeMode| -> String {
        let base = if compact { "theme-btn-sm" } else { "theme-btn" };
        if current == mode {
            format!("{} {}", base, "theme-btn-active")
        } else {
            base.to_string()
        }
    };

    let resolved = current.resolve();
    let icon = match resolved {
        "dark" => "🌙",
        "light" => "☀️",
        _ => "💻",
    };

    let mut on_select = move |mode: ThemeMode| {
        let mut store = ui.write();
        store.set_theme(mode);
    };

    rsx! {
        div {
            class: if compact { "theme-switcher compact" } else { "theme-switcher" },
            if !compact {
                span { class: "theme-current-icon", "{icon}" }
            }
            button {
                class: btn_class(ThemeMode::Light),
                onclick: move |_| on_select(ThemeMode::Light),
                "Light"
            }
            button {
                class: btn_class(ThemeMode::Dark),
                onclick: move |_| on_select(ThemeMode::Dark),
                "Dark"
            }
            button {
                class: btn_class(ThemeMode::System),
                onclick: move |_| on_select(ThemeMode::System),
                "System"
            }
        }
    }
}
