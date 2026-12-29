//! Player strips above and below the board.
//!
//! Both sides are local humans in this milestone. Avatars reuse the vendored
//! Sahne knight SVG through [`Piece::asset_path`]; no new chess artwork is
//! introduced here.

use caw_and_check_core::game::GameStatus;
use caw_and_check_core::pieces::{ACTIVE_PIECE_SET, Color, Piece, PieceKind};
use leptos::prelude::*;

use crate::play::PlayState;

/// Renders one side's name, local-practice role and turn indicator.
#[component]
pub fn PlayerStrip(
    /// Side of the board this strip describes.
    side: Color,
) -> impl IntoView {
    let state = expect_context::<PlayState>();
    let avatar = Piece::new(side, PieceKind::Knight).asset_path(ACTIVE_PIECE_SET);
    let is_black = side == Color::Black;
    let strip_class = if is_black {
        "player-strip player-strip--opponent"
    } else {
        "player-strip player-strip--you"
    };
    let avatar_class = if is_black {
        "player-chip__avatar player-chip__avatar--piece player-chip__avatar--black"
    } else {
        "player-chip__avatar player-chip__avatar--piece player-chip__avatar--white"
    };
    let meta = if is_black {
        "Local opponent · top of the board"
    } else {
        "Local player · bottom of the board"
    };

    let is_turn = move || {
        matches!(state.displayed_status(), GameStatus::Ongoing { .. })
            && state.displayed_side_to_move() == side
    };
    let strip_class = move || {
        if is_turn() {
            format!("{strip_class} player-strip--active")
        } else {
            strip_class.to_owned()
        }
    };
    let badge_text = move || {
        if state.displayed_status().is_over() {
            "Final"
        } else if is_turn() {
            "To move"
        } else {
            "Waiting"
        }
    };
    let badge_class = move || {
        if is_turn() {
            "rating-badge rating-badge--turn"
        } else {
            "rating-badge rating-badge--muted"
        }
    };

    view! {
        <div class=strip_class>
            <div class="player-chip">
                <span class=avatar_class>
                    <img src=avatar alt="" draggable="false" />
                </span>
                <span class="player-chip__copy">
                    <span class="player-chip__name">{side.label()}</span>
                    <span class="player-chip__meta">{meta}</span>
                </span>
            </div>
            <span class=badge_class>{badge_text}</span>
        </div>
    }
}
