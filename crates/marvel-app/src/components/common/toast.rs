use dioxus::prelude::*;

use crate::stores::library_store::{use_library, UndoAction};
use crate::util::sleep_ms;

#[derive(Clone, Debug, PartialEq)]
pub enum ToastType {
    Success,
    Error,
    Warning,
    Info,
}

impl ToastType {
    fn css_class(&self) -> &'static str {
        match self {
            ToastType::Success => "toast-success",
            ToastType::Error => "toast-error",
            ToastType::Warning => "toast-warning",
            ToastType::Info => "toast-info",
        }
    }

    fn icon(&self) -> &'static str {
        match self {
            ToastType::Success => "✓",
            ToastType::Error => "!",
            ToastType::Warning => "!",
            ToastType::Info => "i",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToastAction {
    pub label: String,
    pub undo: UndoAction,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub id: usize,
    pub message: String,
    pub toast_type: ToastType,
    pub duration: Option<u64>,
    pub action: Option<ToastAction>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToastStore {
    pub toasts: Vec<Toast>,
    next_id: usize,
}

const MAX_TOASTS: usize = 4;

impl ToastStore {
    pub fn add(&mut self, message: String, toast_type: ToastType, duration: Option<u64>) {
        self.push(message, toast_type, duration, None);
    }

    pub fn add_with_undo(&mut self, message: String, undo: UndoAction, duration: u64) -> usize {
        self.push(
            message,
            ToastType::Info,
            Some(duration),
            Some(ToastAction {
                label: "Undo".to_string(),
                undo,
            }),
        )
    }

    fn push(
        &mut self,
        message: String,
        toast_type: ToastType,
        duration: Option<u64>,
        action: Option<ToastAction>,
    ) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        self.toasts.push(Toast {
            id,
            message,
            toast_type,
            duration,
            action,
        });
        if self.toasts.len() > MAX_TOASTS {
            let overflow = self.toasts.len() - MAX_TOASTS;
            self.toasts.drain(0..overflow);
        }
        id
    }

    pub fn remove(&mut self, id: usize) {
        self.toasts.retain(|t| t.id != id);
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ToastProviderProps {
    pub children: Element,
}

#[component]
pub fn ToastProvider(props: ToastProviderProps) -> Element {
    let toast_store = crate::util::use_root_signal(ToastStore::default);
    use_context_provider(|| toast_store);
    rsx! {
        {props.children}
    }
}

#[component]
pub fn ToastViewport() -> Element {
    let Some(toast_store) = use_toast() else {
        return rsx! {};
    };
    let toasts = toast_store.read().toasts.clone();
    rsx! {
        div {
            class: "toast-container",
            role: "status",
            aria_live: "polite",
            for t in toasts {
                ToastItem { key: "{t.id}", toast: t.clone() }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ToastItemProps {
    toast: Toast,
}

#[component]
fn ToastItem(props: ToastItemProps) -> Element {
    let toast = props.toast.clone();
    let toast_store = use_toast();
    let library = use_library();
    let toast_id = toast.id;
    let duration = toast.duration.unwrap_or(4000);

    use_hook(move || {
        if let Some(mut store) = toast_store {
            spawn(async move {
                sleep_ms(duration).await;
                store.write().remove(toast_id);
            });
        }
    });

    let dismiss = move |_| {
        if let Some(mut store) = toast_store {
            store.write().remove(toast_id);
        }
    };

    let css_class = toast.toast_type.css_class();
    let icon = toast.toast_type.icon();
    let action = toast.action.clone();

    rsx! {
        div {
            class: "toast {css_class}",
            style: "--toast-duration: {duration}ms",
            span { class: "toast-icon", "{icon}" }
            span { class: "toast-message", "{toast.message}" }
            if let Some(action) = action {
                button {
                    class: "toast-action",
                    onclick: move |_| {
                        if let Some(lib) = library {
                            lib.undo(action.undo.clone());
                        }
                        if let Some(mut store) = toast_store {
                            store.write().remove(toast_id);
                        }
                    },
                    "{action.label}"
                }
            }
            button {
                class: "toast-dismiss",
                aria_label: "Dismiss",
                onclick: dismiss,
                "×"
            }
            div { class: "toast-progress" }
        }
    }
}

pub fn use_toast() -> Option<Signal<ToastStore>> {
    try_use_context::<Signal<ToastStore>>()
}

pub fn notify(message: impl Into<String>, toast_type: ToastType) {
    if let Some(mut store) = try_consume_context::<Signal<ToastStore>>() {
        let duration = if toast_type == ToastType::Error {
            6000
        } else {
            3000
        };
        store
            .write()
            .add(message.into(), toast_type, Some(duration));
    }
}
