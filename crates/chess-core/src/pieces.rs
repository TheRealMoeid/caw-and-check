//! Piece identity and piece-set artwork mapping.
//!
//! Board components ask for a [`Piece`]'s asset path through the active
//! [`PieceSet`]. Introducing another SVG set later means adding a variant
//! here and a matching folder under `assets/pieces/`; board rendering does
//! not need to know individual filenames.
//!
//! These types are shared by the rules model and the UI. They describe what a
//! piece is; legal move generation lives in [`crate::position`].

use std::fmt;

/// The piece set used by the running application.
pub const ACTIVE_PIECE_SET: PieceSet = PieceSet::Sahne;

/// Side of the board a piece belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Color {
    /// White pieces, which start on ranks 1 and 2.
    White,
    /// Black pieces, which start on ranks 7 and 8.
    Black,
}

impl Color {
    /// Both colors, white first.
    pub const ALL: [Self; 2] = [Self::White, Self::Black];

    /// Prefix used by the vendored Sahne SVG filenames (`w` or `b`).
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::White => "w",
            Self::Black => "b",
        }
    }

    /// Human-readable color name for accessible labels and display text.
    pub const fn label(self) -> &'static str {
        match self {
            Self::White => "White",
            Self::Black => "Black",
        }
    }

    /// The opposing side.
    pub const fn opposite(self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White,
        }
    }
}

/// The six chess piece types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PieceKind {
    /// The king, whose safety defines check and checkmate.
    King,
    /// The queen, moving along ranks, files and diagonals.
    Queen,
    /// The rook, moving along ranks and files.
    Rook,
    /// The bishop, moving along diagonals.
    Bishop,
    /// The knight, moving in an L-shape and jumping over pieces.
    Knight,
    /// The pawn, moving forward and capturing diagonally.
    Pawn,
}

impl PieceKind {
    /// All six piece kinds in conventional descending value order.
    pub const ALL: [Self; 6] = [
        Self::King,
        Self::Queen,
        Self::Rook,
        Self::Bishop,
        Self::Knight,
        Self::Pawn,
    ];

    /// Code used by the vendored Sahne SVG filenames.
    pub const fn code(self) -> &'static str {
        match self {
            Self::King => "k",
            Self::Queen => "q",
            Self::Rook => "r",
            Self::Bishop => "b",
            Self::Knight => "n",
            Self::Pawn => "p",
        }
    }

    /// Human-readable piece name for display text.
    pub const fn name(self) -> &'static str {
        match self {
            Self::King => "king",
            Self::Queen => "queen",
            Self::Rook => "rook",
            Self::Bishop => "bishop",
            Self::Knight => "knight",
            Self::Pawn => "pawn",
        }
    }
}

/// Legal pawn-promotion choices, in picker display order.
///
/// Kings and pawns are never promotion choices.
pub const PROMOTION_CHOICES: [PieceKind; 4] = [
    PieceKind::Queen,
    PieceKind::Rook,
    PieceKind::Bishop,
    PieceKind::Knight,
];

/// A colored piece. This is identity shared by the rules model and display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Piece {
    color: Color,
    kind: PieceKind,
}

impl Piece {
    /// Creates a piece from its color and kind.
    pub const fn new(color: Color, kind: PieceKind) -> Self {
        Self { color, kind }
    }

    /// Returns which side the piece belongs to.
    pub const fn color(self) -> Color {
        self.color
    }

    /// Returns the piece's kind.
    pub const fn kind(self) -> PieceKind {
        self.kind
    }

    /// Browser-relative path to this piece's artwork in `set`.
    ///
    /// Paths are relative to the site root and are copied locally by Trunk;
    /// they never reference a remote host.
    pub fn asset_path(self, set: PieceSet) -> String {
        format!(
            "assets/pieces/{}/{}{}.svg",
            set.folder(),
            self.color.prefix(),
            self.kind.code()
        )
    }
}

impl fmt::Display for Piece {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.color.label(), self.kind.name())
    }
}

/// Available piece artwork collections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PieceSet {
    /// Sahne Chess & Checkers Pieces by BarioIsCoding (MIT No Attribution).
    Sahne,
}

impl PieceSet {
    /// Folder under `assets/pieces/` that contains this set.
    pub const fn folder(self) -> &'static str {
        match self {
            Self::Sahne => "sahne",
        }
    }

    /// Human-readable attribution for the asset credits screen.
    pub const fn attribution(self) -> &'static str {
        match self {
            Self::Sahne => "Sahne Chess & Checkers Pieces by BarioIsCoding (MIT No Attribution)",
        }
    }
}

/// All twelve colored pieces, in white-then-black order.
pub const fn all_pieces() -> [Piece; 12] {
    [
        Piece::new(Color::White, PieceKind::King),
        Piece::new(Color::White, PieceKind::Queen),
        Piece::new(Color::White, PieceKind::Rook),
        Piece::new(Color::White, PieceKind::Bishop),
        Piece::new(Color::White, PieceKind::Knight),
        Piece::new(Color::White, PieceKind::Pawn),
        Piece::new(Color::Black, PieceKind::King),
        Piece::new(Color::Black, PieceKind::Queen),
        Piece::new(Color::Black, PieceKind::Rook),
        Piece::new(Color::Black, PieceKind::Bishop),
        Piece::new(Color::Black, PieceKind::Knight),
        Piece::new(Color::Black, PieceKind::Pawn),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_piece_maps_to_a_unique_sahne_svg() {
        let paths: HashSet<String> = all_pieces()
            .into_iter()
            .map(|piece| piece.asset_path(PieceSet::Sahne))
            .collect();

        assert_eq!(paths.len(), 12);
        assert!(paths.contains("assets/pieces/sahne/wk.svg"));
        assert!(paths.contains("assets/pieces/sahne/bp.svg"));
    }

    #[test]
    fn paths_are_local_and_follow_the_set_folder() {
        for piece in all_pieces() {
            let path = piece.asset_path(ACTIVE_PIECE_SET);
            assert!(path.starts_with("assets/pieces/sahne/"));
            assert!(path.ends_with(".svg"));
            assert!(!path.contains("://"));
        }
    }

    #[test]
    fn display_uses_readable_piece_names() {
        let piece = Piece::new(Color::Black, PieceKind::Knight);
        assert_eq!(piece.to_string(), "Black knight");
    }
}
