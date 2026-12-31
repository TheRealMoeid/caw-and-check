//! Versioned data contract between Caw & Check and its chess engine.
//!
//! This crate contains only plain, serializable identifiers, requests,
//! results and errors. It contains no chess rules, search code, browser APIs
//! or character knowledge. The application depends on this contract rather
//! than on a concrete engine, so a future stronger kernel can implement the
//! same messages without restructuring the UI or profile model.

#![warn(missing_docs)]

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Current wire-protocol version.
pub const PROTOCOL_VERSION: u16 = 1;

/// Lowest numbered difficulty level supported by the product architecture.
pub const MIN_LEVEL: u8 = 1;

/// Highest numbered difficulty level supported by the product architecture.
pub const MAX_LEVEL: u8 = 30;

/// Largest search depth a request may ask for.
///
/// This is an abuse/stack-safety bound, not a difficulty ceiling. The product
/// is not expected to reach it in ordinary play.
pub const MAX_SEARCH_DEPTH: u8 = 32;

/// A validated numbered difficulty level in `1..=30`.
///
/// The initial engine milestone intentionally implements no numbered level.
/// The type exists so the protocol and profile registry are ready for the
/// future 30-level ladder without a breaking schema change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LevelId(u8);

impl LevelId {
    /// Creates a level identifier if `value` is in `1..=30`.
    pub const fn new(value: u8) -> Option<Self> {
        if value >= MIN_LEVEL && value <= MAX_LEVEL {
            Some(Self(value))
        } else {
            None
        }
    }

    /// The numeric level, always `1..=30`.
    pub const fn get(self) -> u8 {
        self.0
    }
}

impl fmt::Display for LevelId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl TryFrom<u8> for LevelId {
    type Error = LevelIdError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::new(value).ok_or(LevelIdError { value })
    }
}

impl Serialize for LevelId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(self.0)
    }
}

impl<'de> Deserialize<'de> for LevelId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = u8::deserialize(deserializer)?;
        Self::new(value).ok_or_else(|| serde::de::Error::custom(LevelIdError { value }))
    }
}

/// Error for a level outside the supported range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelIdError {
    /// The rejected value.
    pub value: u8,
}

impl fmt::Display for LevelIdError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "difficulty level {} is outside {MIN_LEVEL}..={MAX_LEVEL}",
            self.value
        )
    }
}

impl std::error::Error for LevelIdError {}

/// Stable identifier for an engine configuration.
///
/// Profile identity is deliberately separate from [`LevelId`] and from any
/// future character. An unnumbered preview profile uses a profile id without
/// pretending to be a numbered level or a rating.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProfileId(String);

impl ProfileId {
    /// Longest accepted profile identifier.
    pub const MAX_LEN: usize = 64;

    /// Validates and creates a profile identifier.
    ///
    /// Identifiers are 1–64 ASCII characters using lowercase letters, digits,
    /// `-` or `_`, and must start with a lowercase letter or digit.
    pub fn new(value: impl Into<String>) -> Result<Self, ProfileIdError> {
        let value = value.into();
        let valid = !value.is_empty()
            && value.len() <= Self::MAX_LEN
            && value
                .bytes()
                .next()
                .is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
            && value.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
            });
        if valid {
            Ok(Self(value))
        } else {
            Err(ProfileIdError { value })
        }
    }

    /// The identifier as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ProfileId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl AsRef<str> for ProfileId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl FromStr for ProfileId {
    type Err = ProfileIdError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl TryFrom<String> for ProfileId {
    type Error = ProfileIdError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl Serialize for ProfileId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for ProfileId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

/// Error for an invalid profile identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileIdError {
    value: String,
}

impl fmt::Display for ProfileIdError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "invalid profile id {:?}", self.value)
    }
}

impl std::error::Error for ProfileIdError {}

/// Promotion piece selected by an engine move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PromotionPiece {
    /// Promote to a queen.
    Queen,
    /// Promote to a rook.
    Rook,
    /// Promote to a bishop.
    Bishop,
    /// Promote to a knight.
    Knight,
}

