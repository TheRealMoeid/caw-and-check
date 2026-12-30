//! Integration tests for standard chess rules, notation and position outcomes.

use caw_and_check_core::pieces::{Color, PROMOTION_CHOICES, PieceKind};
use caw_and_check_core::position::{Move, Position, PositionError, PositionStatus, Square};

fn sq(name: &str) -> Square {
    Square::from_name(name).unwrap_or_else(|| panic!("invalid square name {name}"))
}

fn position(fen: &str) -> Position {
    Position::from_fen(fen).unwrap_or_else(|error| panic!("bad test FEN {fen}: {error}"))
}

fn pick_move(position: &Position, from: &str, to: &str, promotion: Option<PieceKind>) -> Move {
    let candidates = position.moves_to(sq(from), sq(to));
    if let Some(kind) = promotion {
        candidates
            .into_iter()
            .find(|candidate| candidate.promotion() == Some(kind))
            .unwrap_or_else(|| {
                panic!(
                    "no {kind:?} promotion from {from} to {to} in {}",
                    position.fen()
                )
            })
    } else {
        assert_eq!(
            candidates.len(),
            1,
            "expected one move from {from} to {to} in {}, got {candidates:?}",
            position.fen()
        );
        candidates[0]
    }
}

fn play(
    position: &Position,
    from: &str,
    to: &str,
    promotion: Option<PieceKind>,
) -> (Position, Move, String) {
    let mv = pick_move(position, from, to, promotion);
    let san = position.san(mv).expect("selected move should have SAN");
    let next = position.play(mv).expect("selected move should be legal");
    (next, mv, san)
}

fn perft(position: &Position, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    position
        .legal_moves()
        .into_iter()
        .map(|mv| {
            let next = position
                .play(mv)
                .expect("generated move should be playable");
            perft(&next, depth - 1)
        })
        .sum()
}

#[test]
fn standard_perft_positions_match_known_counts() {
    let cases = [
        (
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            &[(1, 20), (2, 400), (3, 8_902)][..],
        ),
        (
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            &[(1, 48), (2, 2_039)][..],
        ),
        (
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            &[(1, 14), (2, 191), (3, 2_812)][..],
        ),
        (
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
            &[(1, 6), (2, 264), (3, 9_467)][..],
        ),
        (
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            &[(1, 44), (2, 1_486)][..],
        ),
    ];

    for (fen, expected) in cases {
        let pos = position(fen);
        assert_eq!(
            pos.legal_moves().len() as u64,
            expected[0].1,
            "depth 1 for {fen}"
        );
        for &(depth, nodes) in expected {
            assert_eq!(perft(&pos, depth), nodes, "perft({depth}) for {fen}");
        }
    }
}

#[test]
fn kingside_and_queenside_castling_move_both_pieces() {
    let start = position("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");

    let (white_king_side, castle, san) = play(&start, "e1", "g1", None);
    assert!(castle.is_castle());
    assert_eq!(san, "O-O");
    assert_eq!(
        white_king_side.piece_at(sq("g1")),
        Some(caw_and_check_core::pieces::Piece::new(
            Color::White,
            PieceKind::King
        ))
    );
    assert_eq!(
        white_king_side.piece_at(sq("f1")),
        Some(caw_and_check_core::pieces::Piece::new(
            Color::White,
            PieceKind::Rook
        ))
    );
    assert_eq!(white_king_side.piece_at(sq("e1")), None);
    assert_eq!(white_king_side.piece_at(sq("h1")), None);

    let (white_queen_side, castle, san) = play(&start, "e1", "c1", None);
    assert!(castle.is_castle());
    assert_eq!(san, "O-O-O");
    assert_eq!(
        white_queen_side.piece_at(sq("c1")),
        Some(caw_and_check_core::pieces::Piece::new(
            Color::White,
            PieceKind::King
        ))
    );
    assert_eq!(
        white_queen_side.piece_at(sq("d1")),
        Some(caw_and_check_core::pieces::Piece::new(
            Color::White,
            PieceKind::Rook
        ))
    );

    let black_start = position("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1");

    let (black_king_side, castle, san) = play(&black_start, "e8", "g8", None);
    assert!(castle.is_castle());
    assert_eq!(san, "O-O");
    assert_eq!(
        black_king_side.piece_at(sq("g8")),
        Some(caw_and_check_core::pieces::Piece::new(
            Color::Black,
            PieceKind::King
        ))
    );
    assert_eq!(
        black_king_side.piece_at(sq("f8")),
        Some(caw_and_check_core::pieces::Piece::new(
            Color::Black,
            PieceKind::Rook
        ))
    );

    let (black_queen_side, castle, san) = play(&black_start, "e8", "c8", None);
    assert!(castle.is_castle());
    assert_eq!(san, "O-O-O");
    assert_eq!(
        black_queen_side.piece_at(sq("c8")),
        Some(caw_and_check_core::pieces::Piece::new(
            Color::Black,
            PieceKind::King
        ))
    );
    assert_eq!(
        black_queen_side.piece_at(sq("d8")),
        Some(caw_and_check_core::pieces::Piece::new(
            Color::Black,
            PieceKind::Rook
        ))
    );
}

