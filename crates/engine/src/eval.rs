//! Classical, deterministic position evaluation.
//!
//! The baseline combines material, vertically mirrored tapered piece-square
//! tables, the bishop pair, basic doubled/isolated pawn penalties and a tiny
//! side-to-move tempo bonus. Values are heuristics to tune against game
//! results; they are not claims about human playing strength.
//!
//! Three invariants are enforced by tests:
//! - colour symmetry under vertical mirroring plus colour swapping;
//! - material monotonicity;
//! - pure static evaluation never overrides search's terminal/draw handling.

use caw_and_check_core::pieces::{Color, PieceKind};
use caw_and_check_core::position::{Position, Square};

/// Side-to-move bonus in centipawns.
const TEMPO_BONUS: i32 = 10;

/// Evaluation is clamped well below mate scores.
const EVAL_LIMIT: i32 = 50_000;

const PHASE_MAX: i32 = 24;
const BISHOP_PAIR_MG: i32 = 30;
const BISHOP_PAIR_EG: i32 = 40;
const DOUBLED_PAWN_MG: i32 = 12;
const DOUBLED_PAWN_EG: i32 = 25;
const ISOLATED_PAWN_MG: i32 = 12;
const ISOLATED_PAWN_EG: i32 = 15;

const PAWN_MG: [i32; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0, //
    50, 50, 50, 50, 50, 50, 50, 50, //
    10, 10, 20, 30, 30, 20, 10, 10, //
    5, 5, 10, 25, 25, 10, 5, 5, //
    0, 0, 0, 20, 20, 0, 0, 0, //
    5, -5, -10, 0, 0, -10, -5, 5, //
    5, 10, 10, -20, -20, 10, 10, 5, //
    0, 0, 0, 0, 0, 0, 0, 0,
];
const PAWN_EG: [i32; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0, //
    80, 80, 80, 80, 80, 80, 80, 80, //
    50, 50, 50, 50, 50, 50, 50, 50, //
    30, 30, 30, 30, 30, 30, 30, 30, //
    15, 15, 15, 15, 15, 15, 15, 15, //
    5, 5, 5, 5, 5, 5, 5, 5, //
    0, 0, 0, 0, 0, 0, 0, 0, //
    0, 0, 0, 0, 0, 0, 0, 0,
];
const KNIGHT_MG: [i32; 64] = [
    -50, -40, -30, -30, -30, -30, -40, -50, //
    -40, -20, 0, 0, 0, 0, -20, -40, //
    -30, 0, 10, 15, 15, 10, 0, -30, //
    -30, 5, 15, 20, 20, 15, 5, -30, //
    -30, 0, 15, 20, 20, 15, 0, -30, //
    -30, 5, 10, 15, 15, 10, 5, -30, //
    -40, -20, 0, 5, 5, 0, -20, -40, //
    -50, -40, -30, -30, -30, -30, -40, -50,
];
const KNIGHT_EG: [i32; 64] = KNIGHT_MG;
const BISHOP_MG: [i32; 64] = [
    -20, -10, -10, -10, -10, -10, -10, -20, //
    -10, 0, 0, 0, 0, 0, 0, -10, //
    -10, 0, 5, 10, 10, 5, 0, -10, //
    -10, 5, 5, 10, 10, 5, 5, -10, //
    -10, 0, 10, 10, 10, 10, 0, -10, //
    -10, 10, 10, 10, 10, 10, 10, -10, //
    -10, 5, 0, 0, 0, 0, 5, -10, //
    -20, -10, -10, -10, -10, -10, -10, -20,
];
const BISHOP_EG: [i32; 64] = BISHOP_MG;
const ROOK_MG: [i32; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0, //
    5, 10, 10, 10, 10, 10, 10, 5, //
    -5, 0, 0, 0, 0, 0, 0, -5, //
    -5, 0, 0, 0, 0, 0, 0, -5, //
    -5, 0, 0, 0, 0, 0, 0, -5, //
    -5, 0, 0, 0, 0, 0, 0, -5, //
    -5, 0, 0, 0, 0, 0, 0, -5, //
    0, 0, 0, 5, 5, 0, 0, 0,
];
const ROOK_EG: [i32; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0, //
    10, 10, 10, 10, 10, 10, 10, 10, //
    0, 0, 0, 0, 0, 0, 0, 0, //
    0, 0, 0, 0, 0, 0, 0, 0, //
    0, 0, 0, 0, 0, 0, 0, 0, //
    0, 0, 0, 0, 0, 0, 0, 0, //
    0, 0, 0, 0, 0, 0, 0, 0, //
    0, 0, 0, 0, 0, 0, 0, 0,
];
const QUEEN_MG: [i32; 64] = [
    -20, -10, -10, -5, -5, -10, -10, -20, //
    -10, 0, 0, 0, 0, 0, 0, -10, //
    -10, 0, 5, 5, 5, 5, 0, -10, //
    -5, 0, 5, 5, 5, 5, 0, -5, //
    0, 0, 5, 5, 5, 5, 0, -5, //
    -10, 5, 5, 5, 5, 5, 0, -10, //
    -10, 0, 5, 0, 0, 0, 0, -10, //
    -20, -10, -10, -5, -5, -10, -10, -20,
];
const QUEEN_EG: [i32; 64] = QUEEN_MG;
const KING_MG: [i32; 64] = [
    -30, -40, -40, -50, -50, -40, -40, -30, //
    -30, -40, -40, -50, -50, -40, -40, -30, //
    -30, -40, -40, -50, -50, -40, -40, -30, //
    -30, -40, -40, -50, -50, -40, -40, -30, //
    -20, -30, -30, -40, -40, -30, -30, -20, //
    -10, -20, -20, -20, -20, -20, -20, -10, //
    20, 20, 0, 0, 0, 0, 20, 20, //
    20, 30, 10, 0, 0, 10, 30, 20,
];
const KING_EG: [i32; 64] = [
    -50, -40, -30, -20, -20, -30, -40, -50, //
    -30, -20, -10, 0, 0, -10, -20, -30, //
    -30, -10, 20, 30, 30, 20, -10, -30, //
    -30, -10, 30, 40, 40, 30, -10, -30, //
    -30, -10, 30, 40, 40, 30, -10, -30, //
    -30, -10, 20, 30, 30, 20, -10, -30, //
    -30, -30, 0, 0, 0, 0, -30, -30, //
    -50, -30, -30, -30, -30, -30, -30, -50,
];