/// A move expressed as origin/destination algebraic square names.
///
/// For castling, `from` is the king's origin and `to` is the king's
/// destination. The application still resolves the coordinates against the
/// live game's legal moves before applying a result.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MoveChoice {
    /// Origin square in lowercase algebraic notation, e.g. `"e2"`.
    pub from: String,
    /// Destination square in lowercase algebraic notation, e.g. `"e4"`.
    pub to: String,
    /// Promotion piece, if this move promotes a pawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub promotion: Option<PromotionPiece>,
}

impl MoveChoice {
    /// Creates a move choice from algebraic coordinates.
    pub fn new(
        from: impl Into<String>,
        to: impl Into<String>,
        promotion: Option<PromotionPiece>,
    ) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            promotion,
        }
    }
}

/// Search and resource limits requested for one search.
///
/// Every field is optional. `None` inherits the selected profile's default
/// for that field, so an explicit zero is a real zero budget rather than
/// "unlimited". Limits are applied per search request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SearchLimits {
    /// Maximum iterative-deepening depth in plies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_depth: Option<u8>,
    /// Maximum number of visited search nodes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_nodes: Option<u64>,
    /// Soft time budget in milliseconds. The next iteration is not started
    /// once this budget is exhausted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub soft_time_ms: Option<u64>,
    /// Hard time budget in milliseconds. A running iteration is aborted once
    /// this budget is exhausted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hard_time_ms: Option<u64>,
}

impl SearchLimits {
    /// Creates limits with every field explicit; `None` inherits the profile.
    pub const fn new(
        max_depth: Option<u8>,
        max_nodes: Option<u64>,
        soft_time_ms: Option<u64>,
        hard_time_ms: Option<u64>,
    ) -> Self {
        Self {
            max_depth,
            max_nodes,
            soft_time_ms,
            hard_time_ms,
        }
    }
}

/// One search request sent to an engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchRequest {
    /// Must equal [`PROTOCOL_VERSION`].
    pub protocol_version: u16,
    /// Unique id for this request, used to reject stale responses.
    pub request_id: u64,
    /// Incremented whenever the game state or engine worker is replaced.
    pub generation: u64,
    /// Stable identifier of the live game this request belongs to.
    pub game_id: u64,
    /// Live ply count from the initial position; echoes through to the response
    /// so the caller can reject stale results. `history_keys` must contain
    /// exactly `ply + 1` entries.
    pub ply: u32,
    /// Current position as a standard FEN string.
    pub position_fen: String,
    /// Zobrist keys of the live game from its initial position through the
    /// current position, in chronological order. The initial position has one
    /// key and each played move adds one, so the length must equal `ply + 1`
    /// and the last key must equal the key of `position_fen`.
    pub history_keys: Vec<u64>,
    /// Engine configuration requested by the caller.
    pub profile_id: ProfileId,
    /// Per-request limits; omitted fields inherit the profile defaults.
    #[serde(default)]
    pub limits: SearchLimits,
    /// Optional deterministic seed for profiles that vary move choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
}

impl SearchRequest {
    /// Builds a request stamped with the current protocol version.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        request_id: u64,
        generation: u64,
        game_id: u64,
        ply: u32,
        position_fen: impl Into<String>,
        history_keys: Vec<u64>,
        profile_id: ProfileId,
        limits: SearchLimits,
        seed: Option<u64>,
    ) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION,
            request_id,
            generation,
            game_id,
            ply,
            position_fen: position_fen.into(),
            history_keys,
            profile_id,
            limits,
            seed,
        }
    }
}

