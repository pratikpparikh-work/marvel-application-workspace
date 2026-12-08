use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct ButtonProps {
    pub text: String,
    pub on_click: EventHandler<()>,
    pub variant: Option<String>,
    pub loading: Option<bool>,
    pub disabled: Option<bool>,
}

#[component]
pub fn Button(props: ButtonProps) -> Element {
    let class = match props.variant.as_deref() {
        Some("secondary") => "btn btn-secondary",
        Some("danger") => "btn btn-danger",
        _ => "btn btn-primary",
    };
    let is_loading = props.loading.unwrap_or(false);
    let is_disabled = props.disabled.unwrap_or(false) || is_loading;
    rsx! {
        button {
            class: "{class}",
            disabled: is_disabled,
            onclick: move |_| {
                if !is_disabled {
                    props.on_click.call(())
                }
            },
            if is_loading {
                span { class: "spinner spinner-sm" }
                span { "Loading..." }
            } else {
                "{props.text}"
            }
        }
    }
}
