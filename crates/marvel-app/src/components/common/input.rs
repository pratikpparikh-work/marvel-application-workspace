use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct InputFieldProps {
    pub label: String,
    pub placeholder: String,
    pub value: String,
    pub on_change: EventHandler<String>,
    pub input_type: Option<String>,
    pub error: Option<String>,
    pub help_text: Option<String>,
}

#[component]
pub fn InputField(props: InputFieldProps) -> Element {
    let input_type = props.input_type.as_deref().unwrap_or("text");
    let input_class = if props.error.is_some() {
        "form-input form-input-error"
    } else {
        "form-input"
    };
    rsx! {
        div {
            class: "input-group",
            label { "{props.label}" }
            input {
                r#type: input_type,
                class: "{input_class}",
                placeholder: "{props.placeholder}",
                value: "{props.value}",
                oninput: move |e| props.on_change.call(e.value()),
            }
            if let Some(help) = &props.help_text {
                p { class: "form-help", "{help}" }
            }
            if let Some(err) = &props.error {
                p { class: "form-error", "{err}" }
            }
        }
    }
}
