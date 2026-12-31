//! Caw & Check — Learn the game. Outsmart the bird.
//!
//! This crate is the Leptos client-side application shell for the browser. It
//! renders a two-sided local practice board and delegates pure domain types to
//! the `caw-and-check-core` workspace crate. The app crate never depends on
//! Shakmaty directly; rules, history, draws and review snapshots arrive through
//! core types.
//!
//! Native builds compile the same modules for tests and tooling, but only
//! `wasm32` builds mount the application into a browser DOM.

#![warn(missing_docs)]

pub mod board;
pub mod components;
#[cfg(target_arch = "wasm32")]
pub mod engine;
pub mod play;

/// Root application component for the Caw & Check shell.
pub use components::app::App;

/// Mounts the client-side application when compiled for the browser.
#[cfg(target_arch = "wasm32")]
pub fn mount() {
    leptos::mount::mount_to_body(App);
}

/// Native builds (tests, tooling) have no browser DOM to mount into.
#[cfg(not(target_arch = "wasm32"))]
pub fn mount() {}
