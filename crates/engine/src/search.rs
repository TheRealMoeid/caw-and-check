//! Iterative-deepening alpha-beta/PVS search with quiescence and a
//! transposition table.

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
    /// True if any searched line ended in a repetition/move-count draw whose
    /// value depends on the current path. Such results must not be cached.
    draw_affected: bool,
}

impl NodeResult {
    const fn new(score: i32, draw_affected: bool) -> Self {
        Self {
            score,
            draw_affected,
        }
    }

    const fn aborted() -> Self {
        Self::new(0, false)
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
    let mut searcher = Searcher::new(table, generation, clock, cancel, start_ms, limits, path);
    let outcome = searcher.run(position, root_moves.as_slice(), fallback);

    let elapsed_ms = searcher.sample_elapsed();
    let principal_variation = if outcome.stop_reason != SearchStopReason::TerminalPosition {
        extract_pv(
            position,
            outcome.completed_depth,
            searcher.table,
            generation,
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
    killers: Killers,
    history: History,
}

impl<'a> Searcher<'a> {
    fn new(
        table: &'a mut TranspositionTable,
        generation: u32,
        clock: &'a dyn Clock,
        cancel: &'a dyn CancellationToken,
        start_ms: u64,
        limits: ResolvedLimits,
        path: Vec<u64>,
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
            killers: [[None; 2]; MAX_SEARCH_PLY],
            history: [[[0; 64]; 64]; 2],
        }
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

    fn is_draw_condition(&self, position: &Position) -> bool {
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
            let mut iter_draw_affected = false;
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
                self.path.push(child.position_key());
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
                self.path.pop();
                if self.stopped.is_some() {
                    break;
                }
                iter_draw_affected |= result.draw_affected;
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
            if !iter_draw_affected
                && self.table.store(
                    root_key,
                    depth,
                    best_iter_score,
                    Some(best_iter_move),
                    Bound::Exact,
                    root_halfmove,
                    self.generation,
                )
            {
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
            return NodeResult::new(evaluate(position), false);
        }

        if self.is_draw_condition(position) {
            if position.is_check() {
                let legal = position.legal_moves_list();
                if legal.is_empty() {
                    return NodeResult::new(-MATE_SCORE + ply as i32, false);
                }
            }
            return NodeResult::new(0, true);
        }
        if position.is_insufficient_material() {
            return NodeResult::new(0, false);
        }

        let key = position.position_key();
        let halfmove = position.halfmove_clock();
        let mut tt_move = None;
        if let Some(entry) = self.table.probe(key, self.generation) {
            self.table_hits += 1;
            tt_move = entry.best_move;
            if u32::from(entry.halfmove_clock) == halfmove && entry.depth >= depth {
                let score = score_from_tt(entry.score, ply);
                let cutoff = match entry.bound {
                    Bound::Exact => Some(score),
                    Bound::Lower if score >= beta => Some(score),
                    Bound::Upper if score <= alpha => Some(score),
                    Bound::Lower | Bound::Upper => None,
                };
                if let Some(score) = cutoff {
                    return NodeResult::new(score, false);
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
            return NodeResult::new(score, false);
        }

        let alpha_orig = alpha;
        let side = color_index(position.side_to_move());
        let killers = self.killers[ply];
        let mut picker = MovePicker::new(&moves, position, tt_move, killers, side, false);
        let mut best_score = -INF;
        let mut best_move = None;
        let mut draw_affected = false;
        let mut move_index = 0usize;

        while let Some(mv) = picker.next(&self.history) {
            let child = position.play_generated(mv);
            self.path.push(child.position_key());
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
            self.path.pop();
            if self.stopped.is_some() {
                return NodeResult::aborted();
            }
            draw_affected |= result.draw_affected;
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
        if !draw_affected {
            let bound = if best_score <= alpha_orig {
                Bound::Upper
            } else if best_score >= beta {
                Bound::Lower
            } else {
                Bound::Exact
            };
            if self.table.store(
                key,
                depth,
                score_to_tt(best_score, ply),
                best_move,
                bound,
                halfmove,
                self.generation,
            ) {
                self.table_stores += 1;
            }
        }
        NodeResult::new(best_score, draw_affected)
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
            return NodeResult::new(evaluate(position), false);
        }

        if self.is_draw_condition(position) {
            if position.is_check() {
                let legal = position.legal_moves_list();
                if legal.is_empty() {
                    return NodeResult::new(-MATE_SCORE + ply as i32, false);
                }
            }
            return NodeResult::new(0, true);
        }
        if position.is_insufficient_material() {
            return NodeResult::new(0, false);
        }

        let in_check = position.is_check();
        let moves = position.legal_moves_list();
        if moves.is_empty() {
            let score = if in_check {
                -MATE_SCORE + ply as i32
            } else {
                0
            };
            return NodeResult::new(score, false);
        }

        let stand_pat = if in_check { -INF } else { evaluate(position) };
        let mut best_score = stand_pat;
        if !in_check {
            if stand_pat >= beta {
                return NodeResult::new(stand_pat, false);
            }
            if stand_pat > alpha {
                alpha = stand_pat;
            }
        }

        let side = color_index(position.side_to_move());
        let mut picker = MovePicker::new(&moves, position, None, [None, None], side, !in_check);
        let mut draw_affected = false;
        while let Some(mv) = picker.next(&self.history) {
            let child = position.play_generated(mv);
            self.path.push(child.position_key());
            let result = self.quiescence(&child, ply + 1, -beta, -alpha);
            self.path.pop();
            if self.stopped.is_some() {
                return NodeResult::aborted();
            }
            draw_affected |= result.draw_affected;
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
        NodeResult::new(best_score, draw_affected)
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
) -> Vec<MoveChoice> {
    let mut variation = Vec::new();
    let mut position = root.clone();
    for _ in 0..depth {
        let key = position.position_key();
        let Some(entry) = table.probe(key, generation) else {
            break;
        };
        let Some(mv) = entry.best_move else {
            break;
        };
        if !position.is_legal(mv) {
            break;
        }
        variation.push(move_to_choice(mv));
        position = position.play_generated(mv);
    }
    variation
}

#[cfg(test)]
mod tests {
    use super::*;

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
