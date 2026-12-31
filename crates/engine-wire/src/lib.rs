//! Versioned transport envelope shared by the browser app and engine worker.
//!
//! This crate is a boundary adapter, not a rules or search crate. It depends
//! only on the versioned protocol types and never on a concrete engine. The
//! envelope adds a transport version and message-kind discrimination around
//! unchanged protocol v1 requests and responses.
//!
//! On `wasm32`, the `codec` module uses `serde-wasm-bindgen` with large integer types
//! serialized as JavaScript `BigInt` values. Messages are transferred by
//! structured clone through `postMessage`; the worker protocol is never JSON.
//!
//! The `transport-probe` feature adds synthetic codec fixtures used only by
//! browser tests. It is excluded from production worker and app builds.

#![warn(missing_docs)]

use std::fmt;

use caw_and_check_engine_protocol::{PROTOCOL_VERSION, SearchRequest, SearchResponse};
#[cfg(feature = "transport-probe")]
use caw_and_check_engine_protocol::{
    ProfileId, SearchDiagnostics, SearchLimits, SearchResult, SearchStopReason,
};
use serde::{Deserialize, Serialize};

/// Version of the browser-to-worker transport envelope.
pub const WIRE_VERSION: u16 = 1;

/// Maximum buffer length after which a probe index is rejected.
///
/// The probe has one fixture per [`TRANSPORT_PROBE_VALUES`] entry.
#[cfg(feature = "transport-probe")]
pub const TRANSPORT_PROBE_CASE_COUNT: usize = TRANSPORT_PROBE_VALUES.len();

/// Exact unsigned values exercised by the transport probe.
#[cfg(feature = "transport-probe")]
pub const TRANSPORT_PROBE_VALUES: [u64; 6] = [
    0,
    1,
    9_007_199_254_740_991,
    9_007_199_254_740_992,
    0x8000_0000_0000_0000,
    u64::MAX,
];

/// Marker carried only by synthetic transport-probe messages.
#[cfg(feature = "transport-probe")]
pub const TRANSPORT_PROBE_MARKER: &str = "caw-and-check-transport-probe-v1";

/// Discriminator for messages carried in a [`WireEnvelope`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WireKind {
    /// Worker initialization succeeded and the worker is ready for one request.
    Ready,
    /// A protocol v1 search request sent to the worker.
    SearchRequest,
    /// A protocol v1 search response returned by the worker.
    SearchResponse,
    /// A transport-level rejection that has no trusted search correlation.
    Error,
}

/// Machine-readable category for a transport-level rejection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WireErrorCode {
    /// The outer envelope version is not supported by this build.
    UnsupportedWireVersion,
    /// The message kind is unknown or not handled by this worker.
    UnsupportedMessage,
    /// The JavaScript value did not decode as a valid wire envelope.
    MalformedMessage,
    /// The worker could not serialize a message.
    SerializationFailed,
}

/// Transport-level error carried by a [`WireKind::Error`] envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireError {
    /// Stable category for callers and tests.
    pub code: WireErrorCode,
    /// Diagnostic detail intended for logs, not localized product copy.
    pub message: String,
}

impl WireError {
    /// Creates a transport error.
    pub fn new(code: WireErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// One versioned transport message.
///
/// Protocol v1 payloads remain the canonical Rust request and response types.
/// Unused optional fields are omitted on the wire. The outer `wire_version`
/// is bumped only for envelope semantics, not for protocol schema changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireEnvelope {
    /// Version of this transport envelope.
    pub wire_version: u16,
    /// Message discriminator.
    pub kind: WireKind,
    /// Protocol version for a ready handshake.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol_version: Option<u16>,
    /// Request payload for a search request (and the test-only probe echo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request: Option<SearchRequest>,
    /// Response payload for a search response.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response: Option<SearchResponse>,
    /// Transport-level error payload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<WireError>,
    /// Feature-gated marker proving probe code is absent from production Wasm.
    #[cfg(feature = "transport-probe")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub probe_marker: Option<String>,
}

impl WireEnvelope {
    /// Builds the worker-ready handshake.
    pub fn ready() -> Self {
        Self {
            wire_version: WIRE_VERSION,
            kind: WireKind::Ready,
            protocol_version: Some(PROTOCOL_VERSION),
            request: None,
            response: None,
            error: None,
            #[cfg(feature = "transport-probe")]
            probe_marker: None,
        }
    }

