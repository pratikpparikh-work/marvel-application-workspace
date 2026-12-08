use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct PaginationProps {
    pub current_page: usize,
    pub total_pages: usize,
    pub disabled: Option<bool>,
    pub on_page_change: EventHandler<usize>,
}

#[component]
pub fn Pagination(props: PaginationProps) -> Element {
    let is_disabled = props.disabled.unwrap_or(false);
    let can_prev = !is_disabled && props.current_page > 1;
    let can_next = !is_disabled && props.current_page < props.total_pages;

    let page_info = format!("Page {} of {}", props.current_page, props.total_pages);

    rsx! {
        nav { class: "pagination", aria_label: "pagination" }
        div {
            class: "pagination",
            button {
                class: "btn btn-secondary btn-sm",
                disabled: !can_prev,
                aria_disabled: !can_prev,
                onclick: move |_| {
                    if can_prev {
                        props.on_page_change.call(props.current_page - 1);
                    }
                },
                "Previous"
            }
            span { class: "pagination-info", aria_current: "page", "{page_info}" }
            button {
                class: "btn btn-secondary btn-sm",
                disabled: !can_next,
                aria_disabled: !can_next,
                onclick: move |_| {
                    if can_next {
                        props.on_page_change.call(props.current_page + 1);
                    }
                },
                "Next"
            }
        }
    }
}
