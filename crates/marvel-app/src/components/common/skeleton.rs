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
            {lines.iter().map(|i| rsx! {
                div { key: "{i}", class: "skeleton skeleton-text mb-2" }
            })}
            if props.lines > 0 {
                div { class: "skeleton skeleton-text-short" }
            }
        }
    }
}
