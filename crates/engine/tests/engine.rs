use std::cell::Cell;

use caw_and_check_core::pieces::PieceKind;
use caw_and_check_core::position::{Position, Square};
use caw_and_check_engine::{BASELINE_PROFILE_ID, CancelFlag, Clock, Engine, NeverCancel};
use caw_and_check_engine_protocol::{
    EngineErrorCode, MAX_SEARCH_DEPTH, MoveChoice, PROTOCOL_VERSION, ProfileId, PromotionPiece,
    Score, SearchLimits, SearchOutcome, SearchRequest, SearchResult, SearchStopReason,
};

struct StepClock {
    now: Cell<u64>,
    step: u64,
}

impl StepClock {
    fn new(step: u64) -> Self {
        Self {
            now: Cell::new(0),
            step,
        }
    }
}

impl Clock for StepClock {
    fn now_ms(&self) -> u64 {
        let value = self.now.get();
        self.now.set(value.saturating_add(self.step));
        value
    }
}

struct CancelAfter {
    polls: Cell<u32>,
    threshold: u32,
}

impl CancelAfter {
    fn new(threshold: u32) -> Self {
        Self {
            polls: Cell::new(0),
            threshold,
        }
    }
}

impl caw_and_check_engine::CancellationToken for CancelAfter {
    fn is_cancelled(&self) -> bool {
        let polls = self.polls.get();
        self.polls.set(polls.saturating_add(1));
        polls >= self.threshold
    }
}

fn profile_id() -> ProfileId {
    ProfileId::new(BASELINE_PROFILE_ID).unwrap()
}

fn limits(depth: u8) -> SearchLimits {
    SearchLimits::new(Some(depth), Some(5_000_000), Some(60_000), Some(120_000))
}

fn request_for_fen(fen: &str, limits: SearchLimits) -> SearchRequest {
    let position = Position::from_fen(fen).unwrap();
    SearchRequest::new(
        1,
        1,
        7,
        0,
        fen,
        vec![position.position_key()],
        profile_id(),
        limits,
        None,
    )
}

fn request_with_history(fen: &str, history_keys: Vec<u64>, limits: SearchLimits) -> SearchRequest {
    let ply = u32::try_from(history_keys.len().saturating_sub(1)).expect("fixture ply fits u32");
    SearchRequest::new(1, 1, 7, ply, fen, history_keys, profile_id(), limits, None)
}

fn play_line(fen: &str, moves: &[(&str, &str)]) -> (Position, Vec<u64>) {
    let mut position = Position::from_fen(fen).expect("fixture FEN parses");
    let mut history = vec![position.position_key()];
    for &(from, to) in moves {
        let from = Square::from_name(from).expect("fixture from square");
        let to = Square::from_name(to).expect("fixture to square");
        let mv = position
            .legal_moves()
            .into_iter()
            .find(|mv| mv.from() == from && mv.to() == to)
            .unwrap_or_else(|| panic!("fixture move {from}{to} is illegal in {}", position.fen()));
        position = position.play(mv).expect("fixture move is legal");
        history.push(position.position_key());
    }
    (position, history)
}

const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const KNIGHT_CYCLE: [(&str, &str); 4] = [("g1", "f3"), ("g8", "f6"), ("f3", "g1"), ("f6", "g8")];
const EIGHT_PLY_CYCLE: [(&str, &str); 8] = [
    ("g1", "f3"),
    ("g8", "f6"),
    ("b1", "c3"),
    ("b8", "c6"),
    ("f3", "g1"),
    ("f6", "g8"),
    ("c3", "b1"),
    ("c6", "b8"),
];

fn repeated_cycles(cycle: &[(&str, &str)], count: usize) -> (Position, Vec<u64>) {
    let mut moves = Vec::with_capacity(cycle.len() * count);
    for _ in 0..count {
        moves.extend_from_slice(cycle);
    }
    play_line(START_FEN, &moves)
}

