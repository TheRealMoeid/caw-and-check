//! Browser-only engine worker service and transport probes.
//!
//! The service owns browser `Worker` objects and never owns chess state. It is
//! intentionally separate from [`crate::play::PlayState`], which remains a
//! reactive signal façade. Engine search and computer-opponent integration are
//! not part of this stage.

pub mod worker;

#[cfg(feature = "transport-probe")]
pub mod transport_probe;