    /// Builds a transport error envelope.
    pub fn error(code: WireErrorCode, message: impl Into<String>) -> Self {
        Self {
            wire_version: WIRE_VERSION,
            kind: WireKind::Error,
            protocol_version: None,
            request: None,
            response: None,
            error: Some(WireError::new(code, message)),
            #[cfg(feature = "transport-probe")]
            probe_marker: None,
        }
    }

    /// Wraps a canonical protocol v1 search request.
    pub fn search_request(request: SearchRequest) -> Self {
        Self {
            wire_version: WIRE_VERSION,
            kind: WireKind::SearchRequest,
            protocol_version: None,
            request: Some(request),
            response: None,
            error: None,
            #[cfg(feature = "transport-probe")]
            probe_marker: None,
        }
    }

    /// Wraps a canonical protocol v1 search response.
    pub fn search_response(response: SearchResponse) -> Self {
        Self {
            wire_version: WIRE_VERSION,
            kind: WireKind::SearchResponse,
            protocol_version: None,
            request: None,
            response: Some(response),
            error: None,
            #[cfg(feature = "transport-probe")]
            probe_marker: None,
        }
    }

    /// Whether the outer wire version is supported by this build.
    pub const fn has_supported_version(&self) -> bool {
        self.wire_version == WIRE_VERSION
    }
}

impl fmt::Display for WireErrorCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::UnsupportedWireVersion => "unsupported wire version",
            Self::UnsupportedMessage => "unsupported message",
            Self::MalformedMessage => "malformed message",
            Self::SerializationFailed => "serialization failed",
        };
        formatter.write_str(label)
    }
}

/// Builds a protocol-shaped request for one boundary value.
///
/// This fixture does not represent a valid engine search. It only exercises
/// every `u64` position in a [`SearchRequest`] through the real codec.
#[cfg(feature = "transport-probe")]
pub fn transport_probe_request(index: usize) -> Option<SearchRequest> {
    let value = *TRANSPORT_PROBE_VALUES.get(index)?;
    let profile_id = ProfileId::new("preview-baseline").ok()?;
    Some(SearchRequest {
        protocol_version: PROTOCOL_VERSION,
        request_id: value,
        generation: value,
        game_id: value,
        ply: 4,
        position_fen: "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1".to_owned(),
        history_keys: vec![value; 5],
        profile_id,
        limits: SearchLimits::new(Some(8), Some(value), Some(value), Some(value)),
        seed: Some(value),
    })
}

/// Builds the synthetic response used by the transport probe.
///
/// The fixture echoes the decoded request and copies its boundary values into
/// response correlation and diagnostic `u64` fields. It never calls an engine.
#[cfg(feature = "transport-probe")]
pub fn transport_probe_response(request: &SearchRequest) -> WireEnvelope {
    let first_history_key = request.history_keys.first().copied().unwrap_or(0);
    let diagnostics = SearchDiagnostics {
        completed_depth: 0,
        nodes: request.request_id,
        elapsed_ms: request.generation,
        table_hits: request.game_id,
        table_stores: first_history_key,
        table_size_bytes: 0,
        principal_variation: Vec::new(),
    };
    let result = SearchResult {
        best_move: None,
        stop_reason: SearchStopReason::TerminalPosition,
        score: None,
        diagnostics,
    };
    let response = SearchResponse::from_result(request, result);
    let mut envelope = WireEnvelope::search_response(response);
    envelope.request = Some(request.clone());
    envelope.probe_marker = Some(TRANSPORT_PROBE_MARKER.to_owned());
    envelope
}

/// Builds the synthetic probe request envelope for a fixture index.
#[cfg(feature = "transport-probe")]
pub fn transport_probe_envelope(index: usize) -> Option<WireEnvelope> {
    transport_probe_request(index).map(WireEnvelope::search_request)
}

