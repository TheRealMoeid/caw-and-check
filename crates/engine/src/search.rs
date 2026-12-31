//! Iterative-deepening alpha-beta/PVS search with quiescence and a
//! transposition table.
//!
//! Transposition-table score cutoffs require the position key, halfmove clock,
//! generation and a fingerprint of the repetition-relevant history suffix to
//! match. Cached moves are still reused for ordering across contexts because a
//! move legal in a position remains safe to try first.
//!
//! Claimable threefold-repetition and 50-move draws are optional zero-score
//! actions for the side to move inside the search tree: the side may claim or
//! continue searching legal moves. Automatic fivefold-repetition, 75-move and
//! insufficient-material draws end the search immediately unless checkmate
//! takes precedence. The root never claims a draw and searches legal moves
//! only; a claimable root position is therefore not treated as terminal.

use caw_and_check_core::pieces::{Color, PieceKind};
use caw_and_check_core::position::{Move, Position};
use caw_and_check_engine_protocol::{
    MoveChoice, PromotionPiece, Score, SearchDiagnostics, SearchResult, SearchStopReason,
};

use crate::clock::{CancellationToken, Clock};
use crate::eval::evaluate;
use crate::profile::ResolvedLimits;
use crate::tt::{Bound, TranspositionTable};

/// Score assigned to being mated now at the root; mate scores count down by
/// ply so faster mates are preferred.
pub const MATE_SCORE: i32 = 1_000_000;

/// Maximum total search depth including quiescence/check extensions.
///
/// This bounds recursion and stack usage in WebAssembly; reaching it returns
/// a static evaluation instead of recursing further.
pub const MAX_SEARCH_PLY: usize = 64;

const MATE_THRESHOLD: i32 = 900_000;
const INF: i32 = 2_000_000;

/// Killer moves for each ply.
type Killers = [[Option<Move>; 2]; MAX_SEARCH_PLY];

/// Quiet-move history indexed by side, origin square and destination square.
type History = [[[u32; 64]; 64]; 2];

#[derive(Debug, Clone, Copy)]
struct NodeResult {
    score: i32,
}

impl NodeResult {
    const fn new(score: i32) -> Self {
        Self { score }
    }

    const fn aborted() -> Self {
        Self::new(0)
    }
}

struct RootOutcome {
    best_move: Move,
    score: Option<i32>,
    stop_reason: SearchStopReason,
    completed_depth: u8,
}

/// Runs a validated request on a parsed position.
pub(crate) fn search_position(
    position: &Position,
    history_keys: &[u64],
    limits: ResolvedLimits,
    table: &mut TranspositionTable,
    clock: &dyn Clock,
    cancel: &dyn CancellationToken,
) -> SearchResult {
    let start_ms = clock.now_ms();
    let generation = table.begin_search();
    let root_moves = position.legal_moves_list();
    let mut path = history_keys.to_vec();
    let root_key = position.position_key();
    if path.last() != Some(&root_key) {
        path.push(root_key);
    }
    let root_context = repetition_context_state(&path, position.halfmove_clock());

    let repetitions = repetition_count(&path);
    let terminal = root_moves.is_empty()
        || position.is_insufficient_material()
        || position.halfmove_clock() >= 150
        || repetitions >= 5;
    if terminal {
        let elapsed_ms = clock.now_ms().saturating_sub(start_ms);
        return SearchResult {
            best_move: None,
            stop_reason: SearchStopReason::TerminalPosition,
            score: None,
            diagnostics: SearchDiagnostics {
                completed_depth: 0,
                nodes: 0,
                elapsed_ms,
                table_hits: 0,
                table_stores: 0,
                table_size_bytes: table.size_bytes() as u32,
                principal_variation: Vec::new(),
            },
        };
    }

    let fallback = root_moves.as_slice()[0];
    let mut searcher = Searcher::new(
        table,
        generation,
        clock,
        cancel,
        start_ms,
        limits,
        path,
        root_context,
    );
    let outcome = searcher.run(position, root_moves.as_slice(), fallback);

    let elapsed_ms = searcher.sample_elapsed();
    let principal_variation = if outcome.stop_reason != SearchStopReason::TerminalPosition {
        extract_pv(
            position,
            outcome.completed_depth,
            searcher.table,
            generation,
            root_context,
        )
    } else {
        Vec::new()
    };
    let diagnostics = SearchDiagnostics {
        completed_depth: outcome.completed_depth,
        nodes: searcher.nodes,
        elapsed_ms,
        table_hits: searcher.table_hits,
        table_stores: searcher.table_stores,
        table_size_bytes: searcher.table.size_bytes() as u32,
        principal_variation,
    };

    SearchResult {
        best_move: Some(move_to_choice(outcome.best_move)),
        stop_reason: outcome.stop_reason,
        score: outcome.score.map(score_to_protocol),
        diagnostics,
    }
}

