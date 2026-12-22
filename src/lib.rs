//! Caw & Check — Learn the game. Outsmart the bird.
//!
//! This crate is the Leptos client-side application shell for the browser. It
//! renders the foundation preview of the play screen and delegates pure domain
//! types to the `caw-and-check-core` workspace crate. Chess rules, move
//! generation, history, engine and lesson logic are not implemented yet.
//!
//! Native builds compile the same modules for tests and tooling, but only
//! `wasm32` builds mount the application into a browser DOM.

#![warn(missing_docs)]

pub mod board;
pub mod components;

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
