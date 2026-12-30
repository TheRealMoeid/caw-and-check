//! Browser-side play controller and display helpers.
//!
//! Live game state and the review cursor are intentionally separate reactive
//! signals. Board interaction only ever reads or mutates the live game when the
//! cursor is at the live ply; review navigation changes only the cursor.

use caw_and_check_core::game::{DrawClaim, Game, GameStatus};
use caw_and_check_core::pieces::{Color, Piece, PieceKind};
use caw_and_check_core::position::{Move, Position, Square};
use caw_and_check_core::review::ReviewCursor;
use leptos::prelude::*;

/// A destructive action that needs explicit confirmation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmAction {
    /// Remove the most recent live move and mark the game unrated practice.
    TakeBack,
    /// Clear the live game and history and return to the starting position.
    NewGame,
}

/// A pending promotion choice created by a pawn reaching the last rank.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromotionPrompt {
    to: Square,
    color: Color,
    moves: Vec<Move>,
}

impl PromotionPrompt {
    /// Destination square of the promoting pawn.
    pub fn to(&self) -> Square {
        self.to
    }

    /// Color of the promoting pawn.
    pub fn color(&self) -> Color {
        self.color
    }

    /// Finds the legal promotion move for a chosen piece kind.
    pub fn move_for(&self, kind: PieceKind) -> Option<Move> {
        self.moves
            .iter()
            .copied()
            .find(|candidate| candidate.promotion() == Some(kind))
    }
}

/// One move in the rendered move list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveListEntry {
    /// Ply index after this move (1-based).
    pub ply: usize,
    /// Fullmove number shown beside White's move.
    pub number: usize,
    /// Side that played the move.
    pub side: Color,
    /// Standard Algebraic Notation.
    pub san: String,
}

impl MoveListEntry {
    /// Accessible button label for jumping to this ply.
    pub fn accessible_label(&self) -> String {
        format!("Move {}, {}: {}", self.number, self.side.label(), self.san)
    }
}

/// One numbered row of the move list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveListRow {
    /// Fullmove number.
    pub number: usize,
    /// White's move, if played.
    pub white: Option<MoveListEntry>,
    /// Black's reply, if played.
    pub black: Option<MoveListEntry>,
}

/// The single roving-tabindex square focused when a fresh board mounts.
///
/// `a8` is the first square in DOM/reading order because Black is rendered at
/// the top of the board.
fn initial_active_square() -> Square {
    Square::from_name("a8").expect("a8 is a valid square")
}

/// Reactive play state shared by the board, controls and side panel.
#[derive(Clone, Copy)]
pub struct PlayState {
    game: RwSignal<Game>,
    cursor: RwSignal<ReviewCursor>,
    selected: RwSignal<Option<Square>>,
    active_square: RwSignal<Square>,
    promotion: RwSignal<Option<PromotionPrompt>>,
    confirm: RwSignal<Option<ConfirmAction>>,
    about_open: RwSignal<bool>,
}

impl Default for PlayState {
    fn default() -> Self {
        Self::new()
    }
}

impl PlayState {
    /// Creates fresh live-game, review-cursor and modal signals.
    pub fn new() -> Self {
        let game = Game::new();
        let cursor = ReviewCursor::at_live(&game);
        Self {
            game: RwSignal::new(game),
            cursor: RwSignal::new(cursor),
            selected: RwSignal::new(None),
            active_square: RwSignal::new(initial_active_square()),
            promotion: RwSignal::new(None),
            confirm: RwSignal::new(None),
            about_open: RwSignal::new(false),
        }
    }

    /// The ply currently shown on the board.
    pub fn displayed_ply(&self) -> usize {
        self.game
            .with(|game| self.cursor.with(|cursor| cursor.clamped_ply(game)))
    }

    /// Number of plies in the live game.
    pub fn ply_count(&self) -> usize {
        self.game.with(Game::ply_count)
    }

    /// Whether the review cursor is away from the live position.
    pub fn is_reviewing_history(&self) -> bool {
        self.game
            .with(|game| self.cursor.with(|cursor| !cursor.is_live(game)))
    }

    /// The piece on `square` in the displayed position.
    pub fn displayed_piece_at(&self, square: Square) -> Option<Piece> {
        self.game.with(|game| {
            let ply = self.cursor.with(|cursor| cursor.clamped_ply(game));
            game.position_at(ply)
                .and_then(|position| position.piece_at(square))
        })
    }

    /// The full FEN of the displayed position.
    pub fn displayed_fen(&self) -> String {
        self.game
            .with(|game| self.cursor.with(|cursor| cursor.position(game).fen()))
    }