fn run_search(engine: &mut Engine, request: &SearchRequest) -> SearchResult {
    let clock = StepClock::new(0);
    let response = engine.search(request, &clock, &NeverCancel);
    assert_eq!(response.protocol_version, PROTOCOL_VERSION);
    assert_eq!(response.request_id, request.request_id);
    assert_eq!(response.generation, request.generation);
    assert_eq!(response.game_id, request.game_id);
    assert_eq!(response.ply, request.ply);
    match response.outcome {
        SearchOutcome::Search { result } => result,
        SearchOutcome::Error { error } => panic!("unexpected engine error: {error:?}"),
    }
}

fn run_fen(fen: &str, search_limits: SearchLimits) -> SearchResult {
    let mut engine = Engine::new();
    let request = request_for_fen(fen, search_limits);
    run_search(&mut engine, &request)
}

fn move_choice_matches(position: &Position, mv: MoveChoice, choice: MoveChoice) -> bool {
    let want_from = Square::from_name(&mv.from).unwrap();
    let want_to = Square::from_name(&mv.to).unwrap();
    let promotion = mv.promotion.map(|promotion| match promotion {
        PromotionPiece::Queen => PieceKind::Queen,
        PromotionPiece::Rook => PieceKind::Rook,
        PromotionPiece::Bishop => PieceKind::Bishop,
        PromotionPiece::Knight => PieceKind::Knight,
    });
    position.legal_moves().iter().any(|legal| {
        legal.from() == want_from && legal.to() == want_to && legal.promotion() == promotion
    }) && mv.from == choice.from
}

fn assert_legal_choice(fen: &str, choice: &MoveChoice) {
    let position = Position::from_fen(fen).unwrap();
    let from = Square::from_name(&choice.from)
        .unwrap_or_else(|| panic!("bad from square {:?}", choice.from));
    let to =
        Square::from_name(&choice.to).unwrap_or_else(|| panic!("bad to square {:?}", choice.to));
    let promotion = choice.promotion.map(|promotion| match promotion {
        PromotionPiece::Queen => PieceKind::Queen,
        PromotionPiece::Rook => PieceKind::Rook,
        PromotionPiece::Bishop => PieceKind::Bishop,
        PromotionPiece::Knight => PieceKind::Knight,
    });
    let legal = position
        .legal_moves()
        .iter()
        .any(|mv| mv.from() == from && mv.to() == to && mv.promotion() == promotion);
    assert!(legal, "{choice:?} is not legal in {}", position.fen());
}

fn assert_free_queen_choice_legal(choice: &MoveChoice) {
    let fen = "4k3/8/8/3q4/8/8/8/3RK3 w - - 0 1";
    assert_legal_choice(fen, choice);
    let _ = move_choice_matches;
}

#[test]
fn finds_mate_in_one() {
    let result = run_fen(
        "r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4",
        limits(2),
    );
    assert_eq!(result.stop_reason, SearchStopReason::Completed);
    let best = result.best_move.expect("mate-in-one move");
    assert_eq!((best.from.as_str(), best.to.as_str()), ("h5", "f7"));
    assert!(best.promotion.is_none());
    assert_eq!(result.score, Some(Score::Mate { moves: 1 }));
    assert_eq!(result.diagnostics.completed_depth, 2);
    assert!(result.diagnostics.nodes > 0);
    assert!(!result.diagnostics.principal_variation.is_empty());

    let rook_mate = run_fen("6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1", limits(2));
    let best = rook_mate.best_move.expect("rook mate");
    assert_eq!((best.from.as_str(), best.to.as_str()), ("d1", "d8"));
    assert_eq!(rook_mate.score, Some(Score::Mate { moves: 1 }));
}

