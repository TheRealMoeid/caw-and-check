//! Read-only review navigation over a [`Game`]'s history.
//!
//! A [`ReviewCursor`] is a small value kept separately from the live game.
//! Moving it changes only which historical snapshot is inspected; it never
//! mutates [`Game`].

use crate::game::{Game, GameStatus, MoveRecord};
use crate::position::Position;

/// A read-only cursor selecting one ply of a game's history.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ReviewCursor {
    ply: usize,
}

impl ReviewCursor {
    /// Creates a cursor at a ply, clamped to the game when read.
    pub const fn at(ply: usize) -> Self {
        Self { ply }
    }

    /// Creates a cursor positioned at the game's live ply.
    pub fn at_live(game: &Game) -> Self {
        Self {
            ply: game.ply_count(),
        }
    }

    /// The selected ply before clamping.
    pub const fn ply(self) -> usize {
        self.ply
    }

    /// The selected ply clamped to `0..=game.ply_count()`.
    pub fn clamped_ply(self, game: &Game) -> usize {
        self.ply.min(game.ply_count())
    }

    /// Whether this cursor currently points at the live position.
    pub fn is_live(self, game: &Game) -> bool {
        self.clamped_ply(game) == game.ply_count()
    }

    /// Returns a cursor at the initial position.
    pub const fn first(self) -> Self {
        Self { ply: 0 }
    }

    /// Moves one ply earlier, stopping at the initial position.
    pub const fn previous(self) -> Self {
        Self {
            ply: self.ply.saturating_sub(1),
        }
    }

    /// Moves one ply later, stopping at the live position.
    pub fn next(self, game: &Game) -> Self {
        Self {
            ply: self
                .clamped_ply(game)
                .saturating_add(1)
                .min(game.ply_count()),
        }
    }

    /// Returns a cursor at the live position.
    pub fn latest(self, game: &Game) -> Self {
        Self::at_live(game)
    }

    /// The position selected by this cursor.
    pub fn position(self, game: &Game) -> &Position {
        game.position_at(self.clamped_ply(game))
            .unwrap_or_else(|| game.position())
    }

    /// The status selected by this cursor.
    pub fn status(self, game: &Game) -> GameStatus {
        game.status_at(self.clamped_ply(game))
            .unwrap_or_else(|| game.status())
    }

    /// The move record selected by this cursor, or `None` at the initial ply.
    pub fn record(self, game: &Game) -> Option<&MoveRecord> {
        let ply = self.clamped_ply(game);
        game.record_at(ply)
    }
}