struct Searcher<'a> {
    table: &'a mut TranspositionTable,
    generation: u32,
    clock: &'a dyn Clock,
    cancel: &'a dyn CancellationToken,
    start_ms: u64,
    limits: ResolvedLimits,
    nodes: u64,
    table_hits: u64,
    table_stores: u64,
    stopped: Option<SearchStopReason>,
    elapsed_ms: u64,
    path: Vec<u64>,
    contexts: Vec<u64>,
    killers: Killers,
    history: History,
}

impl<'a> Searcher<'a> {
    #[allow(clippy::too_many_arguments)]
    fn new(
        table: &'a mut TranspositionTable,
        generation: u32,
        clock: &'a dyn Clock,
        cancel: &'a dyn CancellationToken,
        start_ms: u64,
        limits: ResolvedLimits,
        path: Vec<u64>,
        root_context: u64,
    ) -> Self {
        Self {
            table,
            generation,
            clock,
            cancel,
            start_ms,
            limits,
            nodes: 0,
            table_hits: 0,
            table_stores: 0,
            stopped: None,
            elapsed_ms: 0,
            path,
            contexts: vec![root_context],
            killers: [[None; 2]; MAX_SEARCH_PLY],
            history: [[[0; 64]; 64]; 2],
        }
    }

    fn current_context(&self) -> u64 {
        self.contexts
            .last()
            .copied()
            .unwrap_or(REPETITION_CONTEXT_SEED)
    }

    fn extend_path(&mut self, child: &Position) {
        let key = child.position_key();
        let state = if child.halfmove_clock() == 0 {
            fold_repetition_context(REPETITION_CONTEXT_SEED, key)
        } else {
            fold_repetition_context(self.current_context(), key)
        };
        self.path.push(key);
        self.contexts.push(state);
    }

    fn truncate_path(&mut self) {
        self.path.pop();
        self.contexts.pop();
    }

    fn sample_elapsed(&mut self) -> u64 {
        let elapsed = self.clock.now_ms().saturating_sub(self.start_ms);
        self.elapsed_ms = elapsed;
        elapsed
    }

    /// Accounts for one visited node and enforces cancellation, node and hard
    /// time ceilings. Returns `true` if the search must abort.
    fn poll_node(&mut self) -> bool {
        if self.stopped.is_some() {
            return true;
        }
        if self.cancel.is_cancelled() {
            self.stopped = Some(SearchStopReason::Cancelled);
            return true;
        }
        if let Some(max_nodes) = self.limits.max_nodes
            && self.nodes >= max_nodes
        {
            self.stopped = Some(SearchStopReason::NodeLimitReached);
            return true;
        }
        let elapsed = self.sample_elapsed();
        if let Some(hard_time) = self.limits.hard_time_ms
            && elapsed >= hard_time
        {
            self.stopped = Some(SearchStopReason::HardTimeLimitReached);
            return true;
        }
        self.nodes += 1;
        false
    }

    fn is_automatic_draw(&self, position: &Position) -> bool {
        position.halfmove_clock() >= 150
            || position.is_insufficient_material()
            || repetition_count(&self.path) >= 5
    }

    fn is_claimable_draw(&self, position: &Position) -> bool {
        position.halfmove_clock() >= 100 || repetition_count(&self.path) >= 3
    }

