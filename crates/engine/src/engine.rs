//! Request validation and the public engine facade.

use caw_and_check_core::position::Position;
use caw_and_check_engine_protocol::{
    EngineError, EngineErrorCode, PROTOCOL_VERSION, SearchRequest, SearchResponse,
};

use crate::clock::{CancellationToken, Clock};
use crate::profile::{ProfileRegistry, resolve_limits};
use crate::search::search_position;
use crate::tt::TranspositionTable;

/// Default transposition-table allocation (4 MiB).
pub const DEFAULT_TABLE_SIZE_BYTES: usize = 4 * 1024 * 1024;

/// Stateful engine facade.
///
/// The engine owns only a profile registry and a fixed-size transposition
/// table. It does not own a `Game` or any UI state: callers send an immutable
/// request and validate the response against their own live game.
#[derive(Debug, Clone)]
pub struct Engine {
    registry: ProfileRegistry,
    table: TranspositionTable,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    /// Creates an engine with the built-in preview profile and the default
    /// 4 MiB transposition table.
    pub fn new() -> Self {
        Self::with_registry(ProfileRegistry::builtin(), DEFAULT_TABLE_SIZE_BYTES)
    }

    /// Creates an engine with the built-in registry and a chosen table budget.
    ///
    /// The table rounds down to a power-of-two slot count. Zero disables it.
    pub fn with_table_size(table_size_bytes: usize) -> Self {
        Self::with_registry(ProfileRegistry::builtin(), table_size_bytes)
    }

    /// Creates an engine with a custom profile registry and table budget.
    pub fn with_registry(registry: ProfileRegistry, table_size_bytes: usize) -> Self {
        Self {
            registry,
            table: TranspositionTable::new(table_size_bytes),
        }
    }

    /// The profile registry used to resolve requests.
    pub fn registry(&self) -> &ProfileRegistry {
        &self.registry
    }

    /// Actual transposition-table allocation in bytes.
    pub fn table_size_bytes(&self) -> usize {
        self.table.size_bytes()
    }

    /// Validates and executes one search request.
    ///
    /// Invalid requests produce a structured error response instead of a
    /// panic. A valid request always returns either a legal move or an error;
    /// even zero budgets return a legal fallback move.
    pub fn search(
        &mut self,
        request: &SearchRequest,
        clock: &dyn Clock,
        cancel: &dyn CancellationToken,
    ) -> SearchResponse {
        if request.protocol_version != PROTOCOL_VERSION {
            return SearchResponse::from_error(
                request,
                EngineError::new(
                    EngineErrorCode::UnsupportedProtocolVersion,
                    format!(
                        "protocol version {} is not supported (expected {PROTOCOL_VERSION})",
                        request.protocol_version
                    ),
                ),
            );
        }

        let position = match Position::from_fen(&request.position_fen) {
            Ok(position) => position,
            Err(error) => {
                return SearchResponse::from_error(
                    request,
                    EngineError::new(EngineErrorCode::InvalidPosition, error.to_string()),
                );
            }
        };

        let current_key = position.position_key();
        let expected_history_len = u64::from(request.ply) + 1;
        if request.history_keys.is_empty()
            || request.history_keys.last() != Some(&current_key)
            || request.history_keys.len() as u64 != expected_history_len
        {
            return SearchResponse::from_error(
                request,
                EngineError::new(
                    EngineErrorCode::InvalidHistoryKeys,
                    format!(
                        "history_keys must be non-empty, end with the current position key, \
                         and contain ply + 1 ({expected_history_len}) keys"
                    ),
                ),
            );
        }

        let default_limits = match self.registry.get(&request.profile_id) {
            Some(profile) => profile.default_limits(),
            None => {
                return SearchResponse::from_error(
                    request,
                    EngineError::new(
                        EngineErrorCode::UnknownProfile,
                        format!("profile '{}' is not registered", request.profile_id),
                    ),
                );
            }
        };

        let limits = match resolve_limits(default_limits, request.limits) {
            Ok(limits) => limits,
            Err(reason) => {
                return SearchResponse::from_error(
                    request,
                    EngineError::new(EngineErrorCode::InvalidLimits, reason),
                );
            }
        };

        let result = search_position(
            &position,
            &request.history_keys,
            limits,
            &mut self.table,
            clock,
            cancel,
        );
        SearchResponse::from_result(request, result)
    }
}
