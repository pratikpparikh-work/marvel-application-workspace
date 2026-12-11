use dioxus::prelude::*;

#[component]
pub fn Footer() -> Element {
    rsx! {
        footer {
            class: "footer",
            span { "Marvel Character Manager" }
            span {
                class: "footer-keys",
                kbd { "⌘K" } " search  ·  "
                kbd { "g" } " " kbd { "c" } " characters  ·  "
                kbd { "?" } " all shortcuts"
            }
        }
    }
}
