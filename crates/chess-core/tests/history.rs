//! Integration tests for live history, draw rules, takebacks and review.

use std::collections::HashMap;

use caw_and_check_core::game::{
    DrawClaim, DrawClaimError, DrawReason, Game, GameError, GameStatus,
};
use caw_and_check_core::pieces::{Color, PieceKind};
use caw_and_check_core::position::{Position, Square};
use caw_and_check_core::review::ReviewCursor;

fn sq(name: &str) -> Square {
    Square::from_name(name).unwrap_or_else(|| panic!("invalid square name {name}"))
}

fn play(game: &mut Game, from: &str, to: &str) {
    let candidates = game.moves_to(sq(from), sq(to));
    assert_eq!(
        candidates.len(),
        1,
        "expected one live move {from}-{to}, got {candidates:?} in {}",
        game.position().fen()
    );
    game.play(candidates[0]).expect("test move should be legal");
}

fn play_sequence(game: &mut Game, moves: &[(&str, &str)]) {
    for &(from, to) in moves {
        play(game, from, to);
    }
}

fn knight_cycle(game: &mut Game) {
    play_sequence(
        game,
        &[("g1", "f3"), ("g8", "f6"), ("f3", "g1"), ("f6", "g8")],
    );
}

#[test]
fn position_equality_and_hashing_follow_fide_repetition_rules() {
    let mut counters = HashMap::new();
    let first = Position::from_fen("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1").unwrap();
    let later = Position::from_fen("4k3/8/8/8/8/8/4P3/4K3 w - - 17 42").unwrap();
    counters.insert(first, 1);
    counters.insert(later, 2);
    assert_eq!(
        counters.len(),
        1,
        "move counters must not distinguish positions"
    );

    let mut ep = HashMap::new();
    let no_ep = Position::from_fen("4k3/8/8/8/3pP3/8/8/4K3 b - - 0 1").unwrap();
    let legal_ep = Position::from_fen("4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1").unwrap();
    assert_ne!(no_ep, legal_ep);
    ep.insert(no_ep, 1);
    ep.insert(legal_ep, 2);
    assert_eq!(ep.len(), 2, "legal en passant must distinguish positions");

    let mut castling = HashMap::new();
    let rights = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
    let no_rights = Position::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w - - 0 1").unwrap();
    assert_ne!(rights, no_rights);
    castling.insert(rights, 1);
    castling.insert(no_rights, 2);
    assert_eq!(
        castling.len(),
        2,
        "castling rights must distinguish positions"
    );
}

#[test]
fn game_records_san_snapshots_and_matches_live_position() {
    let mut game = Game::new();
    assert_eq!(game.ply_count(), 0);
    assert!(!game.is_unrated_practice());
    assert_eq!(game.initial_position(), game.position());
    assert_eq!(game.position_at(0), Some(game.initial_position()));
    assert!(game.record_at(0).is_none());
    assert_eq!(
        game.status_at(0),
        Some(GameStatus::Ongoing { check: false })
    );

    play_sequence(
        &mut game,
        &[
            ("e2", "e4"),
            ("e7", "e5"),
            ("g1", "f3"),
            ("b8", "c6"),
            ("f1", "b5"),
            ("a7", "a6"),
        ],
    );

    let sans: Vec<&str> = game.records().iter().map(|record| record.san()).collect();
    assert_eq!(sans, ["e4", "e5", "Nf3", "Nc6", "Bb5", "a6"]);
    assert_eq!(game.ply_count(), 6);
    assert_eq!(game.records()[0].side(), Color::White);
    assert_eq!(game.records()[1].side(), Color::Black);
    assert_eq!(game.status(), GameStatus::Ongoing { check: false });
    assert_eq!(game.status_at(6), Some(game.status()));
    assert!(game.claimable_draws().is_empty());
    assert!(!game.is_unrated_practice());

    for ply in 0..=game.ply_count() {
        assert!(
            game.position_at(ply).is_some(),
            "missing snapshot at ply {ply}"
        );
    }
    assert_eq!(
        game.position_at(1).unwrap().fen(),
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
    );
    assert_eq!(game.position_at(6), Some(game.position()));
    assert_eq!(game.position_at(7), None);
    assert_eq!(game.status_at(7), None);
    assert_eq!(game.record_at(1).unwrap().san(), "e4");
    assert_eq!(game.record_at(6).unwrap().san(), "a6");

    for (index, record) in game.records().iter().enumerate() {
        assert_eq!(
            record.position(),
            game.position_at(index + 1).unwrap(),
            "record snapshot mismatch at ply {}",
            index + 1
        );
    }
}

