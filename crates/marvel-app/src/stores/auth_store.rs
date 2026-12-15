use dioxus::prelude::*;

use crate::api::ApiClient;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AuthStore {
    pub token: Option<String>,
    pub user: Option<User>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct User {
    pub id: String,
    pub email: String,
    pub role: String,
}

impl AuthStore {
    pub fn is_authenticated(&self) -> bool {
        self.token.is_some() && self.user.is_some()
    }

    pub fn is_admin(&self) -> bool {
        self.user
            .as_ref()
            .map(|u| u.role == "admin")
            .unwrap_or(false)
    }

    pub fn logout(&mut self) {
        self.token = None;
        self.user = None;
    }

    pub fn save_token(&self) {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(token) = &self.token {
                if let Some(window) = web_sys::window() {
                    if let Ok(Some(storage)) = window.local_storage() {
                        let _ = storage.set_item("marvel_auth_token", token);
                    }
                }
            }
        }
    }

    pub fn load_token() -> Option<String> {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(window) = web_sys::window() {
                if let Ok(Some(storage)) = window.local_storage() {
                    return storage.get_item("marvel_auth_token").ok().flatten();
                }
            }
            None
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            None
        }
    }

    pub fn clear_token() {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(window) = web_sys::window() {
                if let Ok(Some(storage)) = window.local_storage() {
                    let _ = storage.remove_item("marvel_auth_token");
                }
            }
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct AuthContext {
    pub store: Signal<AuthStore>,
    pub api_client: Signal<ApiClient>,
}

#[derive(Props, Clone, PartialEq)]
pub struct AuthStoreProviderProps {
    pub children: Element,
}

#[component]
pub fn AuthStoreProvider(props: AuthStoreProviderProps) -> Element {
    let auth_store = crate::util::use_root_signal(|| {
        let mut store = AuthStore::default();
        if let Some(token) = AuthStore::load_token() {
            if let Some(claims) = crate::util::decode_token_claims(&token) {
                store.user = Some(User {
                    id: claims.sub,
                    email: claims.email,
                    role: claims.role,
                });
                store.token = Some(token);
            }
        }
        store
    });
    let api_client = crate::util::use_root_signal(|| {
        let base_url = std::option_env!("MARVEL_API_URL")
            .unwrap_or("http://localhost:8080")
            .to_string();
        let mut client = ApiClient::new(base_url);
        if let Some(token) = AuthStore::load_token() {
            client.set_token(token);
        }
        client
    });
    provide_context(auth_store);
    provide_context(api_client);
    rsx! {
        {props.children}
    }
}
