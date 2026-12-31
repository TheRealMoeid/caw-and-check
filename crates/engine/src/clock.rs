//! Injectable clocks and cooperative cancellation.
//!
//! Native callers can use [`SystemClock`] and [`NeverCancel`]. Tests inject
//! deterministic clocks and tokens. Browser workers will supply their own
//! clock implementation instead of relying on native `Instant`, which is why
//! `SystemClock` is not compiled for WebAssembly.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Monotonic millisecond clock supplied to a search.
///
/// The engine captures one reading at search start and only uses differences,
/// so the epoch is irrelevant. Readings may advance between calls; they should
/// not go backwards.
pub trait Clock {
    /// Current monotonic time in milliseconds.
    fn now_ms(&self) -> u64;
}

/// Cancellation token polled cooperatively during search.
pub trait CancellationToken {
    /// Whether the caller has requested cancellation.
    fn is_cancelled(&self) -> bool;
}

/// Cancellation token that never fires.
#[derive(Debug, Clone, Copy, Default)]
pub struct NeverCancel;

impl CancellationToken for NeverCancel {
    fn is_cancelled(&self) -> bool {
        false
    }
}

/// Thread-safe cancellation flag that callers can flip from another context.
#[derive(Debug, Clone, Default)]
pub struct CancelFlag {
    flag: Arc<AtomicBool>,
}

impl CancelFlag {
    /// Creates a fresh, uncancelled flag.
    pub fn new() -> Self {
        Self::default()
    }

    /// Requests cancellation.
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::Relaxed);
    }

    /// Clears a previous cancellation so the flag can be reused.
    pub fn reset(&self) {
        self.flag.store(false, Ordering::Relaxed);
    }

    /// Whether cancellation has been requested.
    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::Relaxed)
    }
}

impl CancellationToken for CancelFlag {
    fn is_cancelled(&self) -> bool {
        self.is_cancelled()
    }
}

/// Wall-clock implementation backed by [`std::time::Instant`].
///
/// Only available on non-WebAssembly targets. Browser callers inject a
/// host-provided millisecond clock.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone)]
pub struct SystemClock {
    origin: std::time::Instant,
}

#[cfg(not(target_arch = "wasm32"))]
impl SystemClock {
    /// Starts a clock at the current instant.
    pub fn new() -> Self {
        Self {
            origin: std::time::Instant::now(),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        self.origin.elapsed().as_millis() as u64
    }
}
