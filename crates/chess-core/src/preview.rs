//! Static board fixtures for the visual shell.
//!
//! This is deliberately not a rules engine. It only places pieces for the
//! preview board until the legal-move layer is introduced.

use crate::pieces::{Color, Piece, PieceKind};

/// Pieces on the starting squares, indexed as `board[rank][file]`:
/// rank 0 is rank 1 (White's back rank), file 0 is the a-file.
pub const fn starting_position() -> [[Option<Piece>; 8]; 8] {
    const BACK_RANK: [PieceKind; 8] = [
        PieceKind::Rook,
        PieceKind::Knight,
        PieceKind::Bishop,
        PieceKind::Queen,
        PieceKind::King,
        PieceKind::Bishop,
        PieceKind::Knight,
        PieceKind::Rook,
    ];

    let mut board = [[None; 8]; 8];
    let mut file = 0;

    while file < 8 {
        board[0][file] = Some(Piece::new(Color::White, BACK_RANK[file]));
        board[1][file] = Some(Piece::new(Color::White, PieceKind::Pawn));
        board[6][file] = Some(Piece::new(Color::Black, PieceKind::Pawn));
        board[7][file] = Some(Piece::new(Color::Black, BACK_RANK[file]));
        file += 1;
    }

    board
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_fixture_has_thirty_two_pieces() {
        let board = starting_position();
        let count = board
            .iter()
            .flatten()
            .filter(|square| square.is_some())
            .count();
        assert_eq!(count, 32);
    }

    #[test]
    fn starting_fixture_places_kings_queens_and_rooks_correctly() {
        let board = starting_position();

        assert_eq!(board[0][4], Some(Piece::new(Color::White, PieceKind::King)));
        assert_eq!(
            board[0][3],
            Some(Piece::new(Color::White, PieceKind::Queen))
        );
        assert_eq!(board[0][0], Some(Piece::new(Color::White, PieceKind::Rook)));
        assert_eq!(board[7][4], Some(Piece::new(Color::Black, PieceKind::King)));
        assert_eq!(
            board[7][3],
            Some(Piece::new(Color::Black, PieceKind::Queen))
        );
        assert_eq!(board[7][7], Some(Piece::new(Color::Black, PieceKind::Rook)));
    }

    #[test]
    fn middle_ranks_start_empty() {
        let board = starting_position();
        for rank in [2, 3, 4, 5] {
            assert!(board[rank].iter().all(Option::is_none));
        }
    }
}