/// Static evaluation in centipawns from White's point of view.
///
/// Does not include a tempo bonus and never returns a mate score.
pub fn evaluate_white(position: &Position) -> i32 {
    let mut mg = 0i32;
    let mut eg = 0i32;
    let mut phase = 0i32;
    let mut bishops = [0u8; 2];
    let mut pawn_files = [[0u8; 8]; 2];

    for (square, piece) in position.pieces() {
        let color_index = color_index(piece.color());
        let sign = if piece.color() == Color::White { 1 } else { -1 };
        let table_index = table_index(piece.color(), square);
        let (material_mg, material_eg, table_mg, table_eg) = match piece.kind() {
            PieceKind::Pawn => {
                pawn_files[color_index][square.file() as usize] += 1;
                (100, 120, PAWN_MG[table_index], PAWN_EG[table_index])
            }
            PieceKind::Knight => (320, 300, KNIGHT_MG[table_index], KNIGHT_EG[table_index]),
            PieceKind::Bishop => {
                bishops[color_index] += 1;
                (330, 340, BISHOP_MG[table_index], BISHOP_EG[table_index])
            }
            PieceKind::Rook => (500, 520, ROOK_MG[table_index], ROOK_EG[table_index]),
            PieceKind::Queen => (900, 950, QUEEN_MG[table_index], QUEEN_EG[table_index]),
            PieceKind::King => (0, 0, KING_MG[table_index], KING_EG[table_index]),
        };
        mg += sign * (material_mg + table_mg);
        eg += sign * (material_eg + table_eg);
        phase += match piece.kind() {
            PieceKind::Knight | PieceKind::Bishop => 1,
            PieceKind::Rook => 2,
            PieceKind::Queen => 4,
            PieceKind::Pawn | PieceKind::King => 0,
        };
    }

    if bishops[0] >= 2 {
        mg += BISHOP_PAIR_MG;
        eg += BISHOP_PAIR_EG;
    }
    if bishops[1] >= 2 {
        mg -= BISHOP_PAIR_MG;
        eg -= BISHOP_PAIR_EG;
    }

    for file in 0..8 {
        let white_count = pawn_files[0][file];
        let black_count = pawn_files[1][file];
        if white_count > 1 {
            let extra = i32::from(white_count - 1);
            mg -= DOUBLED_PAWN_MG * extra;
            eg -= DOUBLED_PAWN_EG * extra;
        }
        if black_count > 1 {
            let extra = i32::from(black_count - 1);
            mg += DOUBLED_PAWN_MG * extra;
            eg += DOUBLED_PAWN_EG * extra;
        }

        let neighbor_files = |counts: [u8; 8]| {
            let left = file.checked_sub(1).map_or(0, |index| counts[index]);
            let right = counts.get(file + 1).copied().unwrap_or(0);
            left + right
        };
        if white_count > 0 && neighbor_files(pawn_files[0]) == 0 {
            mg -= ISOLATED_PAWN_MG;
            eg -= ISOLATED_PAWN_EG;
        }
        if black_count > 0 && neighbor_files(pawn_files[1]) == 0 {
            mg += ISOLATED_PAWN_MG;
            eg += ISOLATED_PAWN_EG;
        }
    }

    let phase = phase.clamp(0, PHASE_MAX);
    let score = (mg * phase + eg * (PHASE_MAX - phase)) / PHASE_MAX;
    score.clamp(-EVAL_LIMIT, EVAL_LIMIT)
}

