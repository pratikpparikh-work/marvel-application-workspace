use dioxus::prelude::*;

use crate::api::types::{CreateRosterRequest, RosterResponse};
use crate::components::common::InputField;

#[derive(Props, Clone, PartialEq)]
pub struct RosterFormProps {
    pub initial_data: Option<RosterResponse>,
    pub on_submit: EventHandler<CreateRosterRequest>,
    pub on_cancel: EventHandler<()>,
}

#[allow(clippy::clone_on_copy)]
#[component]
pub fn RosterForm(props: RosterFormProps) -> Element {
    let is_edit = props.initial_data.is_some();
    let initial = props.initial_data.as_ref();
    let mut name = use_signal(|| initial.map(|d| d.name.clone()).unwrap_or_default());

    let is_valid = !name.read().is_empty();

    rsx! {
        form {
            onsubmit: move |e| {
                e.prevent_default();
                if is_valid {
                    props.on_submit.call(CreateRosterRequest {
                        name: name.read().clone(),
                    });
                }
            },
            div {
                class: "input-group",
                InputField {
                    label: "Roster Name".to_string(),
                    placeholder: "My Awesome Roster".to_string(),
                    value: "{name.read()}",
                    on_change: move |v| name.set(v),
                    input_type: None,
                    error: None,
                    help_text: None,
                }
            }
            div {
                class: "flex gap-2 mt-4",
                button {
                    r#type: "submit",
                    class: "btn btn-primary",
                    disabled: !is_valid,
                    if is_edit { "Update" } else { "Create" }
                }
                button {
                    r#type: "button",
                    class: "btn btn-secondary",
                    onclick: move |_| props.on_cancel.call(()),
                    "Cancel",
                }
            }
        }
    }
}