#[test]
fn checkmate_takes_precedence_over_move_count_draws() {
    // Rd8# is a quiet move, so the halfmove clock actually increments to 100
    // (claimable fifty-move threshold) and 150 (automatic seventy-five-move
    // threshold) on the mating move.
    for halfmove in [99, 149] {
        let fen = format!("6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - {halfmove} 60");
        let result = run_fen(&fen, limits(1));
        let best = result.best_move.expect("mate move");
        assert_eq!((best.from.as_str(), best.to.as_str()), ("d1", "d8"));
        assert_eq!(
            result.score,
            Some(Score::Mate { moves: 1 }),
            "checkmate must win when a quiet mating move crosses a draw threshold"
        );
    }
}

#[test]
fn kqk_search_finds_a_forced_mate() {
    let fen = "7k/8/5K2/8/8/8/8/Q7 w - - 0 1";
    let result = run_fen(fen, limits(6));
    assert_eq!(result.stop_reason, SearchStopReason::Completed);
    let best = result.best_move.expect("winning move");
    assert_legal_choice(fen, &best);
    match result.score {
        Some(Score::Mate { moves }) => {
            assert!(moves > 1, "expected a non-trivial mate, got {moves}")
        }
        other => panic!("expected forced mate score, got {other:?}"),
    }
}

#[test]
fn captures_a_free_piece() {
    let fen = "4k3/8/8/3q4/8/8/8/3RK3 w - - 0 1";
    let result = run_fen(fen, limits(3));
    let best = result.best_move.expect("capture");
    assert_eq!((best.from.as_str(), best.to.as_str()), ("d1", "d5"));
    assert_free_queen_choice_legal(&best);
    assert!(matches!(result.score, Some(Score::Centipawns { cp }) if cp > 300));
}

#[test]
fn promotes_a_pawn_with_the_right_choice() {
    let fen = "4k3/P7/8/8/8/8/8/4K3 w - - 0 1";
    // Depth 1 avoids quiescence promoting the pawn on later plies, so the
    // root move itself must be the promotion.
    let result = run_fen(fen, limits(1));
    let best = result.best_move.expect("promotion");
    assert_eq!((best.from.as_str(), best.to.as_str()), ("a7", "a8"));
    assert_eq!(best.promotion, Some(PromotionPiece::Queen));
    assert_legal_choice(fen, &best);
    assert!(matches!(result.score, Some(Score::Centipawns { cp }) if cp > 700));
}

#[test]
fn start_position_search_is_legal_and_balanced() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let result = run_fen(fen, limits(3));
    assert_eq!(result.stop_reason, SearchStopReason::Completed);
    assert_eq!(result.diagnostics.completed_depth, 3);
    let best = result.best_move.expect("opening move");
    assert_legal_choice(fen, &best);
    match result.score {
        Some(Score::Centipawns { cp }) => assert!((-100..=100).contains(&cp), "cp={cp}"),
        other => panic!("unexpected opening score {other:?}"),
    }
    assert!(result.diagnostics.nodes > 0);
}

#[test]
fn zero_budgets_still_return_a_legal_fallback() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let cases = [
        (
            SearchLimits::new(Some(0), Some(5_000_000), Some(1_000), Some(2_000)),
            SearchStopReason::DepthLimitReached,
        ),
        (
            SearchLimits::new(Some(4), Some(0), Some(1_000), Some(2_000)),
            SearchStopReason::NodeLimitReached,
        ),
        (
            SearchLimits::new(Some(4), Some(1_000), Some(0), Some(2_000)),
            SearchStopReason::SoftTimeLimitReached,
        ),
        (
            SearchLimits::new(Some(4), Some(1_000), Some(0), Some(0)),
            SearchStopReason::HardTimeLimitReached,
        ),
    ];
    for (search_limits, expected) in cases {
        let result = run_fen(fen, search_limits);
        assert_eq!(result.stop_reason, expected);
        assert_eq!(result.diagnostics.completed_depth, 0);
        assert_eq!(result.score, None);
        let best = result.best_move.expect("fallback move");
        assert_legal_choice(fen, &best);
        assert!(result.diagnostics.nodes <= 1);
    }
}