/// Static evaluation in centipawns from the side to move's point of view.
///
/// Adds a small tempo bonus for the side to move.
pub fn evaluate(position: &Position) -> i32 {
    let white_perspective = evaluate_white(position);
    let signed = match position.side_to_move() {
        Color::White => white_perspective,
        Color::Black => -white_perspective,
    };
    signed.saturating_add(TEMPO_BONUS)
}

fn color_index(color: Color) -> usize {
    match color {
        Color::White => 0,
        Color::Black => 1,
    }
}

/// Piece-square table index for pieces listed from rank 8 (top) to rank 1.
fn table_index(color: Color, square: Square) -> usize {
    let file = usize::from(square.file());
    let rank = usize::from(square.rank());
    match color {
        Color::White => (7 - rank) * 8 + file,
        Color::Black => rank * 8 + file,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mirror_fen_and_swap_colors(fen: &str) -> String {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        let mut rows: Vec<String> = parts[0]
            .split('/')
            .map(|row| {
                row.chars()
                    .map(|ch| {
                        if ch.is_ascii_uppercase() {
                            ch.to_ascii_lowercase()
                        } else if ch.is_ascii_lowercase() {
                            ch.to_ascii_uppercase()
                        } else {
                            ch
                        }
                    })
                    .collect()
            })
            .collect();
        rows.reverse();
        let side = if parts[1] == "w" { "b" } else { "w" };
        let castling = if parts[2] == "-" {
            "-".to_string()
        } else {
            parts[2]
                .chars()
                .map(|ch| {
                    if ch.is_ascii_uppercase() {
                        ch.to_ascii_lowercase()
                    } else {
                        ch.to_ascii_uppercase()
                    }
                })
                .collect()
        };
        // Mirrored en passant square, if present.
        let en_passant = match parts[3] {
            "-" => "-".to_string(),
            square => {
                let file = square.as_bytes()[0] as char;
                let rank = square.as_bytes()[1] - b'0';
                format!("{file}{}", 9 - rank)
            }
        };
        format!(
            "{} {side} {castling} {en_passant} {} {}",
            rows.join("/"),
            parts[4],
            parts[5]
        )
    }

    #[test]
    fn evaluation_is_colour_symmetric_under_mirroring() {
        let positions = [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4",
            "8/5k2/3p4/1p1Pp2p/pP2Pp1P/P4P1K/8/8 w - - 0 1",
        ];
        for fen in positions {
            let position = Position::from_fen(fen).unwrap();
            let mirrored = Position::from_fen(&mirror_fen_and_swap_colors(fen)).unwrap();
            // White-perspective static terms negate exactly.
            assert_eq!(
                evaluate_white(&position),
                -evaluate_white(&mirrored),
                "white perspective must negate for {fen}"
            );
            // Side-to-move evaluation adds the same tempo bonus on both sides.
            assert_eq!(
                evaluate(&position),
                evaluate(&mirrored),
                "side-to-move evaluation must match for {fen}"
            );
        }
    }

    #[test]
    fn material_monotonicity_and_extra_piece_scoring() {
        let bare_kings = Position::from_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap();
        let white_queen = Position::from_fen("4k3/8/8/8/8/8/8/3QK3 w - - 0 1").unwrap();
        let black_queen = Position::from_fen("3qk3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap();
        assert!(evaluate_white(&white_queen) > evaluate_white(&bare_kings));
        assert!(evaluate_white(&bare_kings) > evaluate_white(&black_queen));

        let pawn = Position::from_fen("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1").unwrap();
        let rook = Position::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 0 1").unwrap();
        let two_bishops = Position::from_fen("4k3/8/8/8/8/8/8/2BBK3 w - - 0 1").unwrap();
        let knight_only = Position::from_fen("4k3/8/8/8/8/8/8/2BNK3 w - - 0 1").unwrap();
        assert!(evaluate_white(&rook) > evaluate_white(&pawn));
        assert!(evaluate_white(&two_bishops) > evaluate_white(&knight_only));
    }

    #[test]
    fn side_to_move_bonus_is_consistent() {
        let white = Position::from_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap();
        let black = Position::from_fen("4k3/8/8/8/8/8/8/4K3 b - - 0 1").unwrap();
        assert_eq!(evaluate(&white), TEMPO_BONUS);
        assert_eq!(evaluate(&black), TEMPO_BONUS);
    }
}