#[test]
fn review_cursor_navigates_clamped_history_without_mutating_live_game() {
    let mut game = Game::new();
    play_sequence(
        &mut game,
        &[
            ("e2", "e4"),
            ("e7", "e5"),
            ("g1", "f3"),
            ("b8", "c6"),
            ("f1", "b5"),
            ("a7", "a6"),
        ],
    );

    let live_position = game.position().clone();
    let live_fen = live_position.fen();
    let live_status = game.status();
    let live_records: Vec<String> = game
        .records()
        .iter()
        .map(|record| record.san().to_owned())
        .collect();

    let mut cursor = ReviewCursor::at_live(&game);
    assert_eq!(cursor.ply(), 6);
    assert!(cursor.is_live(&game));
    assert_eq!(cursor.position(&game), &live_position);
    assert_eq!(cursor.status(&game), live_status);
    assert_eq!(cursor.record(&game).unwrap().san(), "a6");

    cursor = cursor.previous();
    assert_eq!(cursor.ply(), 5);
    assert!(!cursor.is_live(&game));
    assert_eq!(cursor.record(&game).unwrap().san(), "Bb5");
    assert_eq!(cursor.position(&game), game.position_at(5).unwrap());

    cursor = cursor.first();
    assert_eq!(cursor.ply(), 0);
    assert!(!cursor.is_live(&game));
    assert_eq!(cursor.position(&game), game.initial_position());
    assert!(cursor.record(&game).is_none());
    assert_eq!(cursor.status(&game), GameStatus::Ongoing { check: false });

    assert_eq!(cursor.previous().ply(), 0);
    cursor = cursor.next(&game);
    assert_eq!(cursor.ply(), 1);
    assert_eq!(cursor.record(&game).unwrap().san(), "e4");
    assert_eq!(cursor.position(&game), game.position_at(1).unwrap());

    cursor = cursor.latest(&game);
    assert_eq!(cursor.ply(), 6);
    assert!(cursor.is_live(&game));
    assert_eq!(cursor.position(&game), &live_position);

    let clamped = ReviewCursor::at(999);
    assert_eq!(clamped.clamped_ply(&game), 6);
    assert!(clamped.is_live(&game));
    assert_eq!(clamped.position(&game), &live_position);

    let empty = Game::new();
    let empty_cursor = ReviewCursor::at_live(&empty);
    assert_eq!(empty_cursor.ply(), 0);
    assert!(empty_cursor.is_live(&empty));
    assert_eq!(empty_cursor.first().ply(), 0);
    assert_eq!(empty_cursor.latest(&empty).ply(), 0);

    assert_eq!(game.position(), &live_position);
    assert_eq!(game.position().fen(), live_fen);
    assert_eq!(game.status(), live_status);
    assert_eq!(game.ply_count(), 6);
    assert_eq!(
        game.records()
            .iter()
            .map(|record| record.san().to_owned())
            .collect::<Vec<_>>(),
        live_records
    );
    assert!(!game.is_unrated_practice());
}

#[test]
fn takeback_truncates_history_restores_position_and_marks_unrated_practice() {
    let mut game = Game::new();
    play_sequence(
        &mut game,
        &[
            ("e2", "e4"),
            ("e7", "e5"),
            ("g1", "f3"),
            ("b8", "c6"),
            ("f1", "b5"),
            ("a7", "a6"),
        ],
    );

    let removed = game.take_back().expect("one move should be taken back");
    assert_eq!(removed.san(), "a6");
    assert_eq!(game.ply_count(), 5);
    assert_eq!(game.records().last().unwrap().san(), "Bb5");
    assert_eq!(game.position(), game.position_at(5).unwrap());
    assert_eq!(game.position_at(6), None);
    assert_eq!(game.side_to_move(), Color::Black);
    assert_eq!(game.status(), GameStatus::Ongoing { check: false });
    assert!(game.is_unrated_practice());
    assert!(game.moves_to(sq("a7"), sq("a6")).len() == 1);

    play(&mut game, "a7", "a6");
    assert_eq!(game.ply_count(), 6);
    assert_eq!(game.records().last().unwrap().san(), "a6");
    assert!(game.is_unrated_practice());

    while game.take_back().is_some() {}
    assert_eq!(game.ply_count(), 0);
    assert_eq!(game.position(), game.initial_position());
    assert_eq!(game.status(), GameStatus::Ongoing { check: false });
    assert!(game.is_unrated_practice());
    assert!(game.take_back().is_none());
}

