//! Live game state, recorded move history and draw handling.
//!
//! The [`Game`] owns the authoritative live position and an immutable snapshot
//! after every move. Review navigation lives in [`crate::review`] and only
//! reads these snapshots; it never changes live play.

use std::collections::HashMap;
use std::fmt;

use crate::pieces::Color;
use crate::position::{Move, Position, PositionError, PositionStatus};

/// Result of a game, including history-dependent draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStatus {
    /// The game continues; `check` reports whether the side to move is in check.
    Ongoing {
        /// Whether the side to move is currently in check.
        check: bool,
    },
    /// The side to move is checkmated.
    Checkmate {
        /// The side that delivered checkmate.
        winner: Color,
    },
    /// The side to move has no legal move and is not in check.
    Stalemate,
    /// The game ended by a draw rule.
    Draw(DrawReason),
}

impl GameStatus {
    /// Whether play has ended.
    pub const fn is_over(self) -> bool {
        !matches!(self, Self::Ongoing { .. })
    }
}

/// Why a game ended in a draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawReason {
    /// Both sides have insufficient material under Shakmaty's material test.
    ///
    /// This is not a general dead-position detector for every position where
    /// checkmate is impossible.
    InsufficientMaterial,
    /// The same position occurred at least three times and a player claimed it.
    ThreefoldRepetition,
    /// At least 50 moves by each side passed without a pawn move or capture,
    /// and a player claimed it.
    FiftyMoveRule,
    /// The same position occurred five times and the draw was automatic.
    FivefoldRepetition,
    /// At least 75 moves by each side passed without a pawn move or capture,
    /// and the draw was automatic. Checkmate on the final move takes precedence.
    SeventyFiveMoveRule,
}

impl DrawReason {
    /// Short human-readable reason for announcements and labels.
    pub const fn label(self) -> &'static str {
        match self {
            Self::InsufficientMaterial => "insufficient material",
            Self::ThreefoldRepetition => "threefold repetition",
            Self::FiftyMoveRule => "fifty-move rule",
            Self::FivefoldRepetition => "fivefold repetition",
            Self::SeventyFiveMoveRule => "seventy-five-move rule",
        }
    }
}

impl fmt::Display for DrawReason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

/// A draw that a player may claim in the current live position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawClaim {
    /// Claim a draw because the current position appeared at least three times.
    ThreefoldRepetition,
    /// Claim a draw because the fifty-move halfmove clock reached 100 plies.
    FiftyMoveRule,
}

impl DrawClaim {
    /// The resulting draw reason once the claim is accepted.
    pub const fn reason(self) -> DrawReason {
        match self {
            Self::ThreefoldRepetition => DrawReason::ThreefoldRepetition,
            Self::FiftyMoveRule => DrawReason::FiftyMoveRule,
        }
    }

    /// Short human-readable claim label.
    pub const fn label(self) -> &'static str {
        self.reason().label()
    }
}

/// Error returned when a draw claim is not currently available.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawClaimError {
    /// The requested claim is not valid in the current live position.
    NotAvailable,
}

impl fmt::Display for DrawClaimError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("that draw claim is not available in the current position")
    }
}

impl std::error::Error for DrawClaimError {}

/// Error returned when a move cannot be added to a game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameError {
    /// The game is already over.
    GameOver,
    /// The move is not legal in the current live position.
    IllegalMove,
}

impl fmt::Display for GameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GameOver => formatter.write_str("the game is already over"),
            Self::IllegalMove => formatter.write_str("the move is not legal in the live position"),
        }
    }
}

impl std::error::Error for GameError {}

/// One played move and the immutable position after it.
#[derive(Debug, Clone)]
pub struct MoveRecord {
    mv: Move,
    san: String,
    side: Color,
    position: Position,
    status: GameStatus,
}

impl MoveRecord {
    /// The move that was played.
    pub const fn mv(&self) -> Move {
        self.mv
    }

    /// Standard Algebraic Notation, including check/checkmate suffixes.
    pub fn san(&self) -> &str {
        &self.san
    }