#[test]
fn cancellation_aborts_search_and_preserves_a_legal_move() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let mut engine = Engine::new();

    let flag = CancelFlag::new();
    flag.cancel();
    let response = engine.search(&request_for_fen(fen, limits(5)), &StepClock::new(0), &flag);
    let SearchOutcome::Search { result } = response.outcome else {
        panic!("expected search result");
    };
    assert_eq!(result.stop_reason, SearchStopReason::Cancelled);
    assert_eq!(result.diagnostics.completed_depth, 0);
    assert_eq!(result.diagnostics.nodes, 0);
    assert_legal_choice(fen, &result.best_move.unwrap());

    let token = CancelAfter::new(100);
    let response = engine.search(&request_for_fen(fen, limits(6)), &StepClock::new(0), &token);
    let SearchOutcome::Search { result } = response.outcome else {
        panic!("expected search result");
    };
    assert_eq!(result.stop_reason, SearchStopReason::Cancelled);
    assert!(result.diagnostics.nodes > 0);
    assert!(result.diagnostics.completed_depth < 6);
    assert_legal_choice(fen, &result.best_move.unwrap());
    assert!(token.polls.get() >= 100);
}

#[test]
fn hard_deadline_aborts_a_running_iteration() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let mut engine = Engine::new();
    let request = request_for_fen(
        fen,
        SearchLimits::new(Some(8), Some(5_000_000), Some(1_500), Some(2_000)),
    );
    let clock = StepClock::new(1_000);
    let response = engine.search(&request, &clock, &NeverCancel);
    let SearchOutcome::Search { result } = response.outcome else {
        panic!("expected result");
    };
    assert_eq!(result.stop_reason, SearchStopReason::HardTimeLimitReached);
    assert_eq!(result.diagnostics.completed_depth, 0);
    assert!(result.diagnostics.elapsed_ms >= 2_000);
    assert_legal_choice(fen, &result.best_move.unwrap());
}

#[test]
fn soft_deadline_stops_between_iterations_and_keeps_last_result() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let mut engine = Engine::new();
    let request = request_for_fen(
        fen,
        SearchLimits::new(Some(8), Some(5_000_000), Some(500), Some(1_000_000)),
    );
    let clock = StepClock::new(100);
    let response = engine.search(&request, &clock, &NeverCancel);
    let SearchOutcome::Search { result } = response.outcome else {
        panic!("expected result");
    };
    assert_eq!(result.stop_reason, SearchStopReason::SoftTimeLimitReached);
    assert_eq!(result.diagnostics.completed_depth, 1);
    assert!(result.diagnostics.elapsed_ms >= 500);
    assert!(result.score.is_some());
    assert_legal_choice(fen, &result.best_move.unwrap());
}

#[test]
fn node_limit_is_never_exceeded() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let result = run_fen(
        fen,
        SearchLimits::new(Some(6), Some(10), Some(60_000), Some(120_000)),
    );
    assert_eq!(result.stop_reason, SearchStopReason::NodeLimitReached);
    assert_eq!(result.diagnostics.nodes, 10);
    assert_eq!(result.diagnostics.completed_depth, 0);
    assert_legal_choice(fen, &result.best_move.unwrap());
}

#[test]
fn fixed_depth_search_is_deterministic_across_runs_and_engines() {
    let fen = "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4";
    let request = request_for_fen(fen, limits(3));
    let clock = StepClock::new(0);

    let mut engine = Engine::new();
    let first = run_search(&mut engine, &request);
    let second = run_search(&mut engine, &request);
    assert_eq!(
        first, second,
        "reused engine must restart from a new TT generation"
    );

    let mut fresh = Engine::new();
    let third = run_search(&mut fresh, &request);
    assert_eq!(first, third);

    let mut disabled = Engine::with_table_size(0);
    let without_table = run_search(&mut disabled, &request);
    assert_eq!(without_table.diagnostics.table_size_bytes, 0);
    assert_eq!(without_table.diagnostics.table_hits, 0);
    assert_eq!(without_table.diagnostics.table_stores, 0);
    assert_eq!(without_table.score, first.score);
    assert_eq!(without_table.best_move, first.best_move);
    assert!(first.diagnostics.table_hits > 0);
    assert!(first.diagnostics.table_stores > 0);
    let _ = clock;
}