#[test]
fn takeback_from_checkmate_restores_a_playable_position() {
    let mut game = Game::new();
    play_sequence(&mut game, &[("f2", "f3"), ("e7", "e5"), ("g2", "g4")]);
    let mating_move = game.moves_to(sq("d8"), sq("h4"))[0];
    game.play(mating_move).unwrap();

    assert_eq!(
        game.status(),
        GameStatus::Checkmate {
            winner: Color::Black
        }
    );
    assert_eq!(game.records().last().unwrap().san(), "Qh4#");
    assert_eq!(game.play(mating_move).unwrap_err(), GameError::GameOver);
    assert!(game.claimable_draws().is_empty());

    let removed = game
        .take_back()
        .expect("checkmating move can be taken back");
    assert_eq!(removed.san(), "Qh4#");
    assert_eq!(game.status(), GameStatus::Ongoing { check: false });
    assert_eq!(game.side_to_move(), Color::Black);
    assert!(game.is_unrated_practice());
    assert_eq!(game.moves_to(sq("d8"), sq("h4")).len(), 1);

    play(&mut game, "d8", "h4");
    assert_eq!(
        game.status(),
        GameStatus::Checkmate {
            winner: Color::Black
        }
    );
}

#[test]
fn stale_move_is_rejected_without_mutating_history() {
    let mut game = Game::new();
    let e4 = game.moves_to(sq("e2"), sq("e4"))[0];
    game.play(e4).unwrap();

    assert_eq!(game.play(e4).unwrap_err(), GameError::IllegalMove);
    assert_eq!(game.ply_count(), 1);
    assert_eq!(game.records()[0].san(), "e4");
    assert!(game.position_at(2).is_none());
}

#[test]
fn threefold_repetition_is_claimable_and_takeback_restores_counts() {
    let mut game = Game::new();

    knight_cycle(&mut game);
    assert_eq!(game.status(), GameStatus::Ongoing { check: false });
    assert!(game.claimable_draws().is_empty());

    knight_cycle(&mut game);
    assert_eq!(game.status(), GameStatus::Ongoing { check: false });
    assert_eq!(game.claimable_draws(), vec![DrawClaim::ThreefoldRepetition]);

    game.claim_draw(DrawClaim::ThreefoldRepetition).unwrap();
    assert_eq!(
        game.status(),
        GameStatus::Draw(DrawReason::ThreefoldRepetition)
    );
    assert_eq!(game.status_at(8), Some(game.status()));
    assert!(game.claimable_draws().is_empty());
    let some_move = game.legal_moves()[0];
    assert_eq!(game.play(some_move).unwrap_err(), GameError::GameOver);

    let removed = game
        .take_back()
        .expect("move before draw claim can be taken back");
    assert_eq!(removed.san(), "Ng8");
    assert_eq!(game.status(), GameStatus::Ongoing { check: false });
    assert_eq!(game.status_at(7), Some(game.status()));
    assert!(game.is_unrated_practice());
    assert!(game.claimable_draws().is_empty());

    play(&mut game, "f6", "g8");
    assert_eq!(game.claimable_draws(), vec![DrawClaim::ThreefoldRepetition]);
}

#[test]
fn fivefold_repetition_is_an_automatic_draw() {
    let mut game = Game::new();

    knight_cycle(&mut game);
    knight_cycle(&mut game);
    knight_cycle(&mut game);
    assert_eq!(game.ply_count(), 12);
    assert_eq!(game.status(), GameStatus::Ongoing { check: false });
    assert_eq!(game.claimable_draws(), vec![DrawClaim::ThreefoldRepetition]);

    knight_cycle(&mut game);
    assert_eq!(game.ply_count(), 16);
    assert_eq!(
        game.status(),
        GameStatus::Draw(DrawReason::FivefoldRepetition)
    );
    assert_eq!(game.claimable_draws(), vec![]);
}

