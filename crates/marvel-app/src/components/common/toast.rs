use dioxus::prelude::*;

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
}

#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub id: usize,
    pub message: String,
    pub toast_type: ToastType,
    pub duration: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToastStore {
    pub toasts: Vec<Toast>,
    next_id: usize,
}

impl ToastStore {
    pub fn add(&mut self, message: String, toast_type: ToastType, duration: Option<u64>) {
        let toast = Toast {
            id: self.next_id,
            message,
            toast_type,
            duration,
        };
        self.next_id += 1;
        self.toasts.push(toast);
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
    let toast_store = use_signal(ToastStore::default);
    provide_context(toast_store);
    rsx! {
        div {
            class: "toast-container",
            {toast_store.read().toasts.iter().map(|t| rsx! {
                ToastItem { key: "{t.id}", toast: t.clone() }
            })}
        }
        {props.children}
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct ToastItemProps {
    toast: Toast,
}

#[component]
fn ToastItem(props: ToastItemProps) -> Element {
    let toast = &props.toast;
    let toast_store = try_use_context::<Signal<ToastStore>>();
    let toast_id = toast.id;
    let message = toast.message.clone();
    let css_class = toast.toast_type.css_class();

    rsx! {
        div {
            class: "toast {css_class}",
            button {
                class: "toast-dismiss",
                onclick: move |_| {
                    if let Some(store) = toast_store {
                        let mut s = store;
                        s.write().remove(toast_id);
                    }
                },
                "×",
            }
            span { "{message}" }
        }
    }
}

pub fn use_toast() -> Option<Signal<ToastStore>> {
    try_use_context::<Signal<ToastStore>>()
}
