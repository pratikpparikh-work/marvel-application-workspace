use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::app::Route;
use crate::components::common::toast::{ToastStore, ToastType};
use crate::components::common::{InputField, ThemeSwitcher};
use crate::hooks::use_api_client;
use crate::hooks::use_auth;

#[allow(clippy::clone_on_copy)]
#[component]
pub fn Register() -> Element {
    let api_client = use_api_client();
    let auth = use_auth();
    let toast_store = try_use_context::<Signal<ToastStore>>();
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut confirm_password = use_signal(String::new);
    let loading = use_signal(|| false);
    let email_error = use_signal(|| None::<String>);
    let password_error = use_signal(|| None::<String>);
    let confirm_error = use_signal(|| None::<String>);

    let already_authenticated = auth
        .as_ref()
        .map(|a| a.store.read().is_authenticated())
        .unwrap_or(false);

    if already_authenticated {
        if let Some(r) = root_router() {
            let _ = r.push(Route::CharacterList {});
        }
        return rsx! { div { class: "text-center mt-4", "Redirecting to characters..." } };
    }

    let mut submit = {
        let email = email.clone();
        let password = password.clone();
        let confirm_password = confirm_password.clone();
        let mut email_error = email_error.clone();
        let mut password_error = password_error.clone();
        let mut confirm_error = confirm_error.clone();
        let mut loading = loading.clone();
        let client = api_client.as_ref().map(|c| c.read().clone());
        let toast = toast_store.clone();
        move |_| {
            let mut valid = true;
            if email.read().is_empty() || !email.read().contains('@') {
                email_error.set(Some("Please enter a valid email address".to_string()));
                valid = false;
            } else {
                email_error.set(None);
            }
            if password.read().len() < 8 {
                password_error.set(Some("Password must be at least 8 characters".to_string()));
                valid = false;
            } else if !password.read().chars().any(|c| c.is_ascii_uppercase()) {
                password_error.set(Some(
                    "Password must contain at least one uppercase letter".to_string(),
                ));
                valid = false;
            } else if !password.read().chars().any(|c| c.is_ascii_lowercase()) {
                password_error.set(Some(
                    "Password must contain at least one lowercase letter".to_string(),
                ));
                valid = false;
            } else if !password.read().chars().any(|c| c.is_ascii_digit()) {
                password_error.set(Some("Password must contain at least one digit".to_string()));
                valid = false;
            } else {
                password_error.set(None);
            }
            if *confirm_password.read() != *password.read() {
                confirm_error.set(Some("Passwords do not match".to_string()));
                valid = false;
            } else {
                confirm_error.set(None);
            }

            if !valid {
                return;
            }

            loading.set(true);
            let email_val = email.read().clone();
            let password_val = password.read().clone();
            let c = client.clone();
            let mut email_error = email_error.clone();
            let mut password_error = password_error.clone();
            let mut loading = loading.clone();
            let t = toast.clone();

            spawn(async move {
                if let Some(api) = c {
                    match api.register(&email_val, &password_val).await {
                        Ok(_) => {
                            if let Some(mut t) = t.clone() {
                                t.with_mut(|s| {
                                    s.add(
                                        "Registration successful! Please log in.".to_string(),
                                        ToastType::Success,
                                        Some(4000),
                                    )
                                });
                            }
                            if let Some(r) = root_router() {
                                let _ = r.push(Route::Login {});
                            }
                        }
                        Err(e) => {
                            if let Some(mut t) = t {
                                t.with_mut(|s| {
                                    s.add(
                                        format!("Registration failed: {}", e),
                                        ToastType::Error,
                                        Some(5000),
                                    )
                                });
                            }
                            if e.to_lowercase().contains("email") {
                                email_error.set(Some(e.clone()));
                            }
                            if e.to_lowercase().contains("password") {
                                password_error.set(Some(e.clone()));
                            }
                        }
                    }
                }
                loading.set(false);
            });
        }
    };

    rsx! {
        div {
            class: "auth-page",
            div {
                class: "auth-hero",
                span { class: "brand-mark large", "M" }
                h1 { class: "auth-hero-title", "Marvel Character Manager" }
                p { class: "auth-hero-text", "Browse a gallery of heroes and villains, favorite the ones you love and assemble your own rosters." }
            }
        form {
            class: "auth-form",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                if !*loading.peek() {
                    submit(());
                }
            },
            ThemeSwitcher { compact: Some(true) }
            h2 { class: "auth-title", "Create your account" }
            p { class: "auth-subtitle", "Start building rosters of your favorite characters." }
            InputField {
                label: "Email".to_string(),
                placeholder: "you@example.com".to_string(),
                value: "{email.read()}",
                on_change: move |v| email.set(v),
                input_type: Some("email".to_string()),
                error: email_error.read().clone(),
                help_text: None,
            }
            InputField {
                label: "Password".to_string(),
                placeholder: "Your password".to_string(),
                value: "{password.read()}",
                on_change: move |v| password.set(v),
                input_type: Some("password".to_string()),
                error: password_error.read().clone(),
                help_text: Some("8+ chars, 1 uppercase, 1 lowercase, 1 digit".to_string()),
            }
            InputField {
                label: "Confirm Password".to_string(),
                placeholder: "Confirm your password".to_string(),
                value: "{confirm_password.read()}",
                on_change: move |v| confirm_password.set(v),
                input_type: Some("password".to_string()),
                error: confirm_error.read().clone(),
                help_text: None,
            }
            button {
                class: "btn btn-primary btn-block",
                r#type: "submit",
                disabled: *loading.read(),
                if *loading.read() { span { class: "spinner spinner-sm" } " Working…" } else { "Create account" }
            }
            div {
                class: "auth-link",
                "Already have an account? "
                a {
                    onclick: move |_| {
                        if let Some(r) = root_router() {
                            let _ = r.push(Route::Login {});
                        }
                    },
                    "Login"
                }
            }
        }
        }
    }
}
