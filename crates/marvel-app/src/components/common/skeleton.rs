use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct SkeletonProps {
    pub class: Option<String>,
}

#[component]
pub fn Skeleton(props: SkeletonProps) -> Element {
    let class = props.class.unwrap_or_default();
    rsx! {
        div { class: "skeleton {class}" }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct SkeletonTextProps {
    pub lines: usize,
    pub class: Option<String>,
}

#[component]
pub fn SkeletonText(props: SkeletonTextProps) -> Element {
    let extra_class = props.class.unwrap_or_default();
    let lines: Vec<usize> = (0..props.lines.saturating_sub(1)).collect();
    rsx! {
        div {
            class: "skeleton-text-container {extra_class}",
            for i in lines {
                div { key: "{i}", class: "skeleton skeleton-text" }
            }
            if props.lines > 0 {
                div { class: "skeleton skeleton-text-short" }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct SkeletonGridProps {
    #[props(default = 8)]
    pub count: usize,
    #[props(default = "portrait".to_string())]
    pub variant: String,
}

#[component]
pub fn SkeletonGrid(props: SkeletonGridProps) -> Element {
    let items: Vec<usize> = (0..props.count).collect();
    let grid = if props.variant == "portrait" {
        "gallery"
    } else {
        "tile-grid"
    };
    rsx! {
        div {
            class: "{grid}",
            aria_busy: "true",
            for i in items {
                div {
                    key: "{i}",
                    class: "skeleton-card skeleton-{props.variant}",
                    div { class: "skeleton skeleton-media" }
                    div { class: "skeleton skeleton-text" }
                    div { class: "skeleton skeleton-text-short" }
                }
            }
        }
    }
}