/// How the engine's most recent search ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchStopReason {
    /// The requested iteration completed or the requested depth was reached.
    Completed,
    /// The root position is terminal: checkmate or stalemate (no legal move),
    /// or an automatic draw that ends the game even when legal moves remain
    /// (insufficient material, fivefold repetition or the 75-move rule).
    /// Claimable threefold-repetition and 50-move draws are not terminal here;
    /// the search returns a legal move instead.
    TerminalPosition,
    /// No complete iteration ran, or a zero depth budget was requested; the
    /// legal fallback move is returned.
    DepthLimitReached,
    /// A hard node ceiling stopped the search.
    NodeLimitReached,
    /// The soft time budget was exhausted before starting another iteration.
    SoftTimeLimitReached,
    /// The hard time deadline aborted a running iteration.
    HardTimeLimitReached,
    /// Caller cancellation stopped the search.
    Cancelled,
}

/// Search score from the root side-to-move's point of view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Score {
    /// Static/mate-normalised score in centipawns.
    Centipawns {
        /// Score in hundredths of a pawn.
        cp: i32,
    },
    /// Forced checkmate score.
    Mate {
        /// Positive: the root side to move can mate in this many moves.
        /// Negative: the root side to move will be mated in this many moves.
        moves: i16,
    },
}

/// Non-binding diagnostics from a search.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SearchDiagnostics {
    /// Last fully completed iterative-deepening depth.
    pub completed_depth: u8,
    /// Nodes visited across the whole search.
    pub nodes: u64,
    /// Elapsed search time reported by the supplied clock.
    pub elapsed_ms: u64,
    /// Transposition-table probes that matched a live entry.
    pub table_hits: u64,
    /// Transposition-table entries stored (or replaced) during the search.
    pub table_stores: u64,
    /// Allocated transposition-table size in bytes.
    pub table_size_bytes: u32,
    /// Principal variation from the last completed iteration, if any.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub principal_variation: Vec<MoveChoice>,
}

/// Successful search result envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchResult {
    /// Selected legal move, or `None` when the root position is terminal
    /// (including automatic draws that still have legal moves).
    pub best_move: Option<MoveChoice>,
    /// Why the search stopped.
    pub stop_reason: SearchStopReason,
    /// Score from the root side to move, when a complete score exists.
    pub score: Option<Score>,
    /// Search diagnostics for logs and benchmarks.
    pub diagnostics: SearchDiagnostics,
}

/// Machine-readable engine error category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineErrorCode {
    /// Request protocol version is not supported by this engine.
    UnsupportedProtocolVersion,
    /// Position FEN could not be parsed as standard chess.
    InvalidPosition,
    /// History keys are empty, do not end at the current position key, or their
    /// length does not equal `ply + 1`.
    InvalidHistoryKeys,
    /// Requested profile id is not present in the engine's registry.
    UnknownProfile,
    /// Effective limits are invalid (for example, soft time exceeds hard time
    /// or depth exceeds the protocol maximum).
    InvalidLimits,
    /// The engine could not complete the operation for another reason.
    InternalError,
}

/// Error response returned without a move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineError {
    /// Stable error category.
    pub code: EngineErrorCode,
    /// Human-readable detail for logs; not intended as localized UI copy.
    pub message: String,
}

impl EngineError {
    /// Creates an error with a code and detail message.
    pub fn new(code: EngineErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// Outcome payload of a [`SearchResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum SearchOutcome {
    /// The engine answered the request.
    Search {
        /// Move and diagnostics.
        result: SearchResult,
    },
    /// The request was rejected or could not be processed.
    Error {
        /// Error category and detail.
        error: EngineError,
    },
}

/// Correlation envelope returned for every [`SearchRequest`].
///
/// The caller checks the identity fields before looking at `outcome`; stale
/// responses must be discarded even if they contain a legal-looking move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchResponse {
    /// Engine protocol version used for this response.
    pub protocol_version: u16,
    /// Echo of [`SearchRequest::request_id`].
    pub request_id: u64,
    /// Echo of [`SearchRequest::generation`].
    pub generation: u64,
    /// Echo of [`SearchRequest::game_id`].
    pub game_id: u64,
    /// Echo of [`SearchRequest::ply`].
    pub ply: u32,
    /// Result or error.
    #[serde(flatten)]
    pub outcome: SearchOutcome,
}

