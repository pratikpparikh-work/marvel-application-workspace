use dioxus::prelude::*;

use crate::api::ApiClient;

pub fn use_api_client() -> Option<Signal<ApiClient>> {
    try_use_context::<Signal<ApiClient>>()
}