    /// The status of the displayed position.
    pub fn displayed_status(&self) -> GameStatus {
        self.game
            .with(|game| self.cursor.with(|cursor| cursor.status(game)))
    }

    /// The side to move in the displayed position.
    pub fn displayed_side_to_move(&self) -> Color {
        self.game.with(|game| {
            self.cursor
                .with(|cursor| cursor.position(game).side_to_move())
        })
    }

    /// The displayed position as an owned value.
    pub fn displayed_position(&self) -> Position {
        self.game
            .with(|game| self.cursor.with(|cursor| cursor.position(game).clone()))
    }

    /// The move that led to the displayed position, if any.
    pub fn displayed_last_move(&self) -> Option<(Square, Square)> {
        self.game.with(|game| {
            let ply = self.cursor.with(|cursor| cursor.clamped_ply(game));
            game.record_at(ply)
                .map(|record| (record.mv().from(), record.mv().to()))
        })
    }

    /// The square of the checked king in the displayed position, if any.
    ///
    /// Both an ongoing check and checkmate highlight the king of the side to
    /// move, which is the side that is in check or checkmated.
    pub fn displayed_check_square(&self) -> Option<Square> {
        let status = self.displayed_status();
        if !matches!(
            status,
            GameStatus::Ongoing { check: true } | GameStatus::Checkmate { .. }
        ) {
            return None;
        }
        let position = self.displayed_position();
        position.king_square(position.side_to_move())
    }

    /// The status of the live game, independent of the review cursor.
    pub fn live_status(&self) -> GameStatus {
        self.game.with(Game::status)
    }

    /// Whether a takeback has marked the live game as unrated practice.
    pub fn is_unrated_practice(&self) -> bool {
        self.game.with(Game::is_unrated_practice)
    }

    /// Whether the board may be interacted with right now.
    pub fn is_board_interactive(&self) -> bool {
        !self.is_reviewing_history()
            && !self.live_status().is_over()
            && !self.promotion.with(Option::is_some)
    }

    /// The selected square for the current live selection.
    pub fn selected_square(&self) -> Option<Square> {
        self.selected.get()
    }

    /// The board square with the roving tab stop and tracked focus.
    pub fn active_square(&self) -> Square {
        self.active_square.get()
    }

    /// Updates the board's roving tab stop and tracked focus square.
    pub fn set_active_square(&self, square: Square) {
        self.active_square.set(square);
    }

    /// Unique legal destinations and capture flags from the selected square.
    pub fn legal_target_hints(&self) -> Vec<(Square, bool)> {
        if !self.is_board_interactive() {
            return Vec::new();
        }
        let Some(from) = self.selected.get() else {
            return Vec::new();
        };
        self.game.with(|game| {
            let mut hints: Vec<(Square, bool)> = Vec::new();
            for candidate in game.legal_moves_from(from) {
                let to = candidate.to();
                if let Some((_, capture)) = hints.iter_mut().find(|(square, _)| *square == to) {
                    *capture |= candidate.is_capture();
                } else {
                    hints.push((to, candidate.is_capture()));
                }
            }
            hints
        })
    }

    /// Currently available draw claims, only while viewing the live game.
    pub fn claimable_draws(&self) -> Vec<DrawClaim> {
        if self.is_reviewing_history() {
            return Vec::new();
        }
        self.game.with(Game::claimable_draws)
    }

    /// Whether a live move can currently be taken back.
    pub fn can_take_back(&self) -> bool {
        !self.is_reviewing_history() && self.ply_count() > 0
    }

    /// Whether a new-game reset would change anything.
    pub fn can_new_game(&self) -> bool {
        self.game.with(|game| {
            game.ply_count() > 0 || game.status().is_over() || game.is_unrated_practice()
        })
    }

    /// The snapshot of the pending promotion, if any.
    pub fn promotion_prompt(&self) -> Option<PromotionPrompt> {
        self.promotion.get()
    }

    /// The pending confirmation, if any.
    pub fn pending_confirm(&self) -> Option<ConfirmAction> {
        self.confirm.get()
    }

    /// Whether the About and licenses dialog is open.
    pub fn is_about_open(&self) -> bool {
        self.about_open.get()
    }

    /// The SAN of the most recent live move, if any.
    pub fn last_live_move_san(&self) -> Option<String> {
        self.game
            .with(|game| game.records().last().map(|record| record.san().to_owned()))
    }

