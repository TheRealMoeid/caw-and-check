//! Interactive chessboard rendered from the live game or review snapshot.
//!
//! Squares are buttons in an accessible grid. Piece art is always requested
//! through [`Piece::asset_path`] with the active Sahne set; no filenames are
//! hard-coded here.

use caw_and_check_core::pieces::{ACTIVE_PIECE_SET, PROMOTION_CHOICES, Piece, PieceKind};
use caw_and_check_core::position::Square;
use leptos::ev::KeyboardEvent;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, window};

use crate::play::PlayState;

/// Files in left-to-right order from White's perspective.
pub const FILES: [char; 8] = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'];

/// Returns the square reached from `square` by an arrow key, clamped to the board.
fn arrow_neighbor(square: Square, key: &str) -> Option<Square> {
    let (file_delta, rank_delta): (i8, i8) = match key {
        "ArrowUp" => (0, 1),
        "ArrowDown" => (0, -1),
        "ArrowLeft" => (-1, 0),
        "ArrowRight" => (1, 0),
        _ => return None,
    };
    let file = (i8::try_from(square.file()).unwrap_or(0) + file_delta).clamp(0, 7) as u8;
    let rank = (i8::try_from(square.rank()).unwrap_or(0) + rank_delta).clamp(0, 7) as u8;
    Square::from_coords(file, rank)
}

/// Roving-tabindex value: only the active square participates in page Tab order.
fn square_tabindex(active: Square, square: Square) -> &'static str {
    if active == square { "0" } else { "-1" }
}

/// Moves DOM focus to an element by its id.
fn focus_element_by_id(id: &str) {
    if let Some(element) = window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(id))
        .and_then(|element| element.dyn_ref::<HtmlElement>().cloned())
    {
        let _ = element.focus();
    }
}

/// Moves DOM focus to a rendered board square by its stable element id.
fn focus_square(square: Square) {
    focus_element_by_id(&format!("square-{square}"));
}

/// Renders the interactive chessboard and promotion dialog.
///
/// The board is a single roving-tabindex grid stop; historical review remains
/// readable and keyboard navigable, but moves and selections are ignored when
/// the review cursor is not at the live ply or the game is over.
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
                let key = event.key();
                let Some(target) = arrow_neighbor(square, &key) else {
                    return;
                };
                event.prevent_default();
                state.set_active_square(target);
                focus_square(target);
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
                    tabindex=move || square_tabindex(state.active_square(), square)
                    on:click=move |_| state.square_clicked(square)
                    on:focus=move |_| state.set_active_square(square)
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
                "Use the arrow keys to move between squares; the board is a single tab stop. Press Enter or Space to select a piece, then choose a highlighted legal destination. Historical positions are read-only."
            </p>
            <PromotionPicker />
        </>
    }
}

