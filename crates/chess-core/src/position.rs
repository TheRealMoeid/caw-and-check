//! Standard chess positions, legal moves and notation.
//!
//! [`Position`] wraps Shakmaty's standard-chess rules without exposing
//! Shakmaty types to the browser crate. Equality and hashing follow FIDE
//! repeated-position rules: board layout, side to move, castling rights and
//! legal en passant possibilities matter, while move counters do not.

use std::fmt;
use std::hash::{Hash, Hasher};

use shakmaty::fen::Fen;
use shakmaty::san::SanPlus;
use shakmaty::{CastlingMode, Chess, EnPassantMode, Position as _, Role, Square as ShakmatySquare};

use crate::pieces::{Color, Piece, PieceKind};

/// A chessboard square, indexed from `a1` through `h8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Square(u8);

impl Square {
    /// All 64 squares in rank order, from `a1` to `h8`.
    pub const ALL: [Self; 64] = {
        let mut squares = [Self(0); 64];
        let mut index = 0;
        while index < 64 {
            squares[index] = Self(index as u8);
            index += 1;
        }
        squares
    };

    /// Creates a square from zero-based file and rank indices.
    ///
    /// File `0` is `a`, file `7` is `h`; rank `0` is rank 1 and rank `7` is
    /// rank 8. Out-of-range coordinates return `None`.
    pub const fn from_coords(file: u8, rank: u8) -> Option<Self> {
        if file < 8 && rank < 8 {
            Some(Self(rank * 8 + file))
        } else {
            None
        }
    }

    /// Parses a lowercase algebraic square name such as `"e4"`.
    pub fn from_name(name: &str) -> Option<Self> {
        let bytes = name.as_bytes();
        if bytes.len() != 2 {
            return None;
        }
        let file = match bytes[0] {
            b'a'..=b'h' => bytes[0] - b'a',
            _ => return None,
        };
        let rank = match bytes[1] {
            b'1'..=b'8' => bytes[1] - b'1',
            _ => return None,
        };
        Self::from_coords(file, rank)
    }

    /// Zero-based file index (`0` for the a-file, `7` for the h-file).
    pub const fn file(self) -> u8 {
        self.0 % 8
    }

    /// Zero-based rank index (`0` for rank 1, `7` for rank 8).
    pub const fn rank(self) -> u8 {
        self.0 / 8
    }

    fn to_shakmaty(self) -> ShakmatySquare {
        ShakmatySquare::new(u32::from(self.0))
    }

    fn from_shakmaty(square: ShakmatySquare) -> Self {
        Self(u32::from(square) as u8)
    }
}

impl fmt::Display for Square {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let file = char::from(b'a' + self.file());
        write!(formatter, "{file}{}", self.rank() + 1)
    }
}

/// A legal standard-chess move.
///
/// Values are produced only by legal-move generation on a [`Position`], so
/// callers cannot invent impossible moves. For castling, [`Move::to`] is the
/// king's destination square (`g1`, `c1`, `g8` or `c8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Move {
    inner: shakmaty::Move,
    from: Square,
    to: Square,
}

impl Move {
    /// The square the piece moves from.
    pub const fn from(self) -> Square {
        self.from
    }

    /// The destination square shown to the player.
    ///
    /// This is the king's destination for castling and the capturing pawn's
    /// destination for en passant.
    pub const fn to(self) -> Square {
        self.to
    }

    /// The piece chosen for a promotion, if this is a promotion move.
    pub fn promotion(self) -> Option<PieceKind> {
        self.inner.promotion().map(piece_kind_from_role)
    }

    /// Whether this move captures an opposing piece, including en passant.
    pub const fn is_capture(self) -> bool {
        self.inner.is_capture()
    }

    /// Whether this move castles.
    pub const fn is_castle(self) -> bool {
        self.inner.is_castle()
    }

    /// Whether this move is an en passant capture.
    pub const fn is_en_passant(self) -> bool {
        self.inner.is_en_passant()
    }

    /// Whether this move promotes a pawn.
    pub const fn is_promotion(self) -> bool {
        self.inner.is_promotion()
    }
}