    /// The move list grouped into numbered rows for rendering.
    pub fn move_rows(&self) -> Vec<MoveListRow> {
        self.game.with(|game| {
            let mut rows: Vec<MoveListRow> = Vec::new();
            for (index, record) in game.records().iter().enumerate() {
                let entry = MoveListEntry {
                    ply: index + 1,
                    number: index / 2 + 1,
                    side: record.side(),
                    san: record.san().to_owned(),
                };
                if index % 2 == 0 {
                    rows.push(MoveListRow {
                        number: entry.number,
                        white: Some(entry),
                        black: None,
                    });
                } else if let Some(row) = rows.last_mut() {
                    row.black = Some(entry);
                }
            }
            rows
        })
    }

    /// Handles a click or keyboard activation on a board square.
    pub fn square_clicked(&self, square: Square) {
        self.active_square.set(square);
        if !self.is_board_interactive() {
            return;
        }

        let game = self.game.get_untracked();
        let side = game.side_to_move();
        let clicked_piece = game.position().piece_at(square);
        let selected = self.selected.get_untracked();

        if let Some(from) = selected {
            let candidates = game.moves_to(from, square);
            if !candidates.is_empty() {
                if candidates.iter().any(|candidate| candidate.is_promotion()) {
                    self.promotion.set(Some(PromotionPrompt {
                        to: square,
                        color: side,
                        moves: candidates,
                    }));
                } else if let Some(candidate) = candidates.first().copied() {
                    self.play_live_move(candidate);
                }
                return;
            }

            if clicked_piece.is_some_and(|piece| piece.color() == side) {
                if selected == Some(square) || game.legal_moves_from(square).is_empty() {
                    self.selected.set(None);
                } else {
                    self.selected.set(Some(square));
                }
            } else {
                self.selected.set(None);
            }
            return;
        }

        if let Some(piece) = clicked_piece {
            if piece.color() == side && !game.legal_moves_from(square).is_empty() {
                self.selected.set(Some(square));
            } else {
                self.selected.set(None);
            }
        } else {
            self.selected.set(None);
        }
    }

    /// Completes a pending promotion with the chosen piece kind.
    pub fn choose_promotion(&self, kind: PieceKind) {
        let candidate = self
            .promotion
            .with_untracked(|prompt| prompt.as_ref().and_then(|prompt| prompt.move_for(kind)));
        if let Some(candidate) = candidate {
            self.play_live_move(candidate);
        } else {
            self.cancel_promotion();
        }
    }

    /// Dismisses a pending promotion and clears the selection.
    ///
    /// The pending destination becomes the active board square so focus can
    /// return there without changing the game.
    pub fn cancel_promotion(&self) {
        if let Some(prompt) = self.promotion.get_untracked() {
            self.active_square.set(prompt.to());
        }
        self.promotion.set(None);
        self.selected.set(None);
    }

    /// Moves the review cursor to a clamped ply without touching live state.
    pub fn go_to_ply(&self, ply: usize) {
        let clamped = self.game.with_untracked(|game| ply.min(game.ply_count()));
        self.cursor.set(ReviewCursor::at(clamped));
        self.selected.set(None);
        self.promotion.set(None);
    }

    /// Moves the review cursor to the initial position.
    pub fn go_to_first(&self) {
        self.go_to_ply(0);
    }

    /// Moves the review cursor one ply earlier.
    pub fn go_to_previous(&self) {
        let current = self.displayed_ply();
        self.go_to_ply(current.saturating_sub(1));
    }

    /// Moves the review cursor one ply later.
    pub fn go_to_next(&self) {
        let current = self.displayed_ply();
        self.go_to_ply(current.saturating_add(1));
    }

    /// Returns the review cursor to the live position.
    pub fn return_to_live(&self) {
        let live = self.game.with_untracked(|game| game.ply_count());
        self.go_to_ply(live);
    }

    /// Claims an available draw in the live game.
    pub fn claim_draw(&self, claim: DrawClaim) {
        if self.is_reviewing_history() {
            return;
        }
        let _ = self.game.try_update(|game| {
            let _ = game.claim_draw(claim);
        });
        self.selected.set(None);
        self.promotion.set(None);
    }

    /// Opens the confirmation dialog for taking back the last live move.
    pub fn request_takeback(&self) {
        if self.can_take_back() {
            self.confirm.set(Some(ConfirmAction::TakeBack));
        }
    }

    /// Opens the confirmation dialog for a new local game when needed.
    pub fn request_new_game(&self) {
        if self.can_new_game() {
            self.confirm.set(Some(ConfirmAction::NewGame));
        }
    }

    /// Takes back the last live move after confirmation.
    pub fn confirm_takeback(&self) {
        if self.is_reviewing_history() {
            self.confirm.set(None);
            return;
        }
        let removed = self
            .game
            .try_update(|game| game.take_back().is_some())
            .unwrap_or(false);
        if removed {
            let live = self.game.with_untracked(|game| game.ply_count());
            self.cursor.set(ReviewCursor::at(live));
        }
        self.selected.set(None);
        self.promotion.set(None);
        self.confirm.set(None);
    }