#[test]
fn castling_is_illegal_while_in_check_through_check_or_when_blocked() {
    let in_check = position("r3k2r/8/8/8/8/8/4r3/R3K2R w KQkq - 0 1");
    assert!(in_check.is_check());
    assert!(in_check.moves_to(sq("e1"), sq("g1")).is_empty());
    assert!(in_check.moves_to(sq("e1"), sq("c1")).is_empty());

    let through_check = position("r3k2r/8/8/8/8/5r2/8/R3K2R w KQkq - 0 1");
    assert!(!through_check.is_check());
    assert!(through_check.moves_to(sq("e1"), sq("g1")).is_empty());
    assert!(!through_check.moves_to(sq("e1"), sq("c1")).is_empty());

    let blocked = position("r3k2r/8/8/8/8/8/8/R2QK1NR w KQkq - 0 1");
    assert!(blocked.moves_to(sq("e1"), sq("g1")).is_empty());
    assert!(blocked.moves_to(sq("e1"), sq("c1")).is_empty());
}

#[test]
fn moving_king_or_rook_permanently_removes_castling_rights() {
    let start = position("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");

    let (after_king, _, _) = play(&start, "e1", "f1", None);
    let (after_black, _, _) = play(&after_king, "e8", "f8", None);
    let (king_back, _, _) = play(&after_black, "f1", "e1", None);
    let (black_back, _, _) = play(&king_back, "f8", "e8", None);
    assert!(black_back.moves_to(sq("e1"), sq("g1")).is_empty());
    assert!(black_back.moves_to(sq("e1"), sq("c1")).is_empty());
    assert!(black_back.moves_to(sq("e8"), sq("g8")).is_empty());
    assert!(black_back.moves_to(sq("e8"), sq("c8")).is_empty());

    let (rook_moved, _, _) = play(&start, "h1", "h2", None);
    let (black_wait, _, _) = play(&rook_moved, "h8", "h7", None);
    let (rook_back, _, _) = play(&black_wait, "h2", "h1", None);
    let (black_rook_back, _, _) = play(&rook_back, "h7", "h8", None);
    assert!(black_rook_back.moves_to(sq("e1"), sq("g1")).is_empty());
    assert!(!black_rook_back.moves_to(sq("e1"), sq("c1")).is_empty());
    assert!(black_rook_back.moves_to(sq("e8"), sq("g8")).is_empty());
}

#[test]
fn en_passant_captures_the_passed_pawn_and_expires_after_any_other_move() {
    let start = position("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1");
    let (after_ep, mv, san) = play(&start, "e5", "d6", None);

    assert!(mv.is_en_passant());
    assert!(mv.is_capture());
    assert_eq!(san, "exd6");
    assert_eq!(after_ep.piece_at(sq("e5")), None);
    assert_eq!(after_ep.piece_at(sq("d5")), None);
    assert_eq!(
        after_ep.piece_at(sq("d6")),
        Some(caw_and_check_core::pieces::Piece::new(
            Color::White,
            PieceKind::Pawn
        ))
    );

    let (waiting, _, _) = play(&start, "e1", "f1", None);
    assert!(
        waiting
            .legal_moves()
            .iter()
            .all(|candidate| !candidate.is_en_passant())
    );
    assert!(waiting.fen().contains(" - "));
}

#[test]
fn en_passant_that_exposes_the_king_is_illegal() {
    let pinned = position("8/8/8/8/k2pP2Q/8/8/4K3 b - e3 0 1");
    assert!(pinned.moves_to(sq("d4"), sq("e3")).is_empty());
}

