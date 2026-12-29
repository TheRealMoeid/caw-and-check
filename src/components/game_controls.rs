//! Status banner, draw-claim controls, review notice and game actions.

use caw_and_check_core::game::{DrawClaim, GameStatus};
use leptos::prelude::*;

use crate::play::{PlayState, status_text};

/// Renders the live status, draw claims, review banner and action buttons.
#[component]
pub fn GameControls() -> impl IntoView {
    let state = expect_context::<PlayState>();

    let status_class = move || match state.displayed_status() {
        GameStatus::Ongoing { check: false } => "status-banner",
        GameStatus::Ongoing { check: true } => "status-banner status-banner--check",
        GameStatus::Checkmate { .. } => "status-banner status-banner--over",
        GameStatus::Stalemate | GameStatus::Draw(_) => "status-banner status-banner--draw",
    };
    let status_line = move || status_text(state.displayed_status(), state.displayed_side_to_move());

    let review_banner = move || {
        state.is_reviewing_history().then(|| {
            let ply = state.displayed_ply();
            let total = state.ply_count();
            let position_label = if ply == 0 {
                "the starting position".to_owned()
            } else {
                format!("move {ply} of {total}")
            };
            view! {
                <div class="review-banner" role="status">
                    <p>
                        <strong>"Reviewing history — read-only."</strong>
                        {format!(
                            " Showing {position_label}. Moves and takebacks are disabled until you return to the live position."
                        )}
                    </p>
                    <button
                        type="button"
                        class="button button--teal button--small"
                        on:click=move |_| state.return_to_live()
                    >
                        "Return to live"
                    </button>
                </div>
            }
        })
    };

    let draw_claims = move || {
        let claims = state.claimable_draws();
        (!claims.is_empty()).then(|| {
            let buttons = claims
                .into_iter()
                .map(|claim| {
                    let label = match claim {
                        DrawClaim::ThreefoldRepetition => "Claim draw · threefold repetition",
                        DrawClaim::FiftyMoveRule => "Claim draw · fifty-move rule",
                    };
                    view! {
                        <button
                            type="button"
                            class="button button--teal button--small"
                            on:click=move |_| state.claim_draw(claim)
                        >
                            {label}
                        </button>
                    }
                })
                .collect_view();
            view! {
                <div class="claim-bar" role="status">
                    <p class="claim-bar__text">
                        "A draw can be claimed in this position."
                    </p>
                    <div class="claim-bar__actions">{buttons}</div>
                </div>
            }
        })
    };

    let unrated = move || {
        state.is_unrated_practice().then(|| {
            view! {
                <span class="practice-badge" title="A takeback marked this local game as unrated practice">
                    "Unrated practice"
                </span>
            }
        })
    };

    let takeback_hint = move || {
        if state.is_reviewing_history() {
            "Return to the live position before taking back a move."
        } else if state.ply_count() == 0 {
            "There are no moves to take back yet."
        } else {
            "Take back the most recent live move after confirmation."
        }
    };

    view! {
        <section class="game-controls" aria-label="Game status and controls">
            {review_banner}
            <div class=status_class role="status" aria-live="polite">
                <p class="status-banner__text">{status_line}</p>
                <div class="status-banner__badges">
                    {move || {
                        matches!(
                            state.displayed_status(),
                            GameStatus::Checkmate { .. }
                                | GameStatus::Stalemate
                                | GameStatus::Draw(_)
                        )
                        .then(|| {
                            view! { <span class="panel__pill panel__pill--quiet">"Game over"</span> }
                        })
                    }}
                    {unrated}
                </div>
            </div>
            {draw_claims}
            <div class="game-actions">
                <button
                    type="button"
                    class="button button--ghost"
                    disabled=move || !state.can_take_back()
                    title=takeback_hint
                    on:click=move |_| state.request_takeback()
                >
                    "Take back move"
                </button>
                <button
                    type="button"
                    class="button button--ghost"
                    disabled=move || !state.can_new_game()
                    title="Clear the board and history and start a new local game"
                    on:click=move |_| state.request_new_game()
                >
                    "New local game"
                </button>
                <span class="game-actions__note">
                    {move || {
                        if state.is_unrated_practice() {
                            "Takebacks truncate live history and mark this game unrated practice."
                        } else {
                            "Two-sided local play · no clock, bot or saved games."
                        }
                    }}
                </span>
            </div>
        </section>
    }
}
