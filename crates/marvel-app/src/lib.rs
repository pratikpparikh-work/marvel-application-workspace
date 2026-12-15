#![cfg_attr(
    target_arch = "wasm32",
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::unwrap_in_result
    )
)]

pub mod api;
pub mod app;
pub mod calendar;
pub mod components;
pub mod hooks;
pub mod routes;
pub mod stores;
pub mod util;

pub use app::{App, Route};
