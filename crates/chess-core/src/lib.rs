//! Pure-Rust domain layer for Caw & Check.
//!
//! This crate has no Leptos, DOM or WebAssembly dependencies, so its logic can
//! be compiled and tested natively. It owns:
//!
//! - piece identity and piece-set asset mapping in [`pieces`];
//! - legal standard-chess positions, moves and notation in [`position`],
//!   backed internally by Shakmaty;
//! - live games, recorded history and draw handling in [`game`];
//! - read-only history navigation in [`review`].
//!
//! Bot profiles, engine search, lessons and coach dialogue are not implemented.

#![warn(missing_docs)]

pub mod game;
pub mod pieces;
pub mod position;
pub mod review;