    /// The side that made this move.
    pub const fn side(&self) -> Color {
        self.side
    }

    /// The position immediately after this move.
    pub fn position(&self) -> &Position {
        &self.position
    }

    /// The game status immediately after this move, before any later claim.
    pub const fn status(&self) -> GameStatus {
        self.status
    }
}

/// A live standard-chess game with recorded history.
///
/// The live position is the authority for legal moves. Repetition is counted
/// with [`Position`]'s Shakmaty-provided FIDE-aware equality and hashing.
/// Review cursors are intentionally kept outside this type.
#[derive(Debug, Clone)]
pub struct Game {
    initial: Position,
    initial_status: GameStatus,
    live: Position,
    records: Vec<MoveRecord>,
    position_counts: HashMap<Position, u32>,
    status: GameStatus,
    unrated_practice: bool,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    /// Starts a new local game from the standard starting position.
    pub fn new() -> Self {
        Self::from_position(Position::start())
    }

    /// Starts a new game from a FEN position.
    pub fn from_fen(fen: &str) -> Result<Self, PositionError> {
        Position::from_fen(fen).map(Self::from_position)
    }

    fn from_position(initial: Position) -> Self {
        let mut position_counts = HashMap::new();
        position_counts.insert(initial.clone(), 1);
        let initial_status = evaluate_status(&initial, &position_counts);
        Self {
            live: initial.clone(),
            initial,
            initial_status,
            records: Vec::new(),
            position_counts,
            status: initial_status,
            unrated_practice: false,
        }
    }

    /// The initial position of this game.
    pub fn initial_position(&self) -> &Position {
        &self.initial
    }

    /// The authoritative live position.
    pub fn position(&self) -> &Position {
        &self.live
    }

    /// The current live game status.
    pub const fn status(&self) -> GameStatus {
        self.status
    }

    /// Number of moves played in the live game.
    pub fn ply_count(&self) -> usize {
        self.records.len()
    }

    /// The live move history, one record per ply.
    pub fn records(&self) -> &[MoveRecord] {
        &self.records
    }

    /// Whether a takeback has marked this game as unrated practice.
    pub const fn is_unrated_practice(&self) -> bool {
        self.unrated_practice
    }

    /// The side whose turn it is to move in the live position.
    pub fn side_to_move(&self) -> Color {
        self.live.side_to_move()
    }

    /// Legal moves from the live position.
    pub fn legal_moves(&self) -> Vec<Move> {
        self.live.legal_moves()
    }

    /// Legal moves from `from` in the live position.
    pub fn legal_moves_from(&self, from: crate::position::Square) -> Vec<Move> {
        self.live.legal_moves_from(from)
    }

    /// Legal moves from `from` to `to` in the live position, including every
    /// promotion choice.
    pub fn moves_to(
        &self,
        from: crate::position::Square,
        to: crate::position::Square,
    ) -> Vec<Move> {
        self.live.moves_to(from, to)
    }

    /// The position at `ply`, where `0` is the initial position and the current
    /// `ply_count()` is the live position.
    pub fn position_at(&self, ply: usize) -> Option<&Position> {
        if ply == 0 {
            Some(&self.initial)
        } else {
            self.records.get(ply - 1).map(|record| &record.position)
        }
    }

    /// Every position of the live game in chronological order.
    ///
    /// The iterator yields the initial position first, then the position after
    /// each recorded move, ending with the live position. Search uses it to
    /// seed repetition detection without exposing the private occurrence map.
    pub fn positions(&self) -> impl Iterator<Item = &Position> {
        std::iter::once(&self.initial).chain(self.records.iter().map(|record| &record.position))
    }

    /// The move record that reached `ply` (`ply >= 1`).
    pub fn record_at(&self, ply: usize) -> Option<&MoveRecord> {
        ply.checked_sub(1).and_then(|index| self.records.get(index))
    }