/// `wasm32` codec using `serde-wasm-bindgen` with exact `BigInt` integers.
#[cfg(target_arch = "wasm32")]
pub mod codec {
    use serde::Serialize;
    use serde::de::DeserializeOwned;
    use wasm_bindgen::JsValue;

    /// Encodes a serializable value as a JavaScript value for structured clone.
    ///
    /// All 64-bit and pointer-sized integer types are emitted as `BigInt`.
    pub fn encode<T: Serialize>(value: &T) -> Result<JsValue, JsValue> {
        // `serialize_maps_as_objects` keeps flattened protocol structs such as
        // `SearchResponse` as plain objects with named fields instead of ES
        // `Map` instances. That matches protocol v1's object shape and lets
        // JavaScript inspect fields directly after structured clone.
        let serializer = serde_wasm_bindgen::Serializer::new()
            .serialize_large_number_types_as_bigints(true)
            .serialize_maps_as_objects(true);
        value.serialize(&serializer).map_err(JsValue::from)
    }

    /// Decodes a JavaScript value that was received by structured clone.
    pub fn decode<T: DeserializeOwned>(value: JsValue) -> Result<T, JsValue> {
        serde_wasm_bindgen::from_value(value).map_err(JsValue::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ready_envelope_is_versioned_and_empty() {
        let ready = WireEnvelope::ready();
        assert_eq!(ready.wire_version, WIRE_VERSION);
        assert_eq!(ready.kind, WireKind::Ready);
        assert_eq!(ready.protocol_version, Some(PROTOCOL_VERSION));
        assert!(ready.request.is_none());
        assert!(ready.response.is_none());
        assert!(ready.error.is_none());
    }

    #[test]
    fn transport_errors_keep_category_and_detail() {
        let envelope = WireEnvelope::error(WireErrorCode::UnsupportedMessage, "no handler");
        assert_eq!(envelope.kind, WireKind::Error);
        assert_eq!(
            envelope.error,
            Some(WireError::new(
                WireErrorCode::UnsupportedMessage,
                "no handler"
            ))
        );
    }

    #[cfg(feature = "transport-probe")]
    #[test]
    fn probe_exercises_every_boundary_value() {
        assert_eq!(TRANSPORT_PROBE_VALUES.len(), 6);
        for (index, value) in TRANSPORT_PROBE_VALUES.into_iter().enumerate() {
            let request = transport_probe_request(index).expect("fixture exists");
            assert_eq!(request.request_id, value);
            assert_eq!(request.generation, value);
            assert_eq!(request.game_id, value);
            assert_eq!(request.history_keys, vec![value; 5]);
            assert_eq!(request.limits.max_nodes, Some(value));
            assert_eq!(request.limits.soft_time_ms, Some(value));
            assert_eq!(request.limits.hard_time_ms, Some(value));
            assert_eq!(request.seed, Some(value));

            let envelope = transport_probe_response(&request);
            assert_eq!(envelope.request, Some(request.clone()));
            let response = envelope.response.expect("probe response exists");
            assert_eq!(response.request_id, value);
            assert_eq!(response.generation, value);
            assert_eq!(response.game_id, value);
            let Some(caw_and_check_engine_protocol::SearchOutcome::Search { result }) =
                Some(response.outcome)
            else {
                panic!("probe must return a search-shaped response");
            };
            assert_eq!(result.diagnostics.nodes, value);
            assert_eq!(result.diagnostics.elapsed_ms, value);
            assert_eq!(result.diagnostics.table_hits, value);
            assert_eq!(result.diagnostics.table_stores, value);
            assert_eq!(
                envelope.probe_marker.as_deref(),
                Some(TRANSPORT_PROBE_MARKER)
            );
        }
        assert!(transport_probe_request(TRANSPORT_PROBE_VALUES.len()).is_none());
    }

    #[cfg(not(feature = "transport-probe"))]
    #[test]
    fn probe_api_is_absent_without_its_feature() {
        let ready = WireEnvelope::ready();
        assert!(ready.request.is_none());
    }
}