#[test]
fn fifty_move_rule_is_claimable_and_seventy_five_move_rule_is_automatic() {
    let mut claimable = Game::from_fen("4k3/8/8/8/8/8/R7/4K3 w - - 99 60").unwrap();
    assert_eq!(claimable.status(), GameStatus::Ongoing { check: false });
    play(&mut claimable, "a2", "a3");
    assert_eq!(claimable.position().halfmove_clock(), 100);
    assert_eq!(claimable.claimable_draws(), vec![DrawClaim::FiftyMoveRule]);
    claimable.claim_draw(DrawClaim::FiftyMoveRule).unwrap();
    assert_eq!(
        claimable.status(),
        GameStatus::Draw(DrawReason::FiftyMoveRule)
    );
    assert!(claimable.claimable_draws().is_empty());

    let mut automatic = Game::from_fen("4k3/8/8/8/8/8/R7/4K3 w - - 149 90").unwrap();
    play(&mut automatic, "a2", "a3");
    assert_eq!(automatic.position().halfmove_clock(), 150);
    assert_eq!(
        automatic.status(),
        GameStatus::Draw(DrawReason::SeventyFiveMoveRule)
    );
    assert!(automatic.claimable_draws().is_empty());

    let mut pawn_move = Game::from_fen("4k3/8/8/8/8/P7/8/4K3 w - - 99 60").unwrap();
    play(&mut pawn_move, "a3", "a4");
    assert_eq!(pawn_move.position().halfmove_clock(), 0);
    assert_eq!(pawn_move.status(), GameStatus::Ongoing { check: false });
    assert!(pawn_move.claimable_draws().is_empty());
}

#[test]
fn checkmate_takes_precedence_over_the_seventy_five_move_draw() {
    let mut game = Game::from_fen("6k1/5ppp/8/8/4K3/8/8/3Q4 w - - 149 90").unwrap();
    play(&mut game, "d1", "d8");

    assert_eq!(game.position().halfmove_clock(), 150);
    assert_eq!(game.records().last().unwrap().san(), "Qd8#");
    assert_eq!(
        game.status(),
        GameStatus::Checkmate {
            winner: Color::White
        }
    );
    assert_eq!(game.status_at(1), Some(game.status()));
    assert!(game.claimable_draws().is_empty());
}

#[test]
fn insufficient_material_from_fen_ends_the_game_immediately() {
    let mut game = Game::from_fen("8/8/8/4k3/8/8/2K5/8 w - - 0 1").unwrap();
    assert_eq!(
        game.status(),
        GameStatus::Draw(DrawReason::InsufficientMaterial)
    );
    assert_eq!(game.ply_count(), 0);
    assert!(game.claimable_draws().is_empty());
    assert_eq!(
        game.claim_draw(DrawClaim::ThreefoldRepetition),
        Err(DrawClaimError::NotAvailable)
    );
    assert!(game.take_back().is_none());

    let some_move = game.legal_moves()[0];
    assert_eq!(game.play(some_move).unwrap_err(), GameError::GameOver);
    assert_eq!(game.ply_count(), 0);
}

#[test]
fn unavailable_draw_claims_are_rejected() {
    let mut game = Game::new();
    assert_eq!(
        game.claim_draw(DrawClaim::ThreefoldRepetition),
        Err(DrawClaimError::NotAvailable)
    );
    assert_eq!(
        game.claim_draw(DrawClaim::FiftyMoveRule),
        Err(DrawClaimError::NotAvailable)
    );
    assert_eq!(game.status(), GameStatus::Ongoing { check: false });
}

#[test]
fn promotions_can_be_recorded_in_history() {
    let mut game = Game::from_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1").unwrap();
    let promotion = game
        .moves_to(sq("a7"), sq("a8"))
        .into_iter()
        .find(|candidate| candidate.promotion() == Some(PieceKind::Knight))
        .expect("knight promotion should be legal");
    game.play(promotion).unwrap();

    assert_eq!(game.records().last().unwrap().san(), "a8=N");
    assert_eq!(
        game.records().last().unwrap().mv().promotion(),
        Some(PieceKind::Knight)
    );
    assert_eq!(
        game.position().piece_at(sq("a8")),
        Some(caw_and_check_core::pieces::Piece::new(
            Color::White,
            PieceKind::Knight
        ))
    );
    assert_eq!(game.take_back().unwrap().san(), "a8=N");
    assert!(
        game.moves_to(sq("a7"), sq("a8"))
            .iter()
            .any(|candidate| candidate.promotion() == Some(PieceKind::Knight))
    );
}