/// Why a FEN string could not become a standard chess position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PositionError {
    message: String,
}

impl fmt::Display for PositionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "invalid FEN: {}", self.message)
    }
}

impl std::error::Error for PositionError {}

/// Why a move could not be played on a position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveError {
    /// The move is not legal in this position.
    Illegal,
}

impl fmt::Display for MoveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the move is not legal in this position")
    }
}

impl std::error::Error for MoveError {}

/// Result of checking a single position, without game-history draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PositionStatus {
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
    /// Both sides have insufficient material, as detected by Shakmaty.
    ///
    /// This is the standard insufficient-material rule, not a general
    /// dead-position detector for every possible unplayable position.
    InsufficientMaterial,
}

/// A standard chess position.
///
/// Equality and hashing are inherited from Shakmaty's FIDE-aware repeated
/// position comparison: piece placement, side to move, castling rights and
/// legal en passant possibilities are considered, while halfmove and fullmove
/// counters are ignored.
#[derive(Clone, Debug)]
pub struct Position {
    inner: Chess,
}

impl Default for Position {
    fn default() -> Self {
        Self::start()
    }
}

impl PartialEq for Position {
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl Eq for Position {}

impl Hash for Position {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.inner.hash(state);
    }
}

impl Position {
    /// The standard starting position.
    pub fn start() -> Self {
        Self {
            inner: Chess::new(),
        }
    }

    /// Parses a FEN string as a standard chess position.
    pub fn from_fen(fen: &str) -> Result<Self, PositionError> {
        let parsed: Fen = fen
            .trim()
            .parse()
            .map_err(|error: shakmaty::fen::ParseFenError| PositionError {
                message: error.to_string(),
            })?;
        let inner = parsed
            .into_position::<Chess>(CastlingMode::Standard)
            .map_err(|error| PositionError {
                message: error.to_string(),
            })?;
        Ok(Self { inner })
    }

    /// Formats this position as a standard FEN string.
    ///
    /// The en passant target is written whenever a double pawn push has just
    /// happened, matching standard FEN notation. Repetition comparison uses
    /// Shakmaty's legal-en-passant rule instead.
    pub fn fen(&self) -> String {
        Fen::from_position(&self.inner, EnPassantMode::Always).to_string()
    }

    /// The piece on `square`, if any.
    pub fn piece_at(&self, square: Square) -> Option<Piece> {
        let square = square.to_shakmaty();
        let board = self.inner.board();
        let color = color_from_shakmaty(board.color_at(square)?);
        let kind = piece_kind_from_role(board.role_at(square)?);
        Some(Piece::new(color, kind))
    }

    /// The side whose turn it is to move.
    pub fn side_to_move(&self) -> Color {
        color_from_shakmaty(self.inner.turn())
    }

    /// The current halfmove clock, used for fifty- and seventy-five-move rules.
    pub fn halfmove_clock(&self) -> u32 {
        self.inner.halfmoves()
    }

    /// Whether the side to move is in check.
    pub fn is_check(&self) -> bool {
        self.inner.is_check()
    }

    /// The square of `color`'s king, if present.
    pub fn king_square(&self, color: Color) -> Option<Square> {
        self.inner
            .board()
            .king_of(color_to_shakmaty(color))
            .map(Square::from_shakmaty)
    }

    /// All legal moves in this position.
    pub fn legal_moves(&self) -> Vec<Move> {
        let side = self.inner.turn();
        self.inner
            .legal_moves()
            .into_iter()
            .map(|inner| wrap_move(inner, side))
            .collect()
    }

    /// All legal moves originating from `from`.
    pub fn legal_moves_from(&self, from: Square) -> Vec<Move> {
        self.legal_moves()
            .into_iter()
            .filter(|candidate| candidate.from == from)
            .collect()
    }

    /// All legal moves from `from` to `to`, including every promotion choice.
    ///
    /// For castling, `to` is the king's destination square. More than one
    /// result means the caller must ask which promotion piece to use.
    pub fn moves_to(&self, from: Square, to: Square) -> Vec<Move> {
        self.legal_moves_from(from)
            .into_iter()
            .filter(|candidate| candidate.to == to)
            .collect()
    }

