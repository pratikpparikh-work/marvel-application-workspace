use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub id: String,
    pub label: String,
}

#[derive(Props, Clone, PartialEq)]
pub struct TabBarProps {
    pub tabs: Vec<Tab>,
    pub active_tab: String,
    pub on_tab_change: EventHandler<String>,
}

#[allow(clippy::clone_on_copy)]
#[component]
pub fn TabBar(props: TabBarProps) -> Element {
    let active_idx = props
        .tabs
        .iter()
        .position(|t| t.id == props.active_tab)
        .unwrap_or(0);
    let tab_count = props.tabs.len().max(1);
    let indicator_width = 100.0 / tab_count as f64;
    let indicator_left = active_idx as f64 * indicator_width;

    rsx! {
        div {
            class: "tab-bar",
            {props.tabs.iter().enumerate().map(|(i, tab)| {
                let is_active = tab.id == props.active_tab;
                let class = if is_active { "tab tab-active" } else { "tab" };
                let tab = tab.clone();
                let on_tab_change = props.on_tab_change.clone();
                rsx! {
                    div {
                        key: "{i}",
                        class: "{class}",
                        onclick: move |_| {
                            if !is_active {
                                on_tab_change.call(tab.id.clone());
                            }
                        },
                        "{tab.label}"
                    }
                }
            })}
            div {
                class: "tab-indicator",
                style: "width: {indicator_width}%; left: {indicator_left}%",
            }
        }
    }
}
