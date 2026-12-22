//! Pure-Rust domain layer for Caw & Check.
//!
//! This crate has no Leptos, DOM or WebAssembly dependencies, so its logic can
//! be compiled and tested natively. The foundation milestone defines:
//!
//! - piece identity and piece-set asset mapping in [`pieces`];
//! - a static starting-position fixture in [`preview`].
//!
//! Rules, move generation, game history, bot profiles and lesson logic are
//! deliberately not implemented yet.

#![warn(missing_docs)]

pub mod pieces;
pub mod preview;
