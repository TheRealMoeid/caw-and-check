//! The right-hand side column: the supplied analysis image, the live move
//! list with read-only review navigation, and the current FEN.

use leptos::prelude::*;

use super::icons::Icon;
use crate::play::{MoveListEntry, PlayState};

/// Renders the analysis reference image, move history, review controls and FEN.
#[component]
pub fn SidePanel() -> impl IntoView {
    let state = expect_context::<PlayState>();

    let count_pill = move || {
        let count = state.ply_count();
        if count == 1 {
            "1 move".to_owned()
        } else {
            format!("{count} moves")
        }
    };
    let at_start = move || state.displayed_ply() == 0;
    let at_live = move || !state.is_reviewing_history();
    let nav_status = move || {
        if state.is_reviewing_history() {
            format!(
                "Reviewing move {} of {} · read-only",
                state.displayed_ply(),
                state.ply_count()
            )
        } else if state.ply_count() == 0 {
            "Starting position".to_owned()
        } else {
            format!(
                "Live position · move {} of {}",
                state.ply_count(),
                state.ply_count()
            )
        }
    };
    let nav_status_class = move || {
        if state.is_reviewing_history() {
            "move-nav__status move-nav__status--review"
        } else {
            "move-nav__status"
        }
    };
    let fen_caption = move || {
        if state.is_reviewing_history() {
            format!(
                "Showing the position after move {} of {}. Return to live to edit the game.",
                state.displayed_ply(),
                state.ply_count()
            )
        } else {
            "Read-only FEN of the displayed position. En passant targets are shown whenever a double pawn push just occurred.".to_owned()
        }
    };

    let empty_state = move || {
        (state.ply_count() == 0).then(|| {
            view! {
                <div class="moves-empty">
                    <span class="moves-empty__icon">
                        <Icon name="moves" />
                    </span>
                    <div>
                        <p class="moves-empty__title">"No moves on the board yet."</p>
                        <p class="moves-empty__text">
                            "Select a piece and move it to a highlighted square. Every legal move will appear here."
                        </p>
                    </div>
                </div>
            }
        })
    };

    let move_rows = move || {
        state
            .move_rows()
            .into_iter()
            .map(|row| {
                let white = row.white.map(|entry| move_button(state, entry));
                let black_missing = row.black.is_none();
                let black = row.black.map(|entry| move_button(state, entry));
                view! {
                    <li class="move-row">
                        <span class="move-row__number" aria-hidden="true">
                            {format!("{}.", row.number)}
                        </span>
                        {white}
                        {black_missing.then(|| {
                            view! {
                                <span class="move-ply move-ply--empty" aria-hidden="true"></span>
                            }
                        })}
                        {black}
                    </li>
                }
            })
            .collect_view()
    };

    view! {
        <aside class="side-column" aria-label="Analysis and game history">
            <section class="panel analysis-panel" aria-labelledby="analysis-title">
                <header class="panel__header">
                    <div>
                        <p class="panel__eyebrow">"Reference"</p>
                        <h2 class="panel__title" id="analysis-title">"The analysis desk"</h2>
                    </div>
                    <span class="panel__pill">
                        <Icon name="image" />
                        "Provided"
                    </span>
                </header>

                <figure class="analysis-figure">
                    <img
                        class="analysis-figure__image"
                        src="assets/Untitled.png"
                        alt="Untitled.png: a dark chess analysis interface showing a move list with Moves, Info and Openings tabs."
                        width="517"
                        height="609"
                        draggable="false"
                    />
                    <figcaption class="analysis-figure__caption">
                        "Supplied reference image shown in full. The live move list and review controls are below."
                    </figcaption>
                </figure>
            </section>

            <section class="panel moves-panel" aria-labelledby="moves-title">
                <header class="panel__header">
                    <div>
                        <p class="panel__eyebrow">"Game history"</p>
                        <h2 class="panel__title" id="moves-title">"Moves"</h2>
                    </div>
                    <span class="panel__pill panel__pill--quiet">{count_pill}</span>
                </header>

                {empty_state}

                <ol class="move-list" aria-label="Move list">{move_rows}</ol>

                <div class="move-nav" aria-label="History navigation">
                    <div class="move-nav__buttons">
                        <button
                            type="button"
                            class="icon-button"
                            aria-label="Go to starting position"
                            title="Go to starting position"
                            disabled=at_start
                            on:click=move |_| state.go_to_first()
                        >
                            <Icon name="first" />
                        </button>
                        <button
                            type="button"
                            class="icon-button"
                            aria-label="Previous move"
                            title="Previous move"
                            disabled=at_start
                            on:click=move |_| state.go_to_previous()
                        >
                            <Icon name="prev" />
                        </button>
                        <button
                            type="button"
                            class="icon-button"
                            aria-label="Next move"
                            title="Next move"
                            disabled=at_live
                            on:click=move |_| state.go_to_next()
                        >
                            <Icon name="next" />
                        </button>
                        <button
                            type="button"
                            class="icon-button"
                            aria-label="Go to latest position"
                            title="Go to latest position"
                            disabled=at_live
                            on:click=move |_| state.return_to_live()
                        >
                            <Icon name="last" />
                        </button>
                    </div>
                    <span class=nav_status_class role="status">{nav_status}</span>
                </div>
            </section>

            <section class="panel fen-panel" aria-labelledby="fen-title">
                <header class="panel__header">
                    <div>
                        <p class="panel__eyebrow">"Position"</p>
                        <h2 class="panel__title" id="fen-title">"FEN"</h2>
                    </div>
                    <span class="panel__pill panel__pill--quiet">"Read-only"</span>
                </header>
                <label class="sr-only" for="fen-output">
                    "FEN of the displayed position"
                </label>
                <textarea
                    id="fen-output"
                    class="fen-output"
                    rows="3"
                    readonly=true
                    spellcheck="false"
                    prop:value=move || state.displayed_fen()
                ></textarea>
                <p class="fen-caption">{fen_caption}</p>
            </section>
        </aside>
    }
}

fn move_button(state: PlayState, entry: MoveListEntry) -> impl IntoView {
    let ply = entry.ply;
    let label = entry.accessible_label();
    let san = entry.san;
    let is_current = move || state.displayed_ply() == ply;
    view! {
        <button
            type="button"
            class=move || {
                if is_current() {
                    "move-ply move-ply--current"
                } else {
                    "move-ply"
                }
            }
            aria-current=move || is_current().then_some("true")
            aria-label=label
            title=format!("Show the position after move {ply}")
            on:click=move |_| state.go_to_ply(ply)
        >
            {san}
        </button>
    }
}