#[test]
fn terminal_positions_return_no_move() {
    let cases = [
        "7k/6Q1/6K1/8/8/8/8/8 b - - 0 1",      // checkmate
        "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1",      // stalemate
        "4k3/8/8/8/8/8/8/4K3 w - - 0 1",       // insufficient material
        "4k3/8/8/8/8/8/4P3/4K3 w - - 150 100", // 75-move automatic draw
    ];
    for fen in cases {
        let result = run_fen(fen, limits(3));
        assert_eq!(
            result.stop_reason,
            SearchStopReason::TerminalPosition,
            "{fen}"
        );
        assert_eq!(result.best_move, None, "{fen}");
        assert_eq!(result.score, None, "{fen}");
        assert_eq!(result.diagnostics.nodes, 0, "{fen}");
    }

    let result = run_fen(START_FEN, limits(2));
    assert!(result.best_move.is_some(), "ordinary root is not terminal");

    let (fivefold_position, fivefold_history) = repeated_cycles(&KNIGHT_CYCLE, 4);
    assert_eq!(fivefold_history.len(), 17);
    assert_eq!(
        fivefold_history.last(),
        Some(&fivefold_position.position_key())
    );
    let fivefold = run_search(
        &mut Engine::new(),
        &request_with_history(&fivefold_position.fen(), fivefold_history, limits(2)),
    );
    assert_eq!(fivefold.stop_reason, SearchStopReason::TerminalPosition);
    assert_eq!(fivefold.best_move, None);
}

#[test]
fn claimable_draw_at_root_is_not_treated_as_terminal() {
    let fen = "4k3/8/8/8/8/8/4P3/4K3 w - - 100 100";
    let result = run_fen(fen, limits(2));
    assert_ne!(result.stop_reason, SearchStopReason::TerminalPosition);
    let best = result
        .best_move
        .expect("claimable draw does not end the game");
    assert_legal_choice(fen, &best);
    assert_eq!(
        best.from, "e2",
        "engine should reset the counter instead of claimable draw"
    );

    let (repeated_position, repeated_history) = repeated_cycles(&KNIGHT_CYCLE, 2);
    assert_eq!(repeated_history.len(), 9);
    let result = run_search(
        &mut Engine::new(),
        &request_with_history(&repeated_position.fen(), repeated_history, limits(2)),
    );
    assert_ne!(result.stop_reason, SearchStopReason::TerminalPosition);
    let best = result.best_move.expect("claimable root still has moves");
    let fen = repeated_position.fen();
    assert_legal_choice(&fen, &best);
}

#[test]
fn search_avoids_a_drawing_move_when_winning() {
    let fen = "7k/8/8/8/8/8/4P3/4K3 w - - 99 60";
    let result = run_fen(fen, limits(3));
    let best = result.best_move.expect("winning move");
    assert_eq!(best.from, "e2", "king move allows a claimable 50-move draw");
    assert_legal_choice(fen, &best);
    match result.score {
        Some(Score::Centipawns { cp }) => assert!(cp > 0, "cp={cp}"),
        other => panic!("expected positive centipawn score, got {other:?}"),
    }
}

