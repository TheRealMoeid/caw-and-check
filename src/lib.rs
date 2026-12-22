//! Caw & Check - Learn the game. Outsmart the bird.

pub mod board;
pub mod components;

pub use components::app::App;

/// Mounts the client-side application when compiled for the browser.
#[cfg(target_arch = "wasm32")]
pub fn mount() {
    leptos::mount::mount_to_body(App);
}

/// Native builds (tests, tooling) have no browser DOM to mount into.
#[cfg(not(target_arch = "wasm32"))]
pub fn mount() {}