#[component]
fn PromotionPicker() -> impl IntoView {
    let state = expect_context::<PlayState>();
    let dialog_ref = NodeRef::<html::Dialog>::new();

    Effect::new(move |_| {
        let Some(dialog) = dialog_ref.get() else {
            return;
        };
        if state.promotion_prompt().is_some() {
            if !dialog.open() {
                let _ = dialog.show_modal();
                if let Some(queen) = dialog
                    .query_selector(".promotion-button--queen")
                    .ok()
                    .flatten()
                    .and_then(|element| element.dyn_ref::<HtmlElement>().cloned())
                {
                    let _ = queen.focus();
                }
            }
        } else if dialog.open() {
            dialog.close();
        }
    });

    let on_dialog_keydown = move |event: KeyboardEvent| {
        if event.key() != "Tab" {
            return;
        }
        let active_id = window()
            .and_then(|window| window.document())
            .and_then(|document| document.active_element())
            .map(|element| element.id())
            .unwrap_or_default();
        let queen_id = "promotion-choice-queen";
        let cancel_id = "promotion-cancel";
        let inside_dialog = active_id == cancel_id || active_id.starts_with("promotion-choice-");
        if event.shift_key() {
            if active_id == queen_id || !inside_dialog {
                event.prevent_default();
                focus_element_by_id(cancel_id);
            }
        } else if active_id == cancel_id || !inside_dialog {
            event.prevent_default();
            focus_element_by_id(queen_id);
        }
    };

    let content = move || {
        state.promotion_prompt().map(|prompt| {
            let color = prompt.color();
            let destination = prompt.to();
            let choices = PROMOTION_CHOICES
                .into_iter()
                .map(|kind| {
                    let image = Piece::new(color, kind).asset_path(ACTIVE_PIECE_SET);
                    let label = format!("Promote to {}", kind.name());
                    let class = if kind == PieceKind::Queen {
                        "promotion-button promotion-button--queen"
                    } else {
                        "promotion-button"
                    };
                    let id = format!("promotion-choice-{}", kind.name().to_ascii_lowercase());
                    view! {
                        <button
                            type="button"
                            id=id
                            class=class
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
                <div class="modal__header">
                    <div>
                        <p class="panel__eyebrow">"Pawn promotion"</p>
                        <h2 class="modal__title" id="promotion-title">
                            "Choose a promotion"
                        </h2>
                    </div>
                </div>
                <div class="modal__body">
                    <p id="promotion-description">
                        {format!(
                            "{} pawn reaches {}. Pick a piece to finish the move.",
                            color.label(),
                            destination
                        )}
                    </p>
                    <div
                        class="promotion-choices"
                        role="group"
                        aria-label="Promotion piece choices"
                    >
                        {choices}
                    </div>
                    <div class="modal__actions">
                        <button
                            type="button"
                            id="promotion-cancel"
                            class="button button--ghost promotion-cancel"
                            on:click=move |_| state.cancel_promotion()
                        >
                            "Cancel"
                        </button>
                    </div>
                </div>
            }
        })
    };

    view! {
        <dialog
            node_ref=dialog_ref
            class="modal modal--promotion"
            aria-labelledby="promotion-title"
            aria-describedby="promotion-description"
            on:keydown=on_dialog_keydown
            on:close=move |_| {
                state.cancel_promotion();
                focus_square(state.active_square());
            }
        >
            {content}
        </dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(name: &str) -> Square {
        Square::from_name(name).expect("test square name should be valid")
    }

    #[test]
    fn arrow_keys_move_and_clamp_on_board_edges() {
        assert_eq!(arrow_neighbor(square("e4"), "ArrowUp"), Some(square("e5")));
        assert_eq!(
            arrow_neighbor(square("e4"), "ArrowDown"),
            Some(square("e3"))
        );
        assert_eq!(
            arrow_neighbor(square("e4"), "ArrowLeft"),
            Some(square("d4"))
        );
        assert_eq!(
            arrow_neighbor(square("e4"), "ArrowRight"),
            Some(square("f4"))
        );
        assert_eq!(
            arrow_neighbor(square("a8"), "ArrowLeft"),
            Some(square("a8"))
        );
        assert_eq!(arrow_neighbor(square("a8"), "ArrowUp"), Some(square("a8")));
        assert_eq!(
            arrow_neighbor(square("h1"), "ArrowRight"),
            Some(square("h1"))
        );
        assert_eq!(
            arrow_neighbor(square("h1"), "ArrowDown"),
            Some(square("h1"))
        );
        assert_eq!(arrow_neighbor(square("e4"), "Enter"), None);
    }

    #[test]
    fn roving_tabindex_keeps_exactly_one_square_tabbable() {
        for active in [square("a8"), square("e4"), square("h1")] {
            let tabbable: Vec<Square> = Square::ALL
                .into_iter()
                .filter(|square| square_tabindex(active, *square) == "0")
                .collect();
            assert_eq!(tabbable, vec![active]);
            assert_eq!(square_tabindex(active, active), "0");
            assert_eq!(square_tabindex(active, square("a1")), "-1");
        }
    }
}