#[test]
fn same_position_with_different_move_histories_has_different_repetition_status() {
    let (fivefold_position, fivefold_history) = repeated_cycles(&KNIGHT_CYCLE, 4);
    let (threefold_position, threefold_history) = repeated_cycles(&EIGHT_PLY_CYCLE, 2);

    assert_eq!(fivefold_position.fen(), threefold_position.fen());
    assert_eq!(fivefold_history.len(), 17);
    assert_eq!(threefold_history.len(), 17);
    assert_ne!(
        fivefold_history, threefold_history,
        "fixtures must reach the same position through different move sequences"
    );

    let fen = fivefold_position.fen();
    let fivefold = run_search(
        &mut Engine::new(),
        &request_with_history(&fen, fivefold_history, limits(2)),
    );
    assert_eq!(fivefold.stop_reason, SearchStopReason::TerminalPosition);
    assert_eq!(fivefold.best_move, None);

    let threefold = run_search(
        &mut Engine::new(),
        &request_with_history(&fen, threefold_history, limits(2)),
    );
    assert_ne!(
        threefold.stop_reason,
        SearchStopReason::TerminalPosition,
        "the same FEN with only threefold repetition is claimable, not terminal"
    );
    assert!(threefold.score.is_some());
    assert_legal_choice(&fen, &threefold.best_move.expect("legal move"));
}

#[test]
fn repetition_history_search_agrees_with_and_without_tt() {
    let (position, history) = repeated_cycles(&KNIGHT_CYCLE, 2);
    let fen = position.fen();
    let request = request_with_history(&fen, history, limits(5));

    let mut with_table = Engine::new();
    let with_tt = run_search(&mut with_table, &request);
    let mut without_table = Engine::with_table_size(0);
    let without_tt = run_search(&mut without_table, &request);

    assert_eq!(with_tt.stop_reason, SearchStopReason::Completed);
    assert_eq!(without_tt.stop_reason, SearchStopReason::Completed);
    assert_eq!(
        with_tt.score, without_tt.score,
        "repetition-aware TT cutoffs must match TT-disabled search"
    );
    assert_legal_choice(&fen, &with_tt.best_move.expect("legal move"));
    assert_legal_choice(&fen, &without_tt.best_move.expect("legal move"));
    assert!(with_tt.diagnostics.table_hits > 0);
    assert!(with_tt.diagnostics.table_stores > 0);
    assert_eq!(without_tt.diagnostics.table_hits, 0);
    assert_eq!(without_tt.diagnostics.table_stores, 0);
}