    /// Resets the live game and review cursor to a fresh local game.
    pub fn confirm_new_game(&self) {
        self.game.update(|game| *game = Game::new());
        self.cursor.set(ReviewCursor::at(0));
        self.selected.set(None);
        self.active_square.set(initial_active_square());
        self.promotion.set(None);
        self.confirm.set(None);
    }

    /// Dismisses any pending confirmation.
    pub fn cancel_confirm(&self) {
        self.confirm.set(None);
    }

    /// Opens the About and licenses dialog.
    pub fn open_about(&self) {
        self.about_open.set(true);
    }

    /// Closes the About and licenses dialog.
    pub fn close_about(&self) {
        self.about_open.set(false);
    }

    fn play_live_move(&self, mv: Move) {
        let outcome = self.game.try_update(|game| match game.play(mv) {
            Ok(_) => Ok(game.ply_count()),
            Err(error) => Err(error),
        });
        if let Some(Ok(ply)) = outcome {
            self.cursor.set(ReviewCursor::at(ply));
            self.active_square.set(mv.to());
        }
        self.selected.set(None);
        self.promotion.set(None);
    }
}

/// Human-readable status line for a game status and side to move.
pub fn status_text(status: GameStatus, side_to_move: Color) -> String {
    match status {
        GameStatus::Ongoing { check: false } => format!("{} to move", side_to_move.label()),
        GameStatus::Ongoing { check: true } => {
            format!("{} to move — in check", side_to_move.label())
        }
        GameStatus::Checkmate { winner } => format!("Checkmate — {} wins", winner.label()),
        GameStatus::Stalemate => "Draw — stalemate".to_owned(),
        GameStatus::Draw(reason) => format!("Draw — {}", reason.label()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use caw_and_check_core::game::DrawReason;

    fn with_state<T>(test: impl FnOnce(PlayState) -> T) -> T {
        let owner = Owner::new();
        owner.with(|| test(PlayState::new()))
    }

    fn square(name: &str) -> Square {
        Square::from_name(name).expect("test square name should be valid")
    }

    #[test]
    fn selecting_and_moving_updates_live_game_and_cursor() {
        with_state(|state| {
            state.square_clicked(square("e2"));
            assert_eq!(state.selected_square(), Some(square("e2")));
            assert!(state.legal_target_hints().contains(&(square("e4"), false)));

            state.square_clicked(square("e4"));
            assert_eq!(state.ply_count(), 1);
            assert_eq!(state.displayed_ply(), 1);
            assert_eq!(state.selected_square(), None);
            assert!(!state.is_reviewing_history());
            assert_eq!(
                state.displayed_fen(),
                "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
            );
        });
    }

    #[test]
    fn review_navigation_is_read_only_and_does_not_touch_live_game() {
        with_state(|state| {
            state.square_clicked(square("e2"));
            state.square_clicked(square("e4"));
            let live_fen = state.displayed_fen();

            state.go_to_previous();
            assert_eq!(state.displayed_ply(), 0);
            assert!(state.is_reviewing_history());
            assert_eq!(
                state.displayed_fen(),
                "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
            );

            state.square_clicked(square("e2"));
            assert_eq!(state.selected_square(), None);
            assert_eq!(state.ply_count(), 1);
            assert!(state.claimable_draws().is_empty());
            assert!(!state.can_take_back());

            state.return_to_live();
            assert!(!state.is_reviewing_history());
            assert_eq!(state.displayed_fen(), live_fen);
            assert_eq!(state.displayed_ply(), 1);
        });
    }

    #[test]
    fn active_square_tracks_focus_moves_review_and_reset() {
        with_state(|state| {
            assert_eq!(state.active_square(), square("a8"));

            state.set_active_square(square("b6"));
            assert_eq!(state.active_square(), square("b6"));

            state.square_clicked(square("e2"));
            assert_eq!(state.active_square(), square("e2"));

            state.square_clicked(square("e4"));
            assert_eq!(state.active_square(), square("e4"));

            state.go_to_previous();
            assert_eq!(state.active_square(), square("e4"));
            state.square_clicked(square("d2"));
            assert_eq!(state.active_square(), square("d2"));
            assert_eq!(state.selected_square(), None);
            assert_eq!(state.displayed_ply(), 0);

            state.return_to_live();
            assert_eq!(state.active_square(), square("d2"));

            state.request_takeback();
            state.confirm_takeback();
            assert_eq!(state.active_square(), square("d2"));

            state.confirm_new_game();
            assert_eq!(state.active_square(), square("a8"));
        });
    }

    #[test]
    fn promotion_requires_an_explicit_choice() {
        with_state(|state| {
            state.confirm_new_game();
            state.game.update(|game| {
                *game = Game::from_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1").expect("valid test FEN");
            });
            state.cursor.set(ReviewCursor::at(0));

            state.square_clicked(square("a7"));
            assert_eq!(state.active_square(), square("a7"));
            state.square_clicked(square("a8"));

            assert_eq!(state.ply_count(), 0);
            assert_eq!(
                state.promotion_prompt().map(|prompt| prompt.to()),
                Some(square("a8"))
            );
            assert_eq!(state.active_square(), square("a8"));
            assert!(!state.is_board_interactive());

            state.choose_promotion(PieceKind::Knight);
            assert_eq!(state.promotion_prompt(), None);
            assert_eq!(state.ply_count(), 1);
            assert_eq!(state.active_square(), square("a8"));
            assert_eq!(state.last_live_move_san().as_deref(), Some("a8=N"));
        });
    }

    #[test]
    fn cancelling_promotion_restores_destination_without_playing_the_move() {
        with_state(|state| {
            let fen = "4k3/P7/8/8/8/8/8/4K3 w - - 0 1";
            state.game.update(|game| {
                *game = Game::from_fen(fen).expect("valid test FEN");
            });
            state.cursor.set(ReviewCursor::at(0));

            state.square_clicked(square("a7"));
            state.square_clicked(square("a8"));
            assert!(state.promotion_prompt().is_some());

            state.set_active_square(square("e4"));
            state.cancel_promotion();

            assert_eq!(state.promotion_prompt(), None);
            assert_eq!(state.selected_square(), None);
            assert_eq!(state.active_square(), square("a8"));
            assert_eq!(state.ply_count(), 0);
            assert!(state.is_board_interactive());
            assert_eq!(state.displayed_fen(), fen);
        });
    }

    #[test]
    fn check_square_highlights_the_king_in_check_and_checkmate() {
        with_state(|state| {
            assert_eq!(state.displayed_check_square(), None);

            state.game.update(|game| {
                *game = Game::from_fen("4k3/8/8/8/8/8/4R3/4K3 b - - 0 1").expect("valid test FEN");
            });
            state.cursor.set(ReviewCursor::at(0));
            assert!(matches!(
                state.displayed_status(),
                GameStatus::Ongoing { check: true }
            ));
            assert_eq!(state.displayed_check_square(), Some(square("e8")));

            state.game.update(|game| {
                *game = Game::from_fen("7k/6Q1/5K2/8/8/8/8/8 b - - 0 1").expect("valid test FEN");
            });
            state.cursor.set(ReviewCursor::at(0));
            assert_eq!(
                state.displayed_status(),
                GameStatus::Checkmate {
                    winner: Color::White
                }
            );
            assert_eq!(state.displayed_check_square(), Some(square("h8")));
        });
    }

    #[test]
    fn takeback_requires_confirmation_and_marks_unrated_practice() {
        with_state(|state| {
            state.square_clicked(square("e2"));
            state.square_clicked(square("e4"));
            assert!(!state.is_unrated_practice());

            state.request_takeback();
            assert_eq!(state.pending_confirm(), Some(ConfirmAction::TakeBack));
            state.cancel_confirm();
            assert_eq!(state.pending_confirm(), None);
            assert_eq!(state.ply_count(), 1);

            state.request_takeback();
            state.confirm_takeback();
            assert_eq!(state.ply_count(), 0);
            assert_eq!(state.pending_confirm(), None);
            assert!(state.is_unrated_practice());
            assert_eq!(
                state.displayed_fen(),
                "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
            );
        });
    }

    #[test]
    fn status_text_covers_ongoing_checkmate_and_draw_states() {
        assert_eq!(
            status_text(GameStatus::Ongoing { check: false }, Color::White),
            "White to move"
        );
        assert_eq!(
            status_text(GameStatus::Ongoing { check: true }, Color::Black),
            "Black to move — in check"
        );
        assert_eq!(
            status_text(
                GameStatus::Checkmate {
                    winner: Color::White
                },
                Color::Black
            ),
            "Checkmate — White wins"
        );
        assert_eq!(
            status_text(GameStatus::Stalemate, Color::White),
            "Draw — stalemate"
        );
        assert_eq!(
            status_text(
                GameStatus::Draw(DrawReason::InsufficientMaterial),
                Color::White
            ),
            "Draw — insufficient material"
        );
    }
}
