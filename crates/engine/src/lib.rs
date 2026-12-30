//! Pure-Rust baseline chess engine for Caw & Check.
//!
//! The engine uses [`caw_and_check_core`] as its only rules implementation and
//! exchanges [`caw_and_check_engine_protocol`] messages. It has no Leptos,
//! DOM, browser or threading dependency, so the same code runs in native tests
//! and benchmarks and can be compiled to `wasm32-unknown-unknown` behind a
//! worker later.
//!
//! The initial milestone implements one unnumbered preview profile using
//! iterative-deepening alpha-beta/PVS, quiescence search, classical evaluation,
//! a bounded transposition table and explicit limits. Commented classes of
//! moves such as openings books, tablebases, NNUE and parallel search are
//! deliberately outside this crate.

#![warn(missing_docs)]

pub mod clock;
pub mod engine;
pub mod eval;
pub mod profile;
pub mod search;
pub mod tt;

#[cfg(not(target_arch = "wasm32"))]
pub use clock::SystemClock;
pub use clock::{CancelFlag, CancellationToken, Clock, NeverCancel};
pub use engine::Engine;
pub use eval::{evaluate, evaluate_white};
pub use profile::{BASELINE_PROFILE_ID, Profile, ProfileError, ProfileRegistry, ResolvedLimits};
pub use search::{MATE_SCORE, MAX_SEARCH_PLY};
pub use tt::TranspositionTable;