impl SearchResponse {
    /// Builds a success response for `request`.
    pub fn from_result(request: &SearchRequest, result: SearchResult) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION,
            request_id: request.request_id,
            generation: request.generation,
            game_id: request.game_id,
            ply: request.ply,
            outcome: SearchOutcome::Search { result },
        }
    }

    /// Builds an error response for `request`.
    pub fn from_error(request: &SearchRequest, error: EngineError) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION,
            request_id: request.request_id,
            generation: request.generation,
            game_id: request.game_id,
            ply: request.ply,
            outcome: SearchOutcome::Error { error },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile_id() -> ProfileId {
        ProfileId::new("preview-baseline").unwrap()
    }

    #[test]
    fn level_ids_are_limited_to_thirty_levels() {
        assert_eq!(LevelId::new(0), None);
        assert_eq!(LevelId::new(1).unwrap().get(), 1);
        assert_eq!(LevelId::new(30).unwrap().get(), 30);
        assert_eq!(LevelId::new(31), None);

        let error = serde_json::from_str::<LevelId>("31").unwrap_err();
        assert!(error.to_string().contains("outside 1..=30"));
        assert_eq!(
            serde_json::to_string(&LevelId::new(30).unwrap()).unwrap(),
            "30"
        );
    }

    #[test]
    fn profile_ids_are_validated_and_serialized_as_strings() {
        let id = profile_id();
        assert_eq!(id.as_str(), "preview-baseline");
        assert_eq!(serde_json::to_string(&id).unwrap(), "\"preview-baseline\"");
        assert_eq!(
            serde_json::from_str::<ProfileId>("\"preview-baseline\"").unwrap(),
            id
        );

        for invalid in ["", "Uppercase", "-leading", "has space", "a/b"] {
            assert!(ProfileId::new(invalid).is_err(), "{invalid:?} must fail");
        }
        assert!(ProfileId::new("a".repeat(ProfileId::MAX_LEN + 1)).is_err());
    }

    #[test]
    fn request_and_success_response_round_trip_through_json() {
        let request = SearchRequest::new(
            7,
            3,
            99,
            12,
            "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1",
            (0u64..13).map(|index| 0x11 + index).collect(),
            profile_id(),
            SearchLimits::new(Some(4), Some(50_000), Some(250), Some(1_000)),
            Some(42),
        );
        let encoded = serde_json::to_string(&request).unwrap();
        let decoded: SearchRequest = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, request);

        let result = SearchResult {
            best_move: Some(MoveChoice::new("e2", "e4", Some(PromotionPiece::Queen))),
            stop_reason: SearchStopReason::Completed,
            score: Some(Score::Mate { moves: -2 }),
            diagnostics: SearchDiagnostics {
                completed_depth: 3,
                nodes: 1234,
                elapsed_ms: 15,
                principal_variation: vec![MoveChoice::new("e2", "e4", None)],
                ..SearchDiagnostics::default()
            },
        };
        let response = SearchResponse::from_result(&request, result);
        let encoded = serde_json::to_string(&response).unwrap();
        let decoded: SearchResponse = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, response);
        assert!(encoded.contains("\"outcome\":\"search\""));
    }

    #[test]
    fn error_response_keeps_request_identity() {
        let request = SearchRequest::new(
            11,
            2,
            5,
            8,
            "invalid",
            vec![1],
            profile_id(),
            SearchLimits::default(),
            None,
        );
        let response = SearchResponse::from_error(
            &request,
            EngineError::new(EngineErrorCode::InvalidPosition, "bad FEN"),
        );
        let encoded = serde_json::to_string(&response).unwrap();
        let decoded: SearchResponse = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded.request_id, 11);
        assert_eq!(decoded.generation, 2);
        assert_eq!(decoded.game_id, 5);
        assert_eq!(decoded.ply, 8);
        assert!(matches!(
            decoded.outcome,
            SearchOutcome::Error {
                error: EngineError {
                    code: EngineErrorCode::InvalidPosition,
                    ..
                }
            }
        ));
    }
}