    fn run(&mut self, root: &Position, root_moves: &[Move], fallback: Move) -> RootOutcome {
        let mut best_move = fallback;
        let mut best_score = None;
        let mut completed_depth = 0u8;

        if self.limits.max_depth == 0 {
            return RootOutcome {
                best_move,
                score: None,
                stop_reason: SearchStopReason::DepthLimitReached,
                completed_depth,
            };
        }
        if self.cancel.is_cancelled() {
            return RootOutcome {
                best_move,
                score: None,
                stop_reason: SearchStopReason::Cancelled,
                completed_depth,
            };
        }
        if self.limits.max_nodes == Some(0) {
            return RootOutcome {
                best_move,
                score: None,
                stop_reason: SearchStopReason::NodeLimitReached,
                completed_depth,
            };
        }
        if self.limits.hard_time_ms == Some(0) {
            return RootOutcome {
                best_move,
                score: None,
                stop_reason: SearchStopReason::HardTimeLimitReached,
                completed_depth,
            };
        }
        if self.limits.soft_time_ms == Some(0) {
            return RootOutcome {
                best_move,
                score: None,
                stop_reason: SearchStopReason::SoftTimeLimitReached,
                completed_depth,
            };
        }

        let root_key = root.position_key();
        let root_halfmove = root.halfmove_clock();
        let root_context = self.current_context();

        for depth in 1..=self.limits.max_depth {
            let elapsed = self.sample_elapsed();
            if self.cancel.is_cancelled() {
                self.stopped = Some(SearchStopReason::Cancelled);
                break;
            }
            if let Some(max_nodes) = self.limits.max_nodes
                && self.nodes >= max_nodes
            {
                self.stopped = Some(SearchStopReason::NodeLimitReached);
                break;
            }
            if let Some(soft_time) = self.limits.soft_time_ms
                && elapsed >= soft_time
            {
                self.stopped = Some(SearchStopReason::SoftTimeLimitReached);
                break;
            }
            if let Some(hard_time) = self.limits.hard_time_ms
                && elapsed >= hard_time
            {
                self.stopped = Some(SearchStopReason::HardTimeLimitReached);
                break;
            }

            let mut alpha = -INF;
            let beta = INF;
            let mut best_iter_score = -INF;
            let mut best_iter_move = fallback;
            let mut move_index = 0usize;

            let mut tt_move = None;
            if let Some(entry) = self.table.probe(root_key, self.generation) {
                self.table_hits += 1;
                tt_move = entry.best_move;
            }
            let side = color_index(root.side_to_move());
            let mut picker = MovePicker::new(root_moves, root, tt_move, [None, None], side, false);
            while let Some(mv) = picker.next(&self.history) {
                let child = root.play_generated(mv);
                self.extend_path(&child);
                let result = if move_index == 0 {
                    self.negamax(&child, depth - 1, 1, -beta, -alpha)
                } else {
                    let first = self.negamax(&child, depth - 1, 1, -alpha - 1, -alpha);
                    if self.stopped.is_some() || -first.score <= alpha || -first.score >= beta {
                        first
                    } else {
                        self.negamax(&child, depth - 1, 1, -beta, -alpha)
                    }
                };
                self.truncate_path();
                if self.stopped.is_some() {
                    break;
                }
                let score = -result.score;
                move_index += 1;
                if score > best_iter_score {
                    best_iter_score = score;
                    best_iter_move = mv;
                }
                if score > alpha {
                    alpha = score;
                    if alpha >= beta {
                        break;
                    }
                }
            }

            if self.stopped.is_some() || move_index == 0 {
                break;
            }

            completed_depth = depth;
            best_move = best_iter_move;
            best_score = Some(best_iter_score);
            if self.table.store(
                root_key,
                depth,
                best_iter_score,
                Some(best_iter_move),
                Bound::Exact,
                root_halfmove,
                root_context,
                self.generation,
            ) {
                self.table_stores += 1;
            }

            if depth == self.limits.max_depth {
                break;
            }
            let elapsed = self.sample_elapsed();
            if self.cancel.is_cancelled() {
                self.stopped = Some(SearchStopReason::Cancelled);
                break;
            }
            if let Some(soft_time) = self.limits.soft_time_ms
                && elapsed >= soft_time
            {
                self.stopped = Some(SearchStopReason::SoftTimeLimitReached);
                break;
            }
        }

        RootOutcome {
            best_move,
            score: best_score,
            stop_reason: self.stopped.unwrap_or(SearchStopReason::Completed),
            completed_depth,
        }
    }

    fn negamax(
        &mut self,
        position: &Position,
        depth: u8,
        ply: usize,
        mut alpha: i32,
        beta: i32,
    ) -> NodeResult {
        if depth == 0 {
            return self.quiescence(position, ply, alpha, beta);
        }
        if self.poll_node() {
            return NodeResult::aborted();
        }
        if ply >= MAX_SEARCH_PLY {
            return NodeResult::new(evaluate(position));
        }

        if self.is_automatic_draw(position) {
            if position.is_check() && position.legal_moves_list().is_empty() {
                return NodeResult::new(-MATE_SCORE + ply as i32);
            }
            return NodeResult::new(0);
        }

        let key = position.position_key();
        let halfmove = position.halfmove_clock();
        let context = self.current_context();
        let claimable = self.is_claimable_draw(position);
        let mut tt_move = None;
        if let Some(entry) = self.table.probe(key, self.generation) {
            self.table_hits += 1;
            // A cached move is legal for this position and is useful for
            // ordering even when its score belongs to another history context.
            tt_move = entry.best_move;
            if u32::from(entry.halfmove_clock) == halfmove
                && entry.repetition_context == context
                && entry.depth >= depth
            {
                let score = score_from_tt(entry.score, ply);
                let cutoff = match entry.bound {
                    Bound::Exact => Some(score),
                    Bound::Lower if score >= beta => Some(score),
                    Bound::Upper if score <= alpha => Some(score),
                    Bound::Lower | Bound::Upper => None,
                };
                if let Some(score) = cutoff {
                    return NodeResult::new(score);
                }
            }
        }

        let moves = position.legal_moves_list();
        if moves.is_empty() {
            let score = if position.is_check() {
                -MATE_SCORE + ply as i32
            } else {
                0
            };
            return NodeResult::new(score);
        }

        if claimable && 0 >= beta {
            return NodeResult::new(0);
        }
        let alpha_orig = alpha;
        if claimable && alpha < 0 {
            alpha = 0;
        }

        let side = color_index(position.side_to_move());
        let killers = self.killers[ply];
        let mut picker = MovePicker::new(&moves, position, tt_move, killers, side, false);
        let mut best_score = -INF;
        let mut best_move = None;
        let mut move_index = 0usize;

        while let Some(mv) = picker.next(&self.history) {
            let child = position.play_generated(mv);
            self.extend_path(&child);
            let result = if move_index == 0 {
                self.negamax(&child, depth - 1, ply + 1, -beta, -alpha)
            } else {
                let first = self.negamax(&child, depth - 1, ply + 1, -alpha - 1, -alpha);
                if self.stopped.is_some() || -first.score <= alpha || -first.score >= beta {
                    first
                } else {
                    self.negamax(&child, depth - 1, ply + 1, -beta, -alpha)
                }
            };
            self.truncate_path();
            if self.stopped.is_some() {
                return NodeResult::aborted();
            }
            let score = -result.score;
            move_index += 1;
            if score > best_score {
                best_score = score;
                best_move = Some(mv);
            }
            if score > alpha {
                alpha = score;
                if alpha >= beta {
                    if !mv.is_capture() && !mv.is_promotion() {
                        self.record_cutoff(ply, side, mv, depth);
                    }
                    break;
                }
            }
        }

        if self.stopped.is_some() {
            return NodeResult::aborted();
        }
        let score = if claimable {
            best_score.max(0)
        } else {
            best_score
        };
        let bound = if score <= alpha_orig {
            Bound::Upper
        } else if score >= beta {
            Bound::Lower
        } else {
            Bound::Exact
        };
        if self.table.store(
            key,
            depth,
            score_to_tt(score, ply),
            best_move,
            bound,
            halfmove,
            context,
            self.generation,
        ) {
            self.table_stores += 1;
        }
        NodeResult::new(score)
    }

