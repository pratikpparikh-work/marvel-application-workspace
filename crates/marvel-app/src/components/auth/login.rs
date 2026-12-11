use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::app::Route;
use crate::components::common::toast::{ToastStore, ToastType};
use crate::components::common::{InputField, ThemeSwitcher};
use crate::hooks::use_auth;
use crate::stores::auth_store::User;

#[allow(clippy::clone_on_copy)]
#[component]
pub fn Login() -> Element {
    let auth = use_auth();
    let toast_store = try_use_context::<Signal<ToastStore>>();
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let loading = use_signal(|| false);
    let email_error = use_signal(|| None::<String>);
    let password_error = use_signal(|| None::<String>);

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
        let mut email_error = email_error.clone();
        let mut password_error = password_error.clone();
        let mut loading = loading.clone();
        let auth = auth.clone();
        let toast = toast_store.clone();
        move |_| {
            let mut valid = true;
            if email.read().is_empty() || !email.read().contains('@') {
                email_error.set(Some("Please enter a valid email address".to_string()));
                valid = false;
            } else {
                email_error.set(None);
            }
            if password.read().is_empty() {
                password_error.set(Some("Password is required".to_string()));
                valid = false;
            } else {
                password_error.set(None);
            }

            if !valid {
                return;
            }

            loading.set(true);
            let email_val = email.read().clone();
            let password_val = password.read().clone();
            let client = auth.as_ref().map(|a| a.api_client.read().clone());
            let store = auth.as_ref().map(|a| a.store.clone());
            let api = auth.as_ref().map(|a| a.api_client.clone());

            spawn(async move {
                if let Some(client) = client.clone() {
                    match client.login(&email_val, &password_val).await {
                        Ok(response) => {
                            if let Some(mut s) = store {
                                s.with_mut(|s| {
                                    s.token = Some(response.access_token.clone());
                                    s.user = Some(User {
                                        id: response.user.id,
                                        email: response.user.email,
                                        role: response.user.role,
                                    });
                                    s.save_token();
                                });
                            }
                            if let Some(mut a) = api {
                                a.with_mut(|a| a.set_token(response.access_token));
                            }
                            if let Some(mut t) = toast.clone() {
                                t.with_mut(|s| {
                                    s.add(
                                        "Login successful!".to_string(),
                                        ToastType::Success,
                                        Some(4000),
                                    )
                                });
                            }
                            if let Some(r) = root_router() {
                                let _ = r.push(Route::CharacterList {});
                            }
                        }
                        Err(e) => {
                            if let Some(mut t) = toast {
                                t.with_mut(|s| {
                                    s.add(
                                        format!("Login failed: {}", e),
                                        ToastType::Error,
                                        Some(5000),
                                    )
                                });
                            }
                            if e.to_lowercase().contains("email")
                                || e.to_lowercase().contains("credential")
                            {
                                email_error.set(Some(e.clone()));
                            }
                            if e.to_lowercase().contains("password")
                                || e.to_lowercase().contains("credential")
                            {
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
            h2 { class: "auth-title", "Welcome back" }
            p { class: "auth-subtitle", "Sign in to manage your heroes, teams and rosters." }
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
                help_text: None,
            }
            button {
                class: "btn btn-primary btn-block",
                r#type: "submit",
                disabled: *loading.read(),
                if *loading.read() { span { class: "spinner spinner-sm" } " Working…" } else { "Sign in" }
            }
            div {
                class: "auth-link",
                "Don't have an account? "
                a {
                    onclick: move |_| {
                        if let Some(r) = root_router() {
                            let _ = r.push(Route::Register {});
                        }
                    },
                    "Register"
                }
            }
        }
        }
    }
}