#[test]
fn invalid_requests_return_structured_errors_without_panicking() {
    let mut engine = Engine::new();
    let clock = StepClock::new(0);
    let valid_fen = "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1";
    let (history_position, history_keys) = play_line(
        valid_fen,
        &[("e1", "d1"), ("e8", "d8"), ("d1", "e1"), ("d8", "e8")],
    );
    let history_fen = history_position.fen();
    let valid_key = history_position.position_key();
    assert_eq!(history_keys.len(), 5);
    assert_eq!(history_keys.last(), Some(&valid_key));

    let mut request = request_for_fen(&history_fen, limits(2));
    request.request_id = 77;
    request.generation = 9;
    request.game_id = 12;
    request.ply = 4;
    request.history_keys = history_keys.clone();

    let mut wrong_version = request.clone();
    wrong_version.protocol_version = 999;
    let response = engine.search(&wrong_version, &clock, &NeverCancel);
    assert_eq!(response.protocol_version, PROTOCOL_VERSION);
    assert_eq!(response.request_id, 77);
    assert!(matches!(
        response.outcome,
        SearchOutcome::Error {
            error: caw_and_check_engine_protocol::EngineError {
                code: EngineErrorCode::UnsupportedProtocolVersion,
                ..
            }
        }
    ));

    let mut bad_fen = request.clone();
    bad_fen.position_fen = "not a fen".to_string();
    assert!(matches!(
        engine.search(&bad_fen, &clock, &NeverCancel).outcome,
        SearchOutcome::Error {
            error: caw_and_check_engine_protocol::EngineError {
                code: EngineErrorCode::InvalidPosition,
                ..
            }
        }
    ));

    let mut empty_history = request.clone();
    empty_history.history_keys.clear();
    assert!(matches!(
        engine.search(&empty_history, &clock, &NeverCancel).outcome,
        SearchOutcome::Error {
            error: caw_and_check_engine_protocol::EngineError {
                code: EngineErrorCode::InvalidHistoryKeys,
                ..
            }
        }
    ));

    let mut wrong_history = request.clone();
    wrong_history.history_keys = history_keys.clone();
    *wrong_history.history_keys.last_mut().unwrap() = valid_key ^ 1;
    assert!(matches!(
        engine.search(&wrong_history, &clock, &NeverCancel).outcome,
        SearchOutcome::Error {
            error: caw_and_check_engine_protocol::EngineError {
                code: EngineErrorCode::InvalidHistoryKeys,
                ..
            }
        }
    ));

    let mut short_history = request.clone();
    short_history.ply = 5;
    assert_eq!(short_history.history_keys.len(), 5);
    assert!(matches!(
        engine.search(&short_history, &clock, &NeverCancel).outcome,
        SearchOutcome::Error {
            error: caw_and_check_engine_protocol::EngineError {
                code: EngineErrorCode::InvalidHistoryKeys,
                ..
            }
        }
    ));

    let mut long_history = request.clone();
    long_history.ply = 3;
    assert_eq!(long_history.history_keys.len(), 5);
    assert!(matches!(
        engine.search(&long_history, &clock, &NeverCancel).outcome,
        SearchOutcome::Error {
            error: caw_and_check_engine_protocol::EngineError {
                code: EngineErrorCode::InvalidHistoryKeys,
                ..
            }
        }
    ));

    let mut impossible_ply = request.clone();
    impossible_ply.ply = u32::MAX;
    assert!(matches!(
        engine.search(&impossible_ply, &clock, &NeverCancel).outcome,
        SearchOutcome::Error {
            error: caw_and_check_engine_protocol::EngineError {
                code: EngineErrorCode::InvalidHistoryKeys,
                ..
            }
        }
    ));

    let mut unknown_profile = request.clone();
    unknown_profile.profile_id = ProfileId::new("level-1").unwrap();
    assert!(matches!(
        engine
            .search(&unknown_profile, &clock, &NeverCancel)
            .outcome,
        SearchOutcome::Error {
            error: caw_and_check_engine_protocol::EngineError {
                code: EngineErrorCode::UnknownProfile,
                ..
            }
        }
    ));

    let mut bad_times = request.clone();
    bad_times.limits = SearchLimits::new(Some(2), None, Some(10), Some(5));
    assert!(matches!(
        engine.search(&bad_times, &clock, &NeverCancel).outcome,
        SearchOutcome::Error {
            error: caw_and_check_engine_protocol::EngineError {
                code: EngineErrorCode::InvalidLimits,
                ..
            }
        }
    ));

    let mut too_deep = request.clone();
    too_deep.limits =
        SearchLimits::new(Some(MAX_SEARCH_DEPTH + 1), Some(1000), Some(100), Some(200));
    assert!(matches!(
        engine.search(&too_deep, &clock, &NeverCancel).outcome,
        SearchOutcome::Error {
            error: caw_and_check_engine_protocol::EngineError {
                code: EngineErrorCode::InvalidLimits,
                ..
            }
        }
    ));

    // The original request remains valid after all rejected ones.
    let response = engine.search(&request, &clock, &NeverCancel);
    assert!(matches!(response.outcome, SearchOutcome::Search { .. }));
}

#[test]
fn request_overrides_profile_limits_and_preserves_defaults() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let mut engine = Engine::new();
    let request = request_for_fen(
        fen,
        SearchLimits::new(Some(2), Some(5_000_000), Some(60_000), Some(120_000)),
    );
    let result = run_search(&mut engine, &request);
    assert_eq!(result.diagnostics.completed_depth, 2);
    assert_eq!(result.stop_reason, SearchStopReason::Completed);

    let profile = engine
        .registry()
        .get(&profile_id())
        .expect("built-in profile");
    assert_eq!(profile.level(), None);
    assert!(profile.default_limits().max_depth.is_some());
}
