//! Accessible native-dialog overlays for About/licenses and confirmations.

use leptos::html;
use leptos::prelude::*;

use crate::play::{ConfirmAction, PlayState};

const LICENSE_TEXT: &str = include_str!("../../LICENSE");
const THIRD_PARTY_NOTICES_TEXT: &str = include_str!("../../THIRD_PARTY_NOTICES.md");

/// Shows project, GPL and third-party license information in a modal dialog.
#[component]
pub fn AboutDialog() -> impl IntoView {
    let state = expect_context::<PlayState>();
    let dialog_ref = NodeRef::<html::Dialog>::new();

    Effect::new(move |_| {
        let Some(dialog) = dialog_ref.get() else {
            return;
        };
        if state.is_about_open() {
            if !dialog.open() {
                let _ = dialog.show_modal();
            }
        } else if dialog.open() {
            dialog.close();
        }
    });

    view! {
        <dialog
            node_ref=dialog_ref
            class="modal modal--about"
            aria-labelledby="about-title"
            on:close=move |_| state.close_about()
        >
            <div class="modal__header">
                <div>
                    <p class="panel__eyebrow">"About & licenses"</p>
                    <h2 class="modal__title" id="about-title">"Caw & Check"</h2>
                </div>
                <button
                    type="button"
                    class="button button--ghost button--small modal__close"
                    autofocus=true
                    on:click=move |_| state.close_about()
                >
                    "Close"
                </button>
            </div>

            <div class="modal__body">
                <section class="modal__section">
                    <h3>"About this project"</h3>
                    <p>
                        "Caw & Check is an open-source chess learning game built in Rust and compiled to WebAssembly. This milestone provides a two-sided local practice board with legal moves, check and draw rules, and read-only history review."
                    </p>
                    <p>
                        "Bots, lessons, coach dialogue, progression and browser persistence are not implemented yet."
                    </p>
                </section>

                <section class="modal__section">
                    <h3>"Project license — GPL-3.0-or-later"</h3>
                    <p>
                        "Original Caw & Check source code, documentation and original artwork are licensed under the GNU General Public License, version 3 or later, copyright 2026 Moeid Ghiady. Third-party components remain under their own licenses."
                    </p>
                    <p>
                        "The supplied assets/Untitled.png analysis image is excluded from the project's GPL license; ownership and licensing are unchanged."
                    </p>
                    <ul class="modal__links">
                        <li>
                            <a href="LICENSE" target="_blank" rel="noopener">
                                "Project license text (local file)"
                            </a>
                        </li>
                        <li>
                            <a href="THIRD_PARTY_NOTICES.md" target="_blank" rel="noopener">
                                "Third-party notices (local file)"
                            </a>
                        </li>
                        <li>
                            <a href="assets/pieces/sahne/LICENSE" target="_blank" rel="noopener">
                                "Sahne chess pieces license — MIT-0 (local file)"
                            </a>
                        </li>
                        <li>
                            <a href="assets/fonts/fredoka/OFL.txt" target="_blank" rel="noopener">
                                "Fredoka font license — SIL OFL 1.1 (local file)"
                            </a>
                        </li>
                        <li>
                            <a href="assets/fonts/nunito/OFL.txt" target="_blank" rel="noopener">
                                "Nunito font license — SIL OFL 1.1 (local file)"
                            </a>
                        </li>
                    </ul>
                    <details class="modal__details">
                        <summary>"Read the GNU GPL v3.0-or-later license text"</summary>
                        <pre class="license-text" tabindex="0">{LICENSE_TEXT}</pre>
                    </details>
                </section>

                <section class="modal__section">
                    <h3>"Third-party notices"</h3>
                    <p>
                        "Rules use Shakmaty 0.31.0 (GPL-3.0-or-later). Bundled assets include Sahne chess pieces (MIT No Attribution) and self-hosted Fredoka and Nunito fonts (SIL OFL 1.1). The canonical third-party notices, including the full Rust dependency inventory, are reproduced below."
                    </p>
                    <details class="modal__details">
                        <summary>"Read THIRD_PARTY_NOTICES.md"</summary>
                        <pre class="license-text" tabindex="0">{THIRD_PARTY_NOTICES_TEXT}</pre>
                    </details>
                </section>
            </div>
        </dialog>
    }
}

/// Confirms destructive live-game actions such as takeback or reset.
#[component]
pub fn ConfirmDialog() -> impl IntoView {
    let state = expect_context::<PlayState>();
    let dialog_ref = NodeRef::<html::Dialog>::new();

    Effect::new(move |_| {
        let Some(dialog) = dialog_ref.get() else {
            return;
        };
        if state.pending_confirm().is_some() {
            if !dialog.open() {
                let _ = dialog.show_modal();
            }
        } else if dialog.open() {
            dialog.close();
        }
    });

    let content = move || {
        state.pending_confirm().map(|action| {
            let (title, body, confirm_label) = match action {
                ConfirmAction::TakeBack => {
                    let body = match state.last_live_move_san() {
                        Some(san) => format!(
                            "This removes {san} from the live game and truncates any later history. The game will be marked as unrated practice."
                        ),
                        None => "This removes the most recent live move and truncates later history. The game will be marked as unrated practice.".to_owned(),
                    };
                    ("Take back last move?", body, "Take back move")
                }
                ConfirmAction::NewGame => (
                    "Start a new local game?",
                    "This clears the board and move history and returns to the standard starting position. This cannot be undone.".to_owned(),
                    "Start new game",
                ),
            };

            view! {
                <div class="modal__header">
                    <div>
                        <p class="panel__eyebrow">"Confirm"</p>
                        <h2 class="modal__title" id="confirm-title">{title}</h2>
                    </div>
                </div>
                <div class="modal__body">
                    <p id="confirm-body">{body}</p>
                    <div class="modal__actions">
                        <button
                            type="button"
                            class="button button--ghost"
                            autofocus=true
                            on:click=move |_| state.cancel_confirm()
                        >
                            "Cancel"
                        </button>
                        <button
                            type="button"
                            class="button button--coral"
                            on:click=move |_| match action {
                                ConfirmAction::TakeBack => state.confirm_takeback(),
                                ConfirmAction::NewGame => state.confirm_new_game(),
                            }
                        >
                            {confirm_label}
                        </button>
                    </div>
                </div>
            }
        })
    };

    view! {
        <dialog
            node_ref=dialog_ref
            class="modal modal--confirm"
            aria-labelledby="confirm-title"
            aria-describedby="confirm-body"
            on:close=move |_| state.cancel_confirm()
        >
            {content}
        </dialog>
    }
}