    fn quiescence(
        &mut self,
        position: &Position,
        ply: usize,
        mut alpha: i32,
        beta: i32,
    ) -> NodeResult {
        if self.poll_node() {
            return NodeResult::aborted();
        }
        if ply >= MAX_SEARCH_PLY {
            return NodeResult::new(evaluate(position));
        }

        if self.is_automatic_draw(position) {
            if position.is_check() && position.legal_moves_list().is_empty() {
                return NodeResult::new(-MATE_SCORE + ply as i32);
            }
            return NodeResult::new(0);
        }

        let in_check = position.is_check();
        let moves = position.legal_moves_list();
        if moves.is_empty() {
            let score = if in_check {
                -MATE_SCORE + ply as i32
            } else {
                0
            };
            return NodeResult::new(score);
        }

        let claimable = self.is_claimable_draw(position);
        let stand_pat = if in_check { -INF } else { evaluate(position) };
        let mut best_score = if claimable {
            stand_pat.max(0)
        } else {
            stand_pat
        };
        if !in_check || claimable {
            if best_score >= beta {
                return NodeResult::new(best_score);
            }
            if best_score > alpha {
                alpha = best_score;
            }
        }

        let side = color_index(position.side_to_move());
        let mut picker = MovePicker::new(&moves, position, None, [None, None], side, !in_check);
        while let Some(mv) = picker.next(&self.history) {
            let child = position.play_generated(mv);
            self.extend_path(&child);
            let result = self.quiescence(&child, ply + 1, -beta, -alpha);
            self.truncate_path();
            if self.stopped.is_some() {
                return NodeResult::aborted();
            }
            let score = -result.score;
            if score > best_score {
                best_score = score;
            }
            if score > alpha {
                alpha = score;
                if alpha >= beta {
                    break;
                }
            }
        }
        NodeResult::new(best_score)
    }

    fn record_cutoff(&mut self, ply: usize, side: usize, mv: Move, depth: u8) {
        if ply < MAX_SEARCH_PLY {
            let killers = &mut self.killers[ply];
            if killers[0] != Some(mv) {
                killers[1] = killers[0];
                killers[0] = Some(mv);
            }
        }
        let depth = u32::from(depth.max(1));
        let bonus = depth * depth;
        let from = usize::from(mv.from().index());
        let to = usize::from(mv.to().index());
        let slot = &mut self.history[side][from][to];
        *slot = slot.saturating_add(bonus).min(5_000_000);
    }
}

struct MovePicker<'a> {
    moves: &'a [Move],
    position: &'a Position,
    tt_move: Option<Move>,
    killers: [Option<Move>; 2],
    side: usize,
    tactical_only: bool,
    used: [u64; 5],
}

impl<'a> MovePicker<'a> {
    fn new(
        moves: &'a [Move],
        position: &'a Position,
        tt_move: Option<Move>,
        killers: [Option<Move>; 2],
        side: usize,
        tactical_only: bool,
    ) -> Self {
        debug_assert!(moves.len() <= 320);
        Self {
            moves,
            position,
            tt_move,
            killers,
            side,
            tactical_only,
            used: [0; 5],
        }
    }

    fn is_used(&self, index: usize) -> bool {
        (self.used[index / 64] & (1u64 << (index % 64))) != 0
    }

    fn mark_used(&mut self, index: usize) {
        self.used[index / 64] |= 1u64 << (index % 64);
    }

