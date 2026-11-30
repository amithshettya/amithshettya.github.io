#![recursion_limit = "256"]

pub mod app;
pub mod components;
pub mod data;
pub mod tools;

#[cfg(feature = "worker")]
mod edge;
#[cfg(feature = "worker")]
mod server;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(app::App);
}
