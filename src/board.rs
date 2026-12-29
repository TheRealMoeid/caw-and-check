//! Interactive chessboard rendered from the live game or review snapshot.
//!
//! Squares are buttons in an accessible grid. Piece art is always requested
//! through [`Piece::asset_path`] with the active Sahne set; no filenames are
//! hard-coded here.

use caw_and_check_core::pieces::{ACTIVE_PIECE_SET, PROMOTION_CHOICES, Piece, PieceKind};
use caw_and_check_core::position::Square;
use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, window};

use crate::play::PlayState;

/// Files in left-to-right order from White's perspective.
pub const FILES: [char; 8] = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'];

/// Renders the interactive chessboard and promotion picker.
///
/// Board interaction is live only when the review cursor points at the live
/// ply and the game is still in progress. Historical review remains readable
/// and keyboard navigable, but moves and selections are ignored.
#[component]
pub fn ChessBoard() -> impl IntoView {
    let state = expect_context::<PlayState>();
    let legal_targets = Memo::new(move |_| state.legal_target_hints());
    let mut rows = Vec::with_capacity(8);

    // White is at the bottom of the screen, so render rank 8 first.
    for rank in (0u8..8).rev() {
        let mut squares = Vec::with_capacity(8);
        for file in 0u8..8 {
            let square =
                Square::from_coords(file, rank).expect("board coordinates are always within 0..8");
            let tone_class = if (rank + file) % 2 == 1 {
                "square--light"
            } else {
                "square--dark"
            };
            let file_label = (rank == 0).then(|| FILES[usize::from(file)].to_string());
            let rank_label = (file == 0).then(|| (rank + 1).to_string());

            let is_selected = move || state.selected_square() == Some(square);
            let is_target =
                move || legal_targets.with(|hints| hints.iter().any(|(to, _)| *to == square));
            let is_capture_target = move || {
                legal_targets
                    .with(|hints| hints.iter().any(|(to, capture)| *to == square && *capture))
            };
            let is_last_move = move || {
                state
                    .displayed_last_move()
                    .is_some_and(|(from, to)| from == square || to == square)
            };
            let is_check = move || state.displayed_check_square() == Some(square);
            let is_interactive = move || state.is_board_interactive();
            let is_review = move || state.is_reviewing_history();

            let square_class = move || {
                let mut classes = String::from("square ");
                classes.push_str(tone_class);
                if is_selected() {
                    classes.push_str(" square--selected");
                }
                if is_target() {
                    classes.push_str(" square--target");
                }
                if is_capture_target() {
                    classes.push_str(" square--capture");
                }
                if is_last_move() {
                    classes.push_str(" square--last");
                }
                if is_check() {
                    classes.push_str(" square--check");
                }
                if is_review() {
                    classes.push_str(" square--read-only");
                }
                classes
            };

            let label = move || {
                let mut text = match state.displayed_piece_at(square) {
                    Some(piece) => format!("{square}, {piece}"),
                    None => format!("{square}, empty"),
                };
                if is_selected() {
                    text.push_str(", selected");
                }
                if is_capture_target() {
                    text.push_str(", legal capture");
                } else if is_target() {
                    text.push_str(", legal move");
                }
                if is_check() {
                    text.push_str(", king in check");
                }
                if is_review() {
                    text.push_str(", read-only review");
                }
                text
            };

            let on_keydown = move |event: KeyboardEvent| {
                let delta = match event.key().as_str() {
                    "ArrowUp" => Some((0i8, 1i8)),
                    "ArrowDown" => Some((0, -1)),
                    "ArrowLeft" => Some((-1, 0)),
                    "ArrowRight" => Some((1, 0)),
                    _ => None,
                };
                let Some((file_delta, rank_delta)) = delta else {
                    return;
                };
                event.prevent_default();
                let target_file = (i8::try_from(file).unwrap_or(0) + file_delta).clamp(0, 7) as u8;
                let target_rank = (i8::try_from(rank).unwrap_or(0) + rank_delta).clamp(0, 7) as u8;
                let Some(target) = Square::from_coords(target_file, target_rank) else {
                    return;
                };
                let target_id = format!("square-{target}");
                if let Some(element) = window()
                    .and_then(|window| window.document())
                    .and_then(|document| document.get_element_by_id(&target_id))
                    .and_then(|element| element.dyn_ref::<HtmlElement>().cloned())
                {
                    let _ = element.focus();
                }
            };

            let piece = move || state.displayed_piece_at(square);

            squares.push(view! {
                <button
                    type="button"
                    class=square_class
                    id=format!("square-{square}")
                    data-square=square.to_string()
                    role="gridcell"
                    aria-label=label
                    aria-selected=move || is_selected().to_string()
                    aria-disabled=move || (!is_interactive()).to_string()
                    on:click=move |_| state.square_clicked(square)
                    on:keydown=on_keydown
                >
                    {move || piece().map(|piece| view! {
                        <img
                            class="piece"
                            src=piece.asset_path(ACTIVE_PIECE_SET)
                            alt=""
                            draggable="false"
                        />
                    })}
                    {rank_label.map(|label| view! {
                        <span class="coord coord--rank" aria-hidden="true">{label}</span>
                    })}
                    {file_label.map(|label| view! {
                        <span class="coord coord--file" aria-hidden="true">{label}</span>
                    })}
                </button>
            });
        }
        rows.push(view! {
            <div class="board__row" role="row">{squares.collect_view()}</div>
        });
    }

    view! {
        <>
            <div class="board-frame">
                <div
                    class="board"
                    role="grid"
                    aria-label="Chess board, White at the bottom"
                    aria-describedby="board-help"
                >
                    {rows.collect_view()}
                </div>
            </div>
            <p class="sr-only" id="board-help">
                "Use the arrow keys to move between squares. Press Enter or Space to select a piece, then choose a highlighted legal destination. Historical positions are read-only."
            </p>
            <PromotionPicker />
        </>
    }
}

#[component]
fn PromotionPicker() -> impl IntoView {
    let state = expect_context::<PlayState>();

    let picker = move || {
        state.promotion_prompt().map(|prompt| {
            let color = prompt.color();
            let destination = prompt.to();
            let choices = PROMOTION_CHOICES
                .into_iter()
                .map(|kind| {
                    let image = Piece::new(color, kind).asset_path(ACTIVE_PIECE_SET);
                    let label = format!("Promote to {}", kind.name());
                    view! {
                        <button
                            type="button"
                            class="promotion-button"
                            aria-label=label
                            autofocus=kind == PieceKind::Queen
                            on:click=move |_| state.choose_promotion(kind)
                        >
                            <img src=image alt="" draggable="false" />
                            <span>{kind.name()}</span>
                        </button>
                    }
                })
                .collect_view();

            view! {
                <section class="promotion-picker" aria-labelledby="promotion-title">
                    <div class="promotion-picker__copy">
                        <h2 class="promotion-picker__title" id="promotion-title">
                            "Choose a promotion"
                        </h2>
                        <p class="promotion-picker__text">
                            {format!(
                                "{} pawn reaches {}. Pick a piece to finish the move.",
                                color.label(),
                                destination
                            )}
                        </p>
                    </div>
                    <div
                        class="promotion-picker__choices"
                        role="group"
                        aria-label="Promotion piece choices"
                    >
                        {choices}
                        <button
                            type="button"
                            class="button button--ghost promotion-picker__cancel"
                            on:click=move |_| state.cancel_promotion()
                        >
                            "Cancel"
                        </button>
                    </div>
                </section>
            }
        })
    };

    view! { {picker} }
}