    fn next(&mut self, history: &History) -> Option<Move> {
        let mut best_index = None;
        let mut best_score = i32::MIN;
        for index in 0..self.moves.len() {
            if self.is_used(index) {
                continue;
            }
            let mv = self.moves[index];
            if self.tactical_only && !(mv.is_capture() || mv.is_promotion()) {
                self.mark_used(index);
                continue;
            }
            let score = self.order_score(mv, history);
            if best_index.is_none() || score > best_score {
                best_index = Some(index);
                best_score = score;
            }
        }
        let index = best_index?;
        self.mark_used(index);
        Some(self.moves[index])
    }

    fn order_score(&self, mv: Move, history: &History) -> i32 {
        if self.tt_move == Some(mv) {
            return 30_000_000;
        }
        if mv.is_capture() {
            let attacker = self
                .position
                .piece_at(mv.from())
                .map(|piece| attack_value(piece.kind()))
                .unwrap_or(0);
            let victim = if mv.is_en_passant() {
                1
            } else {
                self.position
                    .piece_at(mv.to())
                    .map(|piece| attack_value(piece.kind()))
                    .unwrap_or(0)
            };
            return 20_000_000 + victim * 100 - attacker;
        }
        if mv.is_promotion() {
            return 15_000_000 + promotion_value(mv.promotion());
        }
        if self.killers[0] == Some(mv) {
            return 10_000_000;
        }
        if self.killers[1] == Some(mv) {
            return 9_000_000;
        }
        let from = usize::from(mv.from().index());
        let to = usize::from(mv.to().index());
        history[self.side][from][to].min(5_000_000) as i32
    }
}

fn attack_value(kind: PieceKind) -> i32 {
    match kind {
        PieceKind::Pawn => 1,
        PieceKind::Knight | PieceKind::Bishop => 3,
        PieceKind::Rook => 5,
        PieceKind::Queen => 9,
        PieceKind::King => 10,
    }
}

fn promotion_value(promotion: Option<PieceKind>) -> i32 {
    match promotion {
        Some(PieceKind::Queen) => 900,
        Some(PieceKind::Rook) => 500,
        Some(PieceKind::Bishop) => 330,
        Some(PieceKind::Knight) => 320,
        _ => 0,
    }
}

fn color_index(color: Color) -> usize {
    match color {
        Color::White => 0,
        Color::Black => 1,
    }
}

fn repetition_count(path: &[u64]) -> u8 {
    let Some(&current) = path.last() else {
        return 0;
    };
    let mut count = 0u8;
    for &key in path.iter().rev() {
        if key == current {
            count = count.saturating_add(1);
            if count >= 5 {
                break;
            }
        }
    }
    count
}

/// Seed for the rolling fingerprint of repetition-relevant history.
const REPETITION_CONTEXT_SEED: u64 = 0xcbf2_9ce4_8422_2325;

/// Mixes one position key into a repetition-context fingerprint.
fn fold_repetition_context(state: u64, key: u64) -> u64 {
    let mut hash = state ^ key.wrapping_add(0x9e37_79b9_7f4a_7c15);
    hash = hash.rotate_left(27).wrapping_mul(0x3c79_ac49_2ba7_b653);
    hash = hash.wrapping_add(0x1c69_b3f7_4ac4_ae35);
    hash ^ (hash >> 31)
}

/// Fingerprints the history suffix that can affect repetition and move-count
/// results from the current position onward.
///
/// Only positions since the last irreversible (pawn or capture) move can ever
/// repeat, and the halfmove clock counts exactly those plies. Including the
/// current position, that suffix has at most `halfmove_clock + 1` keys. Two
/// nodes with the same position key, halfmove clock and suffix fingerprint have
/// identical future repetition and fifty-move possibilities for any line.
fn repetition_context_state(path: &[u64], halfmove_clock: u32) -> u64 {
    let wanted = usize::try_from(halfmove_clock)
        .unwrap_or(usize::MAX)
        .saturating_add(1);
    let start = path.len().saturating_sub(wanted);
    let relevant = &path[start..];
    let mut state = REPETITION_CONTEXT_SEED;
    for &key in relevant {
        state = fold_repetition_context(state, key);
    }
    state
}

fn score_to_tt(score: i32, ply: usize) -> i32 {
    if score > MATE_THRESHOLD {
        score + ply as i32
    } else if score < -MATE_THRESHOLD {
        score - ply as i32
    } else {
        score
    }
}

fn score_from_tt(score: i32, ply: usize) -> i32 {
    if score > MATE_THRESHOLD {
        score - ply as i32
    } else if score < -MATE_THRESHOLD {
        score + ply as i32
    } else {
        score
    }
}

fn score_to_protocol(score: i32) -> Score {
    if score > MATE_THRESHOLD {
        let plies = (MATE_SCORE - score).max(1);
        Score::Mate {
            moves: ((plies + 1) / 2) as i16,
        }
    } else if score < -MATE_THRESHOLD {
        let plies = (MATE_SCORE + score).max(1);
        Score::Mate {
            moves: -(((plies + 1) / 2) as i16),
        }
    } else {
        Score::Centipawns { cp: score }
    }
}