    /// Whether `mv` is legal in this position.
    pub fn is_legal(&self, mv: Move) -> bool {
        self.inner.is_legal(mv.inner)
    }

    /// Plays a legal move and returns the resulting position.
    pub fn play(&self, mv: Move) -> Result<Self, MoveError> {
        self.inner
            .clone()
            .play(mv.inner)
            .map(|inner| Self { inner })
            .map_err(|_| MoveError::Illegal)
    }

    /// Standard Algebraic Notation for a legal move in this position.
    ///
    /// The notation includes check (`+`) and checkmate (`#`) suffixes.
    pub fn san(&self, mv: Move) -> Option<String> {
        if !self.inner.is_legal(mv.inner) {
            return None;
        }
        Some(SanPlus::from_move(self.inner.clone(), mv.inner).to_string())
    }

    /// The status of this position, ignoring repetition and move-count draws.
    pub fn status(&self) -> PositionStatus {
        if self.inner.is_checkmate() {
            return PositionStatus::Checkmate {
                winner: color_from_shakmaty(self.inner.turn()).opposite(),
            };
        }
        if self.inner.is_stalemate() {
            return PositionStatus::Stalemate;
        }
        if self.inner.is_insufficient_material() {
            return PositionStatus::InsufficientMaterial;
        }
        PositionStatus::Ongoing {
            check: self.inner.is_check(),
        }
    }
}

fn wrap_move(inner: shakmaty::Move, side_to_move: shakmaty::Color) -> Move {
    let fallback = Square::from_shakmaty(inner.to());
    let from = inner.from().map_or(fallback, Square::from_shakmaty);
    let to = inner.castling_side().map_or(fallback, |side| {
        Square::from_shakmaty(side.king_to(side_to_move))
    });
    Move { inner, from, to }
}

fn color_from_shakmaty(color: shakmaty::Color) -> Color {
    match color {
        shakmaty::Color::White => Color::White,
        shakmaty::Color::Black => Color::Black,
    }
}

fn color_to_shakmaty(color: Color) -> shakmaty::Color {
    match color {
        Color::White => shakmaty::Color::White,
        Color::Black => shakmaty::Color::Black,
    }
}

fn piece_kind_from_role(role: Role) -> PieceKind {
    match role {
        Role::King => PieceKind::King,
        Role::Queen => PieceKind::Queen,
        Role::Rook => PieceKind::Rook,
        Role::Bishop => PieceKind::Bishop,
        Role::Knight => PieceKind::Knight,
        Role::Pawn => PieceKind::Pawn,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_names_round_trip_through_coordinates() {
        for square in Square::ALL {
            let name = square.to_string();
            assert_eq!(Square::from_name(&name), Some(square));
            assert_eq!(
                Square::from_coords(square.file(), square.rank()),
                Some(square)
            );
        }
    }

    #[test]
    fn out_of_range_squares_are_rejected() {
        assert_eq!(Square::from_coords(8, 0), None);
        assert_eq!(Square::from_coords(0, 8), None);
        assert_eq!(Square::from_name("i1"), None);
        assert_eq!(Square::from_name("a9"), None);
        assert_eq!(Square::from_name("A1"), None);
        assert_eq!(Square::from_name("a"), None);
    }

    #[test]
    fn position_equality_ignores_move_counters_but_tracks_en_passant_rights() {
        let first = Position::from_fen("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1").unwrap();
        let later = Position::from_fen("4k3/8/8/8/8/8/4P3/4K3 w - - 17 42").unwrap();
        assert_eq!(first, later);

        let after_double_push = Position::from_fen("4k3/8/8/8/4P3/8/8/4K3 b - e3 0 1").unwrap();
        let no_capture_available = Position::from_fen("4k3/8/8/8/4P3/8/8/4K3 b - - 0 1").unwrap();
        assert_eq!(
            after_double_push, no_capture_available,
            "an en passant target that cannot legally be captured must not distinguish positions"
        );
    }
}