    /// The status at `ply`.
    ///
    /// At the live ply this includes a claimed draw. Earlier plies return the
    /// status recorded immediately after that move.
    pub fn status_at(&self, ply: usize) -> Option<GameStatus> {
        if ply > self.records.len() {
            return None;
        }
        if ply == self.records.len() {
            Some(self.status)
        } else if ply == 0 {
            Some(self.initial_status)
        } else {
            Some(self.records[ply - 1].status)
        }
    }

    /// Plays a legal move in the live position and records its snapshot.
    pub fn play(&mut self, mv: Move) -> Result<&MoveRecord, GameError> {
        if self.status.is_over() {
            return Err(GameError::GameOver);
        }

        let san = self.live.san(mv).ok_or(GameError::IllegalMove)?;
        let side = self.live.side_to_move();
        let next = self.live.play(mv).map_err(|_| GameError::IllegalMove)?;

        let count = self.position_counts.entry(next.clone()).or_insert(0);
        *count = count.saturating_add(1);
        let status = evaluate_status(&next, &self.position_counts);

        self.live = next.clone();
        self.records.push(MoveRecord {
            mv,
            san,
            side,
            position: next,
            status,
        });
        self.status = status;
        self.records.last().ok_or(GameError::IllegalMove)
    }

    /// Draw claims currently available in the live position.
    ///
    /// Claims apply to the position that already exists; claims by declaring an
    /// intended move in advance are outside this milestone.
    pub fn claimable_draws(&self) -> Vec<DrawClaim> {
        if self.status.is_over() {
            return Vec::new();
        }

        let mut claims = Vec::new();
        let occurrences = self
            .position_counts
            .get(&self.live)
            .copied()
            .unwrap_or_default();
        if occurrences >= 3 {
            claims.push(DrawClaim::ThreefoldRepetition);
        }
        if self.live.halfmove_clock() >= 100 {
            claims.push(DrawClaim::FiftyMoveRule);
        }
        claims
    }

    /// Claims an available draw and ends the live game.
    pub fn claim_draw(&mut self, claim: DrawClaim) -> Result<(), DrawClaimError> {
        if !self.claimable_draws().contains(&claim) {
            return Err(DrawClaimError::NotAvailable);
        }
        self.status = GameStatus::Draw(claim.reason());
        Ok(())
    }

    /// Takes back the most recent live move and returns its record.
    ///
    /// History is truncated to the previous position, any claimed draw is
    /// cleared, and the game is marked as unrated practice. Returns `None` when
    /// there is no live move to take back.
    pub fn take_back(&mut self) -> Option<MoveRecord> {
        let record = self.records.pop()?;

        let remove_key = if let Some(count) = self.position_counts.get_mut(&record.position) {
            *count = count.saturating_sub(1);
            *count == 0
        } else {
            false
        };
        if remove_key {
            self.position_counts.remove(&record.position);
        }

        if let Some(previous) = self.records.last() {
            self.live = previous.position.clone();
            self.status = previous.status;
        } else {
            self.live = self.initial.clone();
            self.status = self.initial_status;
        }
        self.unrated_practice = true;
        Some(record)
    }
}

fn evaluate_status(position: &Position, counts: &HashMap<Position, u32>) -> GameStatus {
    match position.status() {
        PositionStatus::Checkmate { winner } => GameStatus::Checkmate { winner },
        PositionStatus::Stalemate => GameStatus::Stalemate,
        PositionStatus::InsufficientMaterial => GameStatus::Draw(DrawReason::InsufficientMaterial),
        PositionStatus::Ongoing { check } => {
            // Checkmate takes precedence above. These automatic draws apply
            // only while the game is otherwise still in progress.
            if counts.get(position).copied().unwrap_or_default() >= 5 {
                GameStatus::Draw(DrawReason::FivefoldRepetition)
            } else if position.halfmove_clock() >= 150 {
                GameStatus::Draw(DrawReason::SeventyFiveMoveRule)
            } else {
                GameStatus::Ongoing { check }
            }
        }
    }
}