fn move_to_choice(mv: Move) -> MoveChoice {
    let promotion = mv.promotion().and_then(|kind| match kind {
        PieceKind::Queen => Some(PromotionPiece::Queen),
        PieceKind::Rook => Some(PromotionPiece::Rook),
        PieceKind::Bishop => Some(PromotionPiece::Bishop),
        PieceKind::Knight => Some(PromotionPiece::Knight),
        PieceKind::King | PieceKind::Pawn => None,
    });
    MoveChoice::new(mv.from().to_string(), mv.to().to_string(), promotion)
}

fn extract_pv(
    root: &Position,
    depth: u8,
    table: &TranspositionTable,
    generation: u32,
    root_context: u64,
) -> Vec<MoveChoice> {
    let mut variation = Vec::new();
    let mut position = root.clone();
    let mut context = root_context;
    for _ in 0..depth {
        let key = position.position_key();
        let Some(entry) = table.probe(key, generation) else {
            break;
        };
        if u32::from(entry.halfmove_clock) != position.halfmove_clock()
            || entry.repetition_context != context
        {
            break;
        }
        let Some(mv) = entry.best_move else {
            break;
        };
        if !position.is_legal(mv) {
            break;
        }
        variation.push(move_to_choice(mv));
        position = position.play_generated(mv);
        let child_key = position.position_key();
        context = if position.halfmove_clock() == 0 {
            fold_repetition_context(REPETITION_CONTEXT_SEED, child_key)
        } else {
            fold_repetition_context(context, child_key)
        };
    }
    variation
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::NeverCancel;

    struct FixedClock;

    impl Clock for FixedClock {
        fn now_ms(&self) -> u64 {
            0
        }
    }

    fn find_move(position: &Position, from: &str, to: &str) -> Move {
        position
            .legal_moves()
            .into_iter()
            .find(|mv| mv.from().to_string() == from && mv.to().to_string() == to)
            .unwrap_or_else(|| panic!("missing legal move {from}{to}"))
    }

    fn run_node_in_generation(
        position: &Position,
        path: Vec<u64>,
        table: &mut TranspositionTable,
        generation: u32,
        depth: u8,
        ply: usize,
    ) -> (i32, u64, u64) {
        let clock = FixedClock;
        let limits = ResolvedLimits {
            max_depth: depth.max(1),
            max_nodes: Some(10_000_000),
            soft_time_ms: None,
            hard_time_ms: None,
        };
        let root_context = repetition_context_state(&path, position.halfmove_clock());
        let mut searcher = Searcher::new(
            table,
            generation,
            &clock,
            &NeverCancel,
            0,
            limits,
            path,
            root_context,
        );
        let result = searcher.negamax(position, depth, ply, -INF, INF);
        (result.score, searcher.table_hits, searcher.table_stores)
    }

    fn run_node(
        position: &Position,
        path: Vec<u64>,
        table: &mut TranspositionTable,
        depth: u8,
        ply: usize,
    ) -> (i32, u64, u64) {
        let generation = table.begin_search();
        run_node_in_generation(position, path, table, generation, depth, ply)
    }

    #[test]
    fn repetition_context_tracks_only_relevant_history_suffix() {
        let first = [1, 2, 3, 4, 5, 6];
        let different_prefix_same_suffix = [99, 98, 3, 4, 5, 6];
        assert_eq!(
            repetition_context_state(&first, 2),
            repetition_context_state(&different_prefix_same_suffix, 2),
            "with halfmove 2 only the last three keys are relevant"
        );
        assert_ne!(
            repetition_context_state(&first, 4),
            repetition_context_state(&different_prefix_same_suffix, 4),
            "a longer reversible window includes the differing prefix"
        );
        assert_ne!(
            repetition_context_state(&first, 2),
            repetition_context_state(&[1, 2, 3, 4, 5, 7], 2)
        );
        assert_eq!(
            repetition_context_state(&first, 0),
            repetition_context_state(&[0, 0, 0, 6], 0),
            "an irreversible move resets the relevant history to the current key"
        );
    }

    #[test]
    fn claimable_draw_is_optional_for_winner_and_loser() {
        let winner = Position::from_fen("6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 100 60").unwrap();
        let key = winner.position_key();
        let mut table = TranspositionTable::new(0);
        let (score, _, _) = run_node(&winner, vec![key], &mut table, 1, 1);
        assert!(
            score > MATE_THRESHOLD,
            "winning side should decline the claim and play mate, got {score}"
        );

        let loser = Position::from_fen("7k/8/5K2/8/8/8/8/Q7 b - - 100 60").unwrap();
        let key = loser.position_key();
        let (score, _, _) = run_node(&loser, vec![key], &mut table, 1, 1);
        assert_eq!(score, 0, "losing side should prefer the claimable draw");

        let not_claimable = Position::from_fen("7k/8/5K2/8/8/8/8/Q7 b - - 99 60").unwrap();
        let key = not_claimable.position_key();
        let (score, _, _) = run_node(&not_claimable, vec![key], &mut table, 1, 1);
        assert!(
            score < 0,
            "without a claim the losing side remains lost, got {score}"
        );
    }

    #[test]
    fn automatic_draws_are_not_optional_and_checkmate_has_precedence() {
        let mut table = TranspositionTable::new(0);

        let winning_75 = Position::from_fen("6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 150 60").unwrap();
        let key = winning_75.position_key();
        let (score, _, _) = run_node(&winning_75, vec![key], &mut table, 1, 1);
        assert_eq!(
            score, 0,
            "75-move draw is automatic even with mate available"
        );

        let winning_fivefold =
            Position::from_fen("6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 8 60").unwrap();
        let key = winning_fivefold.position_key();
        let path = vec![key, 11, key, 22, key, 33, key, 44, key];
        let (score, _, _) = run_node(&winning_fivefold, path, &mut table, 1, 1);
        assert_eq!(
            score, 0,
            "fivefold repetition draw is automatic even with mate available"
        );

        let mated = Position::from_fen("3R2k1/5ppp/8/8/8/8/5PPP/6K1 b - - 150 60").unwrap();
        let key = mated.position_key();
        let (score, _, _) = run_node(&mated, vec![key], &mut table, 1, 1);
        assert!(
            score < -MATE_THRESHOLD,
            "checkmate takes precedence over automatic draw, got {score}"
        );
    }

    #[test]
    fn cached_bound_requires_matching_repetition_context() {
        let position = Position::from_fen("7k/8/5K2/8/8/8/8/Q7 b - - 4 60").unwrap();
        let key = position.position_key();
        let claimable_path = vec![key, 0x1111, key, 0x2222, key];
        let other_path = vec![0x3333, 0x4444, 0x1111, 0x2222, key];
        let claimable_context =
            repetition_context_state(&claimable_path, position.halfmove_clock());
        let other_context = repetition_context_state(&other_path, position.halfmove_clock());
        assert_ne!(claimable_context, other_context);

        let mut empty_table = TranspositionTable::new(0);
        let (claimable_score, _, _) =
            run_node(&position, claimable_path.clone(), &mut empty_table, 1, 1);
        let (other_score, _, _) = run_node(&position, other_path.clone(), &mut empty_table, 1, 1);
        assert_eq!(claimable_score, 0);
        assert!(
            other_score < 0,
            "the same position without the repetition claim is losing, got {other_score}"
        );

        let mut table = TranspositionTable::new(4096);
        let generation = table.begin_search();
        let sentinel = 123_456;
        assert!(table.store(
            key,
            4,
            sentinel,
            None,
            Bound::Exact,
            position.halfmove_clock(),
            other_context,
            generation,
        ));
        let (score, hits, _) = run_node_in_generation(
            &position,
            claimable_path.clone(),
            &mut table,
            generation,
            1,
            1,
        );
        assert_eq!(
            score, claimable_score,
            "a bound from another repetition context must not override the history-dependent result"
        );
        assert_eq!(hits, 1, "the entry was still probed for move ordering");

        assert!(table.store(
            key,
            4,
            sentinel,
            None,
            Bound::Exact,
            position.halfmove_clock(),
            claimable_context,
            generation,
        ));
        let (score, hits, _) =
            run_node_in_generation(&position, claimable_path, &mut table, generation, 1, 1);
        assert_eq!(score, sentinel);
        assert_eq!(hits, 1);
    }

    #[test]
    fn extract_pv_rejects_mismatched_context_and_halfmove_clock() {
        let position =
            Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
        let key = position.position_key();
        let root_context = repetition_context_state(&[key], position.halfmove_clock());
        let e2e4 = find_move(&position, "e2", "e4");
        let mut table = TranspositionTable::new(4096);
        let generation = table.begin_search();

        assert!(table.store(
            key,
            4,
            0,
            Some(e2e4),
            Bound::Exact,
            position.halfmove_clock(),
            root_context ^ 1,
            generation,
        ));
        assert!(
            extract_pv(&position, 4, &table, generation, root_context).is_empty(),
            "a legal move cached under another repetition context must not become the PV"
        );

        assert!(table.store(
            key,
            4,
            0,
            Some(e2e4),
            Bound::Exact,
            position.halfmove_clock() + 1,
            root_context,
            generation,
        ));
        assert!(
            extract_pv(&position, 4, &table, generation, root_context).is_empty(),
            "a legal move cached under another halfmove clock must not become the PV"
        );
    }

    #[test]
    fn extract_pv_follows_matching_context_and_updates_after_moves() {
        let start =
            Position::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
        let root_key = start.position_key();
        let root_context = repetition_context_state(&[root_key], start.halfmove_clock());

        // Reversible move: extend the existing context with the child key.
        let nf3 = find_move(&start, "g1", "f3");
        let after_nf3 = start.play(nf3).unwrap();
        assert_eq!(after_nf3.halfmove_clock(), 1);
        let nf3_key = after_nf3.position_key();
        let nf3_context = fold_repetition_context(root_context, nf3_key);
        let nf6 = find_move(&after_nf3, "g8", "f6");
        let mut table = TranspositionTable::new(4096);
        let generation = table.begin_search();
        assert!(table.store(
            root_key,
            2,
            0,
            Some(nf3),
            Bound::Exact,
            start.halfmove_clock(),
            root_context,
            generation,
        ));
        assert!(table.store(
            nf3_key,
            1,
            0,
            Some(nf6),
            Bound::Exact,
            after_nf3.halfmove_clock(),
            nf3_context,
            generation,
        ));
        let variation = extract_pv(&start, 2, &table, generation, root_context);
        assert_eq!(variation.len(), 2);
        assert_eq!(
            (variation[0].from.as_str(), variation[0].to.as_str()),
            ("g1", "f3")
        );
        assert_eq!(
            (variation[1].from.as_str(), variation[1].to.as_str()),
            ("g8", "f6")
        );

        assert!(table.store(
            nf3_key,
            1,
            0,
            Some(nf6),
            Bound::Exact,
            after_nf3.halfmove_clock(),
            root_context,
            generation,
        ));
        assert_eq!(
            extract_pv(&start, 2, &table, generation, root_context).len(),
            1,
            "the child entry must match the extended context"
        );

        // Irreversible move: reset the context to the child key alone.
        let e2e4 = find_move(&start, "e2", "e4");
        let after_e2e4 = start.play(e2e4).unwrap();
        assert_eq!(after_e2e4.halfmove_clock(), 0);
        let e2e4_key = after_e2e4.position_key();
        let reset_context = fold_repetition_context(REPETITION_CONTEXT_SEED, e2e4_key);
        assert_ne!(
            reset_context,
            fold_repetition_context(root_context, e2e4_key)
        );
        let e7e5 = find_move(&after_e2e4, "e7", "e5");
        let mut table = TranspositionTable::new(4096);
        let generation = table.begin_search();
        assert!(table.store(
            root_key,
            2,
            0,
            Some(e2e4),
            Bound::Exact,
            start.halfmove_clock(),
            root_context,
            generation,
        ));
        assert!(table.store(
            e2e4_key,
            1,
            0,
            Some(e7e5),
            Bound::Exact,
            after_e2e4.halfmove_clock(),
            reset_context,
            generation,
        ));
        let variation = extract_pv(&start, 2, &table, generation, root_context);
        assert_eq!(variation.len(), 2);
        assert_eq!(
            (variation[0].from.as_str(), variation[0].to.as_str()),
            ("e2", "e4")
        );
        assert_eq!(
            (variation[1].from.as_str(), variation[1].to.as_str()),
            ("e7", "e5")
        );

        assert!(table.store(
            e2e4_key,
            1,
            0,
            Some(e7e5),
            Bound::Exact,
            after_e2e4.halfmove_clock(),
            fold_repetition_context(root_context, e2e4_key),
            generation,
        ));
        assert_eq!(
            extract_pv(&start, 2, &table, generation, root_context).len(),
            1,
            "an irreversible move must reset rather than extend the context"
        );
    }

    #[test]
    fn repetition_count_stops_at_five() {
        let path = [9, 9, 9, 9, 9, 9];
        assert_eq!(repetition_count(&path), 5);
        assert_eq!(repetition_count(&[1, 2, 3]), 1);
        assert_eq!(repetition_count(&[]), 0);
    }

    #[test]
    fn mate_scores_adjust_to_and_from_the_table() {
        for ply in [0usize, 1, 5, 17] {
            let mating = MATE_SCORE - 7;
            let losing = -MATE_SCORE + 11;
            let stored_mating = score_to_tt(mating, ply);
            assert_eq!(score_from_tt(stored_mating, ply), mating);
            let stored_losing = score_to_tt(losing, ply);
            assert_eq!(score_from_tt(stored_losing, ply), losing);
            assert!(score_from_tt(stored_mating, 0) > MATE_THRESHOLD);
            assert!(score_from_tt(stored_losing, 0) < -MATE_THRESHOLD);
        }
        assert_eq!(score_to_protocol(MATE_SCORE - 1), Score::Mate { moves: 1 });
        assert_eq!(score_to_protocol(MATE_SCORE - 2), Score::Mate { moves: 1 });
        assert_eq!(score_to_protocol(MATE_SCORE - 3), Score::Mate { moves: 2 });
        assert_eq!(
            score_to_protocol(-MATE_SCORE + 2),
            Score::Mate { moves: -1 }
        );
        assert_eq!(
            score_to_protocol(-MATE_SCORE + 4),
            Score::Mate { moves: -2 }
        );
        assert_eq!(score_to_protocol(55), Score::Centipawns { cp: 55 });
    }
}