#[test]
fn promotion_offers_only_queen_rook_bishop_and_knight() {
    let start = position("4k3/P7/8/8/8/8/8/4K3 w - - 0 1");
    let candidates = start.moves_to(sq("a7"), sq("a8"));
    let kinds: Vec<PieceKind> = candidates
        .iter()
        .filter_map(|candidate| candidate.promotion())
        .collect();

    assert_eq!(candidates.len(), 4);
    assert_eq!(kinds.len(), 4);
    for kind in PROMOTION_CHOICES {
        assert!(kinds.contains(&kind), "missing {kind:?} promotion");
    }
    assert!(!kinds.contains(&PieceKind::King));
    assert!(!kinds.contains(&PieceKind::Pawn));
    assert!(candidates.iter().all(|candidate| candidate.is_promotion()));

    let expected_san = [
        (PieceKind::Queen, "a8=Q+"),
        (PieceKind::Rook, "a8=R+"),
        (PieceKind::Bishop, "a8=B"),
        (PieceKind::Knight, "a8=N"),
    ];
    for (kind, san) in expected_san {
        let mv = pick_move(&start, "a7", "a8", Some(kind));
        let next = start.play(mv).unwrap();
        assert_eq!(start.san(mv).as_deref(), Some(san));
        assert_eq!(
            next.piece_at(sq("a8")),
            Some(caw_and_check_core::pieces::Piece::new(Color::White, kind))
        );
        assert_eq!(next.piece_at(sq("a7")), None);
    }
}

#[test]
fn promotion_capture_produces_capture_notation() {
    let start = position("1r2k3/P7/8/8/8/8/8/4K3 w - - 0 1");
    let mv = pick_move(&start, "a7", "b8", Some(PieceKind::Knight));
    assert!(mv.is_capture());
    assert_eq!(start.san(mv).as_deref(), Some("axb8=N"));
    let next = start.play(mv).unwrap();
    assert_eq!(
        next.piece_at(sq("b8")),
        Some(caw_and_check_core::pieces::Piece::new(
            Color::White,
            PieceKind::Knight
        ))
    );
}

#[test]
fn check_checkmate_and_stalemate_are_detected() {
    let check = position("4k3/8/8/8/8/8/4R3/4K3 b - - 0 1");
    assert!(check.is_check());
    assert_eq!(check.status(), PositionStatus::Ongoing { check: true });

    let start = Position::start();
    let (p1, _, s1) = play(&start, "f2", "f3", None);
    let (p2, _, s2) = play(&p1, "e7", "e5", None);
    let (p3, _, s3) = play(&p2, "g2", "g4", None);
    let (mate, _, s4) = play(&p3, "d8", "h4", None);
    assert_eq!(
        [s1.as_str(), s2.as_str(), s3.as_str(), s4.as_str()],
        ["f3", "e5", "g4", "Qh4#"]
    );
    assert_eq!(
        mate.status(),
        PositionStatus::Checkmate {
            winner: Color::Black
        }
    );
    assert!(mate.legal_moves().is_empty());

    let stalemate = position("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
    assert!(!stalemate.is_check());
    assert!(stalemate.legal_moves().is_empty());
    assert_eq!(stalemate.status(), PositionStatus::Stalemate);
}

#[test]
fn insufficient_material_is_reported_for_bare_kings_and_single_minor_pieces() {
    for fen in [
        "8/8/8/4k3/8/8/2K5/8 w - - 0 1",
        "8/8/8/4k3/8/8/2KB4/8 w - - 0 1",
        "8/8/8/4k3/8/8/2KN4/8 w - - 0 1",
    ] {
        assert_eq!(
            position(fen).status(),
            PositionStatus::InsufficientMaterial,
            "{fen}"
        );
    }

    assert_eq!(
        Position::start().status(),
        PositionStatus::Ongoing { check: false }
    );
}

#[test]
fn san_disambiguates_pieces_and_marks_captures() {
    let knights = position("4k3/8/8/8/8/5N2/8/1N2K3 w - - 0 1");
    let from_b1 = pick_move(&knights, "b1", "d2", None);
    let from_f3 = pick_move(&knights, "f3", "d2", None);
    assert_eq!(knights.san(from_b1).as_deref(), Some("Nbd2"));
    assert_eq!(knights.san(from_f3).as_deref(), Some("Nfd2"));

    let capture = position("4k3/8/8/3p4/4P3/8/8/4K3 w - - 0 1");
    let mv = pick_move(&capture, "e4", "d5", None);
    assert_eq!(capture.san(mv).as_deref(), Some("exd5"));
}

#[test]
fn fen_round_trips_and_uses_standard_en_passant_notation() {
    let start = Position::start();
    assert_eq!(
        start.fen(),
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
    );

    let (after_e4, _, _) = play(&start, "e2", "e4", None);
    assert_eq!(
        after_e4.fen(),
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
    );
    assert_eq!(
        Position::from_fen(&after_e4.fen()).unwrap().fen(),
        after_e4.fen()
    );

    let fen = "r3k2r/pppq1ppp/2npbn2/4p3/4P3/2NPBN2/PPPQ1PPP/R3K2R w KQkq - 3 9";
    assert_eq!(position(fen).fen(), fen);

    assert!(matches!(
        Position::from_fen("not a fen"),
        Err(PositionError { .. })
    ));
    assert!(Position::from_fen("8/8/8/8/8/8/8/8 w - - 0 1").is_err());
}
