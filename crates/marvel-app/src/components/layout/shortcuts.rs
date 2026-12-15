use dioxus::prelude::*;

use crate::stores::ui_store::use_ui;

const SHORTCUTS: [(&str, &str); 15] = [
    ("⌘K / Ctrl K", "Open search"),
    ("/", "Open search"),
    ("?", "Show this help"),
    ("Esc", "Close overlays"),
    ("g c", "Go to Characters"),
    ("g t", "Go to Teams"),
    ("g p", "Go to Powers"),
    ("g f", "Go to Favorites"),
    ("g r", "Go to Rosters"),
    ("g l", "Go to Release calendar"),
    ("t", "Calendar: jump to today"),
    ("← →", "Calendar: previous / next"),
    (
        "1 … 6",
        "Calendar: day, 3 days, work week, week, month, year",
    ),
    ("v", "Calendar: toggle variants"),
    ("↑ ↓ ↵", "Move and open in search results"),
];

#[component]
pub fn ShortcutsHelp() -> Element {
    let Some(mut ui) = use_ui() else {
        return rsx! {};
    };
    rsx! {
        div {
            class: "palette-overlay",
            onclick: move |_| ui.write().shortcuts_open = false,
            div {
                class: "palette shortcuts",
                role: "dialog",
                aria_label: "Keyboard shortcuts",
                onclick: move |e: MouseEvent| e.stop_propagation(),
                div {
                    class: "shortcuts-header",
                    h2 { "Keyboard shortcuts" }
                    button {
                        class: "icon-btn",
                        aria_label: "Close",
                        onclick: move |_| ui.write().shortcuts_open = false,
                        "×"
                    }
                }
                dl {
                    class: "shortcut-list",
                    for (keys, what) in SHORTCUTS {
                        div {
                            key: "{keys}",
                            dt {
                                for k in keys.split(' ') {
                                    kbd { "{k}" }
                                }
                            }
                            dd { "{what}" }
                        }
                    }
                }
            }
        }
    }
}
