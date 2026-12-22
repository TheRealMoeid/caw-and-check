//! The preview chessboard. Renders a static starting position with the
//! vendored Sahne SVG set; legality and interaction belong to later milestones.

use caw_and_check_core::pieces::{ACTIVE_PIECE_SET, Piece};
use caw_and_check_core::preview::starting_position;
use leptos::prelude::*;

/// Files in left-to-right order from White's perspective.
pub const FILES: [char; 8] = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'];

/// Renders the static starting-position chessboard preview.
///
/// Squares are laid out as an accessible image rather than 64 interactive
/// controls because no legal-move interaction exists in the foundation
/// milestone. Pieces are requested through [`Piece::asset_path`].
#[component]
pub fn BoardPreview() -> impl IntoView {
    let position = starting_position();
    let mut squares = Vec::with_capacity(64);

    // White is at the bottom of the screen, so render rank 8 first.
    for rank in (0..8).rev() {
        for (file, file_name) in FILES.iter().enumerate() {
            let piece = position[rank][file];
            let tone = if (rank + file) % 2 == 1 {
                "light"
            } else {
                "dark"
            };
            let file_label = (rank == 0).then(|| file_name.to_string());
            let rank_label = (file == 0).then(|| (rank + 1).to_string());

            squares.push(view! {
                <div class=format!("square square--{tone}")>
                    {piece.map(|piece: Piece| view! {
                        <img
                            class="piece"
                            src=piece.asset_path(ACTIVE_PIECE_SET)
                            alt=""
                            draggable="false"
                        />
                    })}
                    {rank_label.map(|label| view! {
                        <span class="coord coord--rank">{label}</span>
                    })}
                    {file_label.map(|label| view! {
                        <span class="coord coord--file">{label}</span>
                    })}
                </div>
            });
        }
    }

    view! {
        <div class="board-frame">
            <div
                class="board"
                role="img"
                aria-label="Preview chessboard in the starting position, drawn with the Sahne SVG piece set."
            >
                {squares.collect_view()}
            </div>
        </div>
    }
}
