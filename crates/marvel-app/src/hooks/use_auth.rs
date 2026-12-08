use dioxus::prelude::*;

use crate::api::ApiClient;
use crate::stores::auth_store::{AuthContext, AuthStore};

pub fn use_auth() -> Option<AuthContext> {
    let store = try_use_context::<Signal<AuthStore>>()?;
    let api_client = try_use_context::<Signal<ApiClient>>()?;
    Some(AuthContext { store, api_client })
}
